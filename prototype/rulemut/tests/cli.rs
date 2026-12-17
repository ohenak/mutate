use serde_json::Value;
use std::{fs, process::Command};
fn verify(lang: &str, file: &str) {
    let root = tempfile::tempdir().unwrap();
    let path = format!("examples/{lang}/rules.json");
    let cli = env!("CARGO_BIN_EXE_rulemut");
    let before = Command::new(cli).args(["run", &path]).output().unwrap();
    assert_eq!(before.status.code(), Some(1), "{:?}", before);
    let out = root.path().join("candidate");
    let result = Command::new(cli)
        .args(["improve", &path])
        .arg(&out)
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result);
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    let baseline: Value = serde_json::from_slice(&before.stdout).unwrap();
    for (i, want) in ["SURVIVED", "KILLED", "SURVIVED"].iter().enumerate() {
        assert_eq!(baseline["results"][i]["before"], *want);
        assert_eq!(data["results"][i]["before"], *want);
        assert_eq!(data["results"][i]["after"], "KILLED");
    }
    let patch = fs::read_to_string(out.join(file)).unwrap();
    assert!(patch.contains("RF-01") && patch.contains("RF-03") && !patch.contains("RF-02"));
}
#[test]
fn java() {
    verify("java", "RuleTests.java")
}
#[test]
fn typescript() {
    verify("typescript", "rules.test.mts")
}
#[test]
fn invalid() {
    assert_eq!(
        Command::new(env!("CARGO_BIN_EXE_rulemut"))
            .arg("unknown")
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    )
}
#[test]
fn stale_target() {
    let root = tempfile::tempdir().unwrap();
    for file in ["refund.mts", "tests.mts", "rules.json"] {
        fs::copy(
            format!("examples/typescript/{file}"),
            root.path().join(file),
        )
        .unwrap();
    }
    fs::write(root.path().join("refund.mts"), "").unwrap();
    assert_eq!(
        Command::new(env!("CARGO_BIN_EXE_rulemut"))
            .arg("validate")
            .arg(root.path().join("rules.json"))
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}
