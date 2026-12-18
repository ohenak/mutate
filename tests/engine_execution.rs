use rulemut::workspace::{execute, isolated, snapshot};
#[test]
fn isolation_preserves_original_and_detects_edits() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("source"), "original").unwrap();
    let before = snapshot(root.path()).unwrap();
    let copy = isolated(root.path()).unwrap();
    std::fs::write(copy.path().join("source"), "mutant").unwrap();
    assert_eq!(before, snapshot(root.path()).unwrap());
    std::fs::write(root.path().join("source"), "concurrent edit").unwrap();
    assert_ne!(before, snapshot(root.path()).unwrap());
}
#[test]
fn timeout_terminates_group_and_bounds_logs() {
    let root = tempfile::tempdir().unwrap();
    let result = execute(
        root.path(),
        "sh",
        &["-c", "while :; do printf abcdefghijklmnopqrstuvwxyz; done"],
        1,
    )
    .unwrap();
    assert!(result.timed_out);
    assert!(result.stdout.len() <= 16384);
}
#[test]
fn symlink_cannot_escape_snapshot() {
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("/etc/passwd", root.path().join("escape")).unwrap();
    assert!(snapshot(root.path()).is_err());
}
#[test]
fn output_inside_project_is_excluded_from_inputs() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("evidence");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("report.json"), "evidence").unwrap();
    std::fs::write(root.path().join("source"), "source").unwrap();
    let snapshot = rulemut::workspace::snapshot_excluding(root.path(), Some(&out)).unwrap();
    assert_eq!(snapshot.len(), 1);
    let copy = rulemut::workspace::isolated_excluding(root.path(), Some(&out)).unwrap();
    assert!(!copy.path().join("evidence").exists());
    assert!(copy.path().join("source").exists());
}

#[test]
fn load_exposes_parameter_and_return_types() {
    let dir = tempfile::tempdir().unwrap();
    let module = dir.path().join("src/main/java/shop/Multi.java");
    std::fs::create_dir_all(module.parent().unwrap()).unwrap();
    std::fs::write(
        &module,
        "package shop; public class Multi { public static String format(int a, final long b, double c, boolean d) { if (d && a > 0) { return \" ok \"; } return \"no\"; } }",
    )
    .unwrap();
    let plan = serde_json::json!({
        "version": 1,
        "language": "java",
        "module": "src/main/java/shop/Multi.java",
        "function": "shop.Multi.format",
        "runner": "maven-junit",
        "timeout_seconds": 30,
        "policy": { "critical": 100, "high": 100, "normal": 80 },
        "rules": [{
            "id": "M-01",
            "severity": "critical",
            "before": "d && a > 0",
            "after": "d || a > 0",
            "args": [1, 2, 3.5, true],
            "expected": " ok ",
            "approved": true,
            "operator": "swap_logical"
        }]
    });
    let plan_path = dir.path().join("rules.json");
    std::fs::write(&plan_path, serde_json::to_string(&plan).unwrap()).unwrap();
    let loaded = rulemut::plan::load(&plan_path).unwrap();
    assert_eq!(
        loaded.param_types,
        vec![
            rulemut::plan::ValueType::Int,
            rulemut::plan::ValueType::Long,
            rulemut::plan::ValueType::Double,
            rulemut::plan::ValueType::Boolean,
        ]
    );
    assert_eq!(loaded.return_type, rulemut::plan::ValueType::String);
}
