use std::path::Path;
#[test]
fn process_retains_tail() {
    let r = rulemut::workspace::execute(
        Path::new("/tmp"),
        "python3",
        &[
            "-c",
            "import sys;sys.stdout.write('FIRST'+'x'*20000+'LAST')",
        ],
        10,
    )
    .unwrap();
    assert!(r.stdout.ends_with("LAST"));
    assert!(!r.stdout.contains("FIRST"));
    assert!(r.stdout.len() <= 16384);
}
#[test]
fn invalid_utf8_is_bounded() {
    let r = rulemut::workspace::execute(
        Path::new("/tmp"),
        "python3",
        &["-c", "import sys;sys.stdout.buffer.write(b'\\xff'*20000)"],
        10,
    )
    .unwrap();
    assert!(r.stdout.len() <= 16384);
}
#[test]
fn bare_plan_child() {
    if std::env::var_os("RULEMUT_RELATIVE_CHILD").is_some() {
        assert!(rulemut::validate(Path::new("rules.json")).is_ok());
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "bare_plan_child"])
        .env("RULEMUT_RELATIVE_CHILD", "1")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/engine/fixtures/typescript"))
        .status()
        .unwrap();
    assert!(status.success());
}
fn fixture() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("project");
    assert!(std::process::Command::new("cp")
        .arg("-R")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/engine/fixtures/typescript"))
        .arg(&root)
        .status()
        .unwrap()
        .success());
    let deps = std::env::var_os("RULEMUT_TEST_NODE_MODULES")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/typescript/node_modules")
        });
    assert!(std::process::Command::new("cp")
        .arg("-R")
        .arg(deps)
        .arg(root.join("node_modules"))
        .status()
        .unwrap()
        .success());
    d
}
fn check_paths(v: &serde_json::Value, root: &Path) {
    for run in v["runs"].as_array().unwrap() {
        for key in ["stdout_path", "stderr_path"] {
            assert!(
                root.join(run[key].as_str().unwrap()).is_file(),
                "{}",
                run[key]
            );
        }
    }
    for mutant in v["mutants"].as_array().unwrap() {
        assert!(root.join(mutant["diff_path"].as_str().unwrap()).is_file());
    }
}
#[test]
fn mixed_incomplete_precedes_mismatch() {
    let d = fixture();
    let root = d.path().join("project");
    let plan = root.join("rules.json");
    let mut p: serde_json::Value = serde_json::from_slice(&std::fs::read(&plan).unwrap()).unwrap();
    p["rules"][0]["expected"] = serde_json::json!(1);
    std::fs::write(&plan, p.to_string()).unwrap();
    let source = root.join("src/refund.ts");
    let s=std::fs::read_to_string(&source).unwrap().replace("const remaining", "if (process.env.NODE_ENV !== 'test' && requested === 10000) { process.stderr.write(Buffer.alloc(20000,255)); throw new Error('broken'); } const remaining");
    std::fs::write(source, s).unwrap();
    let out = d.path().join("out");
    let r = rulemut::run(&plan, &out).unwrap();
    assert_eq!(r["exit_code"], 3);
    assert_eq!(r["verdict"], "INCOMPLETE");
    let improved = d.path().join("improved");
    let r = rulemut::improve(&plan, &improved).unwrap();
    assert_eq!(r["exit_code"], 3);
    check_paths(&r, &improved);
    for entry in std::fs::read_dir(out.join("logs")).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        assert!(bytes.len() <= 16384);
        assert!(String::from_utf8(bytes).is_ok());
    }
}
#[test]
fn improve_paths_resolve() {
    let d = fixture();
    let plan = d.path().join("project/rules.json");
    let out = d.path().join("out");
    let r = rulemut::improve(&plan, &out).unwrap();
    assert_eq!(r["exit_code"], 0);
    check_paths(&r, &out);
    for nested in ["before", "after"] {
        let root = out.join(nested);
        let v = serde_json::from_slice(&std::fs::read(root.join("report.json")).unwrap()).unwrap();
        check_paths(&v, &root);
    }
}

#[test]
fn existing_generated_file_paths_resolve() {
    let d = fixture();
    let root = d.path().join("project");
    std::fs::write(
        root.join("src/rulemut.generated.test.ts"),
        "import {test} from 'vitest'; test('existing',()=>{});",
    )
    .unwrap();
    let out = d.path().join("out");
    let r = rulemut::improve(&root.join("rules.json"), &out).unwrap();
    assert_eq!(r["exit_code"], 1);
    check_paths(&r, &out);
}
