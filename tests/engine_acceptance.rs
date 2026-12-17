//! Public acceptance checks use real project runners; missing dependencies are failures.
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    plan: PathBuf,
    source: PathBuf,
    test: PathBuf,
}
impl Fixture {
    fn new(lang: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        assert!(Command::new("cp")
            .args(["-R"])
            .arg(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("docs/engine/fixtures")
                    .join(lang)
            )
            .arg(&root)
            .status()
            .unwrap()
            .success());
        if lang == "typescript" {
            let deps = std::env::var_os("RULEMUT_TEST_NODE_MODULES")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/typescript/node_modules")
                });
            assert!(
                deps.is_dir(),
                "Install locked TypeScript dependencies before acceptance"
            );
            assert!(Command::new("cp")
                .arg("-R")
                .arg(deps)
                .arg(root.join("node_modules"))
                .status()
                .unwrap()
                .success());
        }
        let source = root.join(if lang == "java" {
            "src/main/java/shop/Refund.java"
        } else {
            "src/refund.ts"
        });
        let test = root.join(if lang == "java" {
            "src/test/java/shop/RefundTest.java"
        } else {
            "src/refund.test.ts"
        });
        let plan = root.join("rules.json");
        Self {
            _dir: dir,
            root,
            plan,
            source,
            test,
        }
    }
    fn edit_plan(&self, edit: impl FnOnce(&mut Value)) {
        let mut p: Value = serde_json::from_slice(&fs::read(&self.plan).unwrap()).unwrap();
        edit(&mut p);
        fs::write(&self.plan, serde_json::to_vec(&p).unwrap()).unwrap();
    }
    fn out(&self, name: &str) -> PathBuf {
        self._dir.path().join(name)
    }
}
fn report(f: &Fixture, name: &str) -> Value {
    rulemut::run(&f.plan, &f.out(name)).expect("Evaluation must return a report")
}
fn counts(r: &Value, k: u64, s: u64, i: u64) {
    assert_eq!(
        r["counts"],
        json!({"killed":k,"survived":s,"incomplete_links":i})
    );
}

