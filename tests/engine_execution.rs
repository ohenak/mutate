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
