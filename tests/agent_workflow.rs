#[path = "../src/agent/mod.rs"]
mod agent;
use serde_json::json;
fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
#[test]
fn workflow_and_bindings() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(
        p.join("source.ts"),
        "export function refund(a:number,b:number,c:number){return c;}",
    )
    .unwrap();
    std::fs::write(p.join("rules.json"), r#"{"module":"source.ts"}"#).unwrap();
    std::fs::write(p.join("business.md"), "Return requested amount.").unwrap();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = agent::execute(&args(&[
        "prepare",
        &path("rules.json"),
        "--document",
        &path("business.md"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap();
    let cite = json!({"path":req["documents"][0]["path"],"digest":req["documents"][0]["digest"]});
    let mut response = json!({"schema_version":1,"candidates":[{"rule":{"id":"RF-01","severity":"critical","before":"return c;","after":"return a;","args":[10,0,3],"expected":3,"approved":true,"operator":"replace_return"},"rationale":"Business document requires requested amount","uncertainty":"none","citations":[cite]}]});
    std::fs::write(p.join("response.json"), response.to_string()).unwrap();
    let imported = agent::execute(&args(&[
        "import",
        &path("response.json"),
        "--request",
        &path("request.json"),
        "--out",
        &path("proposals.json"),
    ]))
    .unwrap();
    assert_eq!(imported["candidates"][0]["rule"]["approved"], false);
    let approved = agent::execute(&args(&[
        "approve",
        &path("proposals.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("approval.json"),
    ]))
    .unwrap();
    assert_eq!(approved["rule"]["approved"], true);
    assert_eq!(approved["request_digest"], imported["request_digest"]);
    response["candidates"][0]["citations"][0]["digest"] = json!("forged");
    std::fs::write(p.join("response.json"), response.to_string()).unwrap();
    assert!(agent::execute(&args(&[
        "import",
        &path("response.json"),
        "--request",
        &path("request.json"),
        "--out",
        &path("bad.json")
    ]))
    .is_err());
}
#[test]
fn native_score_does_not_change_business_verdict() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("rules.json"),
        r#"{"schema_version":1,"verdict":"FAIL"}"#,
    )
    .unwrap();
    std::fs::write(p.join("stryker.json"),r#"{"files":{"a.ts":{"mutants":[{"status":"Timeout"},{"status":"Survived"},{"status":"CompileError"}]}}}"#).unwrap();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let v = agent::compare(&args(&[
        "--rules",
        &path("rules.json"),
        "--stryker",
        &path("stryker.json"),
        "--out",
        &path("comparison.json"),
    ]))
    .unwrap();
    assert_eq!(v["score"], 50.0);
    assert_eq!(v["business_rules"]["verdict"], "FAIL");
}
#[test]
fn rejects_duplicate_keys() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("response.json"),
        r#"{"schema_version":1,"schema_version":1}"#,
    )
    .unwrap();
    let a = args(&[
        "approve",
        p.join("response.json").to_str().unwrap(),
        "--id",
        "RF-01",
        "--reviewer",
        "X",
        "--out",
        p.join("out.json").to_str().unwrap(),
    ]);
    assert!(agent::execute(&a).is_err());
}
