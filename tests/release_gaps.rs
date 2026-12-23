//! Release evidence for T05, T06, and T14 through the rulemut command, for Java and TypeScript.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn cp(from: &Path, to: &Path) {
    assert!(Command::new("cp")
        .arg("-R")
        .args([from, to])
        .status()
        .unwrap()
        .success());
}

fn reference_project(lang: &str, root: &Path) {
    fs::create_dir_all(root.parent().unwrap()).unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/engine/fixtures");
    cp(&fixtures.join(lang), root);
}

fn source_path(lang: &str, root: &Path) -> PathBuf {
    root.join(match lang {
        "java" => "src/main/java/shop/Refund.java",
        _ => "src/refund.ts",
    })
}

fn rulemut() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rulemut"))
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn replace_once(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    fs::write(path, text.replace(from, to)).unwrap();
}

fn edit_plan(root: &Path, edit: impl FnOnce(&mut Value)) {
    let path = root.join("rules.json");
    let mut plan = read_json(&path);
    edit(&mut plan);
    fs::write(&path, serde_json::to_vec_pretty(&plan).unwrap()).unwrap();
}

struct ShimmedRun {
    exit_code: Option<i32>,
    report: Value,
    starts: String,
}

/// Run a reference project after `defect` with recording shims in place of each test process.
fn shimmed_run(lang: &str, defect: impl FnOnce(&Path)) -> ShimmedRun {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    reference_project(lang, &root);
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let outside_source = outside.join(source_path(lang, &root).file_name().unwrap());
    fs::copy(source_path(lang, &root), &outside_source).unwrap();
    let outside_bytes = fs::read(&outside_source).unwrap();
    defect(&root);

    let log = dir.path().join("starts.log");
    fs::write(&log, "").unwrap();
    let shims = dir.path().join("shims");
    fs::create_dir(&shims).unwrap();
    for name in ["mvn", "java", "javac", "node"] {
        let shim = shims.join(name);
        let script = format!(
            "#!/bin/sh\necho \"{name} $*\" >> '{}'\nexit 1\n",
            log.display()
        );
        fs::write(&shim, script).unwrap();
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let inherited = std::env::var_os("PATH").unwrap();
    let path =
        std::env::join_paths(std::iter::once(shims).chain(std::env::split_paths(&inherited)))
            .unwrap();

    let out = dir.path().join("out");
    let output = rulemut()
        .arg("run")
        .arg(root.join("rules.json"))
        .arg("--out")
        .arg(&out)
        .env("PATH", path)
        .output()
        .unwrap();
    assert_eq!(fs::read(&outside_source).unwrap(), outside_bytes);
    ShimmedRun {
        exit_code: output.status.code(),
        report: read_json(&out.join("report.json")),
        starts: fs::read_to_string(&log).unwrap(),
    }
}

fn t06(lang: &str, test_process: &str) {
    let control = shimmed_run(lang, |_| {});
    assert!(
        control
            .starts
            .lines()
            .any(|line| line.split(' ').next() == Some(test_process)),
        "{lang} control starts: {:?}",
        control.starts
    );
    assert_eq!(control.exit_code, Some(3), "{lang} control");

    type Defect = fn(&str, &Path);
    let cases: [(&str, &str, Defect); 5] = [
        ("duplicate_key", "INVALID_PLAN", |_, root| {
            replace_once(
                &root.join("rules.json"),
                "\"version\": 1,",
                "\"version\": 1, \"version\": 1,",
            )
        }),
        ("approval_false", "INVALID_PLAN", |_, root| {
            edit_plan(root, |plan| plan["rules"][2]["approved"] = json!(false))
        }),
        ("approval_absent", "INVALID_PLAN", |_, root| {
            edit_plan(root, |plan| {
                let rule = plan["rules"][2].as_object_mut().unwrap();
                assert!(rule.remove("approved").is_some());
            })
        }),
        ("path_escape", "INVALID_PLAN", |_, root| {
            edit_plan(root, |plan| {
                let module = PathBuf::from(plan["module"].as_str().unwrap());
                let file = module.file_name().unwrap().to_str().unwrap();
                plan["module"] = json!(format!("../outside/{file}"));
            })
        }),
        ("ambiguous_match", "STALE_TARGET", |lang, root| {
            let keyword = if lang == "java" { "int" } else { "const" };
            let statement = format!("{keyword} remaining = captured - prior;");
            replace_once(
                &source_path(lang, root),
                &statement,
                &format!("{statement} {keyword} repeated = captured - prior;"),
            )
        }),
    ];
    for (name, code, defect) in cases {
        let run = shimmed_run(lang, |root| defect(lang, root));
        assert_eq!(run.starts, "", "{lang} {name} started a test process");
        assert_eq!(run.exit_code, Some(2), "{lang} {name}");
        let expected = json!({
            "verdict": "INVALID", "exit_code": 2, "runs": [], "counts": null, "score": null
        });
        for (field, value) in expected.as_object().unwrap() {
            assert_eq!(run.report.get(field), Some(value), "{lang} {name} {field}");
        }
        assert_eq!(run.report["errors"][0]["code"], code, "{lang} {name}");
    }
}

#[test]
fn t06_invalid_input_starts_no_test_process_java() {
    t06("java", "mvn");
}

#[test]
fn t06_invalid_input_starts_no_test_process_typescript() {
    t06("typescript", "node");
}

fn install_dependencies(lang: &str, root: &Path) {
    if lang == "typescript" {
        let deps = std::env::var_os("RULEMUT_TEST_NODE_MODULES").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/typescript/node_modules"),
            PathBuf::from,
        );
        assert!(deps.is_dir(), "Install locked TypeScript dependencies");
        cp(&deps, &root.join("node_modules"));
    }
}