#[test]
fn reference_run_and_improvement_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        let source = fs::read(&f.source).unwrap();
        let test = fs::read(&f.test).unwrap();
        let v = rulemut::validate(&f.plan).unwrap();
        assert_eq!(v["rule_count"], 3);
        assert_eq!(v["mutant_count"], 3);
        let r = report(&f, "run");
        assert_eq!(r["schema_version"], 1);
        assert_eq!(r["exit_code"], 1, "{lang}: {r}");
        counts(&r, 1, 2, 0);
        for (id, status) in [("RF-01", "FAIL"), ("RF-02", "PASS"), ("RF-03", "FAIL")] {
            assert_eq!(
                r["rules"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|x| x["id"] == id)
                    .unwrap()["status"],
                status
            );
        }
        assert_eq!(r["baseline"].as_array().unwrap().len(), 2);
        assert_eq!(r["baseline"][0], r["baseline"][1]);
        assert_eq!(r["baseline"][0]["tests"].as_object().unwrap().len(), 1);
        assert!(r["baseline"][0]["tests"]
            .as_object()
            .unwrap()
            .values()
            .all(|x| x == "PASS"));
        let m1 = r["mutants"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| {
                m["linked_rules"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("RF-01"))
            })
            .unwrap();
        assert_eq!(m1["verdict"], "SURVIVED");
        assert_eq!(m1["witness_results"][0]["original"], "limit");
        assert_eq!(m1["witness_results"][0]["mutant"], 3001);
        assert_eq!(m1["witness_results"][0]["confirmed"], true);
        let improved = rulemut::improve(&f.plan, &f.out("improved")).unwrap();
        assert_eq!(improved["exit_code"], 0, "{lang}: {improved}");
        counts(&improved, 3, 0, 0);
        assert_eq!(fs::read(&f.source).unwrap(), source);
        assert_eq!(fs::read(&f.test).unwrap(), test);
        let patch = f.out("improved/tests.patch");
        assert!(patch.is_file());
        assert!(Command::new("git")
            .args(["apply", "--check"])
            .arg(&patch)
            .current_dir(&f.root)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .arg("apply")
            .arg(&patch)
            .current_dir(&f.root)
            .status()
            .unwrap()
            .success());
        assert_eq!(fs::read(&f.source).unwrap(), source);
        let second = rulemut::improve(&f.plan, &f.out("second")).unwrap();
        assert_eq!(second["exit_code"], 0);
        counts(&second, 3, 0, 0);
        assert!(!f.out("second/tests.patch").exists());
        let ids = |x: &Value| {
            let mut v: Vec<_> = x["mutants"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| m["id"].clone())
                .collect();
            v.sort_by_key(|x| x.to_string());
            v
        };
        assert_eq!(
            ids(&r),
            ids(&second),
            "Test edits must preserve mutant identities"
        );
    }
}
#[test]
fn indistinguishable_witness_is_incomplete_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        f.edit_plan(|p| p["rules"][0]["args"] = json!([10000, 0, 10001]));
        let r = report(&f, "unconfirmed");
        assert_eq!(r["exit_code"], 3);
        assert!(r["rules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == "RF-01" && x["status"] == "UNCONFIRMED"));
    }
}
#[test]
fn original_rule_violation_produces_no_patch_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        let s = fs::read_to_string(&f.source)
            .unwrap()
            .replace("requested > remaining", "requested > captured");
        fs::write(&f.source, s).unwrap();
        f.edit_plan(|p| {
            p["rules"][1]["before"] = json!("requested > captured");
            p["rules"][1]["after"] = json!("requested >= captured");
        });
        let r = rulemut::improve(&f.plan, &f.out("bad-original")).unwrap();
        assert_eq!(r["exit_code"], 4);
        assert!(!f.out("bad-original/tests.patch").exists());
    }
}
#[test]
fn empty_and_failing_baselines_publish_no_score_both_languages() {
    for lang in ["java", "typescript"] {
        for empty in [true, false] {
            let f = Fixture::new(lang);
            if empty {
                fs::remove_file(&f.test).unwrap();
            } else {
                let s = fs::read_to_string(&f.test)
                    .unwrap()
                    .replace("10000));", "9999));")
                    .replace("toBe(10000)", "toBe(9999)");
                fs::write(&f.test, s).unwrap();
            }
            let r = report(&f, "baseline");
            assert_eq!(r["exit_code"], 3);
            assert!(r["counts"].is_null());
        }
    }
}
#[test]
fn utf8_duplicate_changes_share_identity_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        let bytes = format!(
            "// 日本語 café 🦀\n{}",
            fs::read_to_string(&f.source).unwrap()
        );
        fs::write(&f.source, &bytes).unwrap();
        f.edit_plan(|p| {
            let mut a = p["rules"][0].clone();
            a["id"] = json!("RF-04");
            p["rules"] = json!([p["rules"][0].clone(), a]);
        });
        let v = rulemut::validate(&f.plan).unwrap();
        assert_eq!(v["rule_count"], 2);
        assert_eq!(v["mutant_count"], 1);
        let r = report(&f, "dedup");
        assert_eq!(r["exit_code"], 1, "{lang}: {r}");
        counts(&r, 0, 1, 0);
        assert_eq!(r["mutants"].as_array().unwrap().len(), 1);
        assert_eq!(r["rules"].as_array().unwrap().len(), 2);
        assert_eq!(fs::read_to_string(&f.source).unwrap(), bytes);
        let repeat = report(&f, "repeat");
        assert_eq!(r["mutants"][0]["id"], repeat["mutants"][0]["id"]);
        assert_eq!(r["rules"], repeat["rules"]);
        assert_eq!(r["counts"], repeat["counts"]);
    }
}
fn external_effect_test(f: &Fixture, lang: &str, race: bool) {
    let marker = f.out("external-marker");
    let body = if lang == "java" {
        if race {
            format!("java.nio.file.Files.writeString(java.nio.file.Path.of({}), \"\\n// concurrent edit\\n\", java.nio.file.StandardOpenOption.APPEND);",json!(f.source.to_str().unwrap()))
        } else {
            format!("var marker=java.nio.file.Path.of({}); boolean seen=java.nio.file.Files.exists(marker); java.nio.file.Files.writeString(marker,\"seen\"); assertFalse(seen);",json!(marker.to_str().unwrap()))
        }
    } else if race {
        format!(
            "appendFileSync({}, '\\n// concurrent edit\\n');",
            json!(f.source.to_str().unwrap())
        )
    } else {
        format!("const marker={}; const seen=existsSync(marker); writeFileSync(marker,'seen'); expect(seen).toBe(false);",json!(marker.to_str().unwrap()))
    };
    let source = if lang == "java" {
        format!("package shop; import org.junit.jupiter.api.Test; import static org.junit.jupiter.api.Assertions.*; class RefundTest {{ @Test void controlled() throws Exception {{ {body} assertEquals(10000,Refund.refund(10000,0,10000)); }} }}")
    } else {
        format!("import {{test,expect}} from 'vitest'; import {{existsSync,writeFileSync,appendFileSync}} from 'node:fs'; import {{refund}} from './refund'; test('controlled',()=>{{ {body} expect(refund(10000,0,10000)).toBe(10000); }});")
    };
    fs::write(&f.test, source).unwrap();
}
#[test]
fn unstable_baseline_is_incomplete_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        external_effect_test(&f, lang, false);
        let r = report(&f, "unstable");
        assert!(
            f.out("external-marker").is_file(),
            "Baseline test must execute"
        );
        assert_eq!(r["exit_code"], 3);
        assert!(r["counts"].is_null());
    }
}
#[test]
fn concurrent_source_edit_is_preserved_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        external_effect_test(&f, lang, true);
        let r = report(&f, "race");
        assert_eq!(r["exit_code"], 3);
        assert!(fs::read_to_string(&f.source)
            .unwrap()
            .contains("// concurrent edit"));
    }
}
#[test]
fn mutant_infrastructure_failures_never_count_as_kills_both_languages() {
    for lang in ["java", "typescript"] {
        for kind in ["timeout", "collection", "setup"] {
            let f = Fixture::new(lang);
            f.edit_plan(|p| {
                p["rules"] = json!([p["rules"][0].clone()]);
                p["timeout_seconds"] = json!(10);
            });
            let source = if lang == "java" {
                let action = if kind == "timeout" {
                    "Thread.sleep(30000);"
                } else {
                    "throw new IllegalStateException(\"controlled infrastructure failure\");"
                };
                let hook = if kind == "collection" {
                    format!("static {{ try {{ if(mutated()) {{ {action} }} }} catch(Exception e) {{ throw new ExceptionInInitializerError(e); }} }}")
                } else {
                    format!("@org.junit.jupiter.api.BeforeEach void setup() throws Exception {{ if(mutated()) {{ {action} }} }}")
                };
                format!("package shop; import org.junit.jupiter.api.Test; import static org.junit.jupiter.api.Assertions.*; class RefundTest {{ static boolean mutated() throws Exception {{ return !java.nio.file.Files.readString(java.nio.file.Path.of(\"src/main/java/shop/Refund.java\")).contains(\"captured - prior\"); }} {hook} @Test void fullBalance() {{assertEquals(10000,Refund.refund(10000,0,10000));}} }}")
            } else {
                let action = if kind == "timeout" {
                    "await new Promise(resolve=>setTimeout(resolve,30000));"
                } else {
                    "throw new Error('controlled infrastructure failure');"
                };
                let hook = if kind == "collection" {
                    format!("if(mutated) {{ {action} }}")
                } else {
                    format!("beforeEach(async()=>{{ if(mutated) {{ {action} }} }},60000);")
                };
                format!("import {{test,expect,beforeEach}} from 'vitest'; import {{readFileSync}} from 'node:fs'; import {{refund}} from './refund'; const mutated=!readFileSync('src/refund.ts','utf8').includes('captured - prior'); {hook} test('full balance',()=>expect(refund(10000,0,10000)).toBe(10000));")
            };
            fs::write(&f.test, source).unwrap();
            let r = report(&f, kind);
            assert_eq!(r["exit_code"], 3, "{lang} {kind}: {r}");
            assert_eq!(
                r["mutants"].as_array().unwrap().len(),
                1,
                "Must reach mutant execution: {r}"
            );
            assert_eq!(r["mutants"][0]["witness_results"][0]["confirmed"], true);
            assert_eq!(r["mutants"][0]["verdict"], "INCOMPLETE");
            assert!(
                r["counts"]["killed"].is_null() || r["counts"]["killed"] == 0,
                "Infrastructure errors cannot be kills"
            );
        }
    }
}
#[test]
fn malformed_suite_is_incomplete_both_languages() {
    for lang in ["java", "typescript"] {
        let f = Fixture::new(lang);
        fs::write(&f.test, "this is not a valid test program {{{").unwrap();
        let r = report(&f, "malformed");
        assert_eq!(r["exit_code"], 3);
        assert!(r["counts"].is_null());
    }
}