/// Run a project with its real framework and return the process exit code and the report.
fn real_run(root: &Path, out: &Path) -> (Option<i32>, Value) {
    let output = rulemut()
        .arg("run")
        .arg(root.join("rules.json"))
        .arg("--out")
        .arg(out)
        .output()
        .unwrap();
    (output.status.code(), read_json(&out.join("report.json")))
}

/// Select report fields. An absent field fails the test, so two absent values cannot compare equal.
fn pick(value: &Value, fields: &[&str]) -> Value {
    fields
        .iter()
        .map(|field| {
            let selected = value
                .get(field)
                .unwrap_or_else(|| panic!("absent field {field}"));
            (field.to_string(), selected.clone())
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

fn pick_each(list: &Value, fields: &[&str]) -> Vec<Value> {
    let items = list.as_array().unwrap();
    items.iter().map(|item| pick(item, fields)).collect()
}

fn normalized(report: &Value) -> Value {
    let sorted = |list: &Value, fields: &[&str]| {
        let mut items = pick_each(list, fields);
        items.sort_by_key(|item| item["id"].as_str().unwrap().to_owned());
        items
    };
    json!({
        "report": pick(report, &[
            "schema_version", "mode", "verdict", "exit_code", "score", "counts", "policy",
        ]),
        "inputs": pick(&report["inputs"], &[
            "source_digest", "plan_digest", "test_digest", "snapshot_digest",
        ]),
        "rules": sorted(&report["rules"], &["id", "severity", "status", "mutant_id"]),
        "mutants": sorted(&report["mutants"], &[
            "id", "file", "byte_range", "operator", "linked_rules", "witness_results", "verdict",
            "failing_test_ids",
        ]),
        "baseline": pick_each(&report["baseline"], &["tests"]),
    })
}

fn t14(lang: &str) {
    let dir = tempfile::tempdir().unwrap();
    let roots = [
        dir.path().join("original"),
        dir.path().join("moved/deeper/copy"),
    ];
    let reports = roots.each_ref().map(|root| {
        reference_project(lang, root);
        install_dependencies(lang, root);
        let name = root.file_name().unwrap().to_str().unwrap();
        let (exit_code, report) = real_run(root, &dir.path().join(format!("out-{name}")));
        assert_eq!(exit_code, Some(1), "{lang} {name}: {}", report["errors"]);
        assert_eq!(
            report["counts"],
            json!({"killed": 1, "survived": 2, "incomplete_links": 0})
        );
        assert_eq!(report["mutants"].as_array().unwrap().len(), 3);
        normalized(&report)
    });
    assert_eq!(reports[0], reports[1], "{lang}");
    let text = reports[0].to_string();
    for root in &roots {
        for path in [root.clone(), root.canonicalize().unwrap()] {
            assert!(!text.contains(path.to_str().unwrap()), "{lang} {path:?}");
        }
    }
}

#[test]
fn t14_results_do_not_depend_on_directory_java() {
    t14("java");
}

#[test]
fn t14_results_do_not_depend_on_directory_typescript() {
    t14("typescript");
}

const NORMAL_FAULTS: i64 = 97;

/// Extend the reference project with one guarded return, assertion, and normal rule for each fault.
fn scoring_project(lang: &str, root: &Path) {
    reference_project(lang, root);
    let java = lang == "java";
    let mut guards = String::new();
    let mut assertions = String::new();
    let mut rules = vec![];
    for k in 1..=NORMAL_FAULTS {
        let result = 1000 + k;
        let equals = if java { "==" } else { "===" };
        guards += &format!("if (requested {equals} -{k}) {{ return {result}; }}\n");
        assertions += &if java {
            format!("assertEquals({result}, Refund.refund(0, 0, -{k}));\n")
        } else {
            format!("expect(refund(0, 0, -{k})).toBe({result});\n")
        };
        rules.push(json!({
            "id": format!("NF-{k:02}"),
            "severity": "normal",
            "before": format!("return {result};"),
            "after": "return 0;",
            "args": [0, 0, -k],
            "expected": result,
            "approved": true,
            "operator": "replace_return",
        }));
    }
    let source = source_path(lang, root);
    if java {
        let body = "int remaining = captured - prior;";
        replace_once(&source, body, &format!("\n{guards}{body}"));
        replace_once(
            &root.join("src/test/java/shop/RefundTest.java"),
            "class RefundTest {",
            &format!("class RefundTest {{ @Test void normalFaults() {{\n{assertions}}}\n"),
        );
    } else {
        let body = "const remaining = captured - prior;";
        replace_once(&source, body, &format!("\n{guards}{body}"));
        let full_balance = "test(\"full balance\",";
        replace_once(
            &root.join("src/refund.test.ts"),
            full_balance,
            &format!("test(\"normal faults\", () => {{\n{assertions}}});\n{full_balance}"),
        );
    }
    edit_plan(root, |plan| {
        plan["rules"].as_array_mut().unwrap().append(&mut rules)
    });
}

fn t05(lang: &str) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    scoring_project(lang, &root);
    let again = dir.path().join("again");
    scoring_project(lang, &again);
    assert!(Command::new("diff")
        .arg("-r")
        .args([&root, &again])
        .status()
        .unwrap()
        .success());
    install_dependencies(lang, &root);

    let validated = rulemut()
        .arg("validate")
        .arg(root.join("rules.json"))
        .output()
        .unwrap();
    let summary: Value = serde_json::from_slice(&validated.stdout).unwrap();
    assert_eq!(summary, json!({"rule_count": 100, "mutant_count": 100}));

    let started = Instant::now();
    let (exit_code, report) = real_run(&root, &dir.path().join("out"));
    print_duration(lang, started.elapsed(), &report);

    assert_eq!(
        pick(&report, &["exit_code", "verdict", "counts", "score"]),
        json!({
            "exit_code": 1,
            "verdict": "FAIL",
            "counts": {"killed": 98, "survived": 2, "incomplete_links": 0},
            "score": 98.0,
        }),
        "{lang}: {}",
        report["errors"]
    );
    assert_eq!(exit_code, Some(1), "{lang}");
    assert_eq!(
        pick_each(
            &report["policy"]["groups"],
            &["severity", "killed", "total", "pass"]
        ),
        [
            json!({"severity": "critical", "killed": 0, "total": 2, "pass": false}),
            json!({"severity": "high", "killed": 1, "total": 1, "pass": true}),
            json!({"severity": "normal", "killed": 97, "total": 97, "pass": true}),
        ]
    );

    let rules = report["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 100);
    for rule in rules {
        let survives = rule["id"] == "RF-01" || rule["id"] == "RF-03";
        assert_eq!(
            rule["status"],
            if survives { "FAIL" } else { "PASS" },
            "{rule}"
        );
    }

    let baseline = report["baseline"].as_array().unwrap();
    assert_eq!(baseline.len(), 2);
    assert_eq!(baseline[0]["tests"], baseline[1]["tests"]);
    let tests = baseline[0]["tests"].as_object().unwrap();
    assert_eq!(tests.len(), 2);
    assert!(tests.values().all(|status| status == "PASS"));

    let plan = read_json(&root.join("rules.json"));
    let expected: BTreeMap<_, _> = plan["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| (rule["id"].as_str().unwrap(), &rule["expected"]))
        .collect();
    let mutants = report["mutants"].as_array().unwrap();
    assert_eq!(mutants.len(), 100);
    for mutant in mutants {
        let witness = &mutant["witness_results"][0];
        let original = expected[witness["rule_id"].as_str().unwrap()];
        assert_eq!(&witness["original"], original, "{witness}");
        assert_ne!(&witness["mutant"], original, "{witness}");
        assert_eq!(witness["confirmed"], true, "{witness}");
    }
}

/// Show where the time goes. Cargo prints this text when the test runs with `--nocapture`.
fn print_duration(lang: &str, wall: Duration, report: &Value) {
    let mut stages: BTreeMap<&str, (u32, f64)> = BTreeMap::new();
    for run in report["runs"].as_array().unwrap() {
        let stage = stages.entry(run["stage"].as_str().unwrap()).or_default();
        stage.0 += 1;
        stage.1 += run["process"]["duration_ms"].as_f64().unwrap() / 1000.0;
    }
    let processes: f64 = stages.values().map(|stage| stage.1).sum();
    println!(
        "T05 {lang}: {:.1}s total, {processes:.1}s in processes, (count, seconds) by stage: {stages:.1?}",
        wall.as_secs_f64()
    );
}

#[test]
fn t05_critical_survivors_fail_high_score_java() {
    t05("java");
}

#[test]
fn t05_critical_survivors_fail_high_score_typescript() {
    t05("typescript");
}
