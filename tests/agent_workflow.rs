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
    std::fs::write(p.join("rules.json"), plan_fixture().to_string()).unwrap();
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
    std::fs::write(p.join("rules.json"), business_fixture().to_string()).unwrap();
    std::fs::write(
        p.join("stryker.json"),
        stryker_fixture(&["Timeout", "Survived", "CompileError"]).to_string(),
    )
    .unwrap();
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
fn rejects_source_as_independent_evidence() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("source.ts"),
        "export function refund(a:number,b:number,c:number){return c;}",
    )
    .unwrap();
    std::fs::write(
        p.join("copy.md"),
        std::fs::read(p.join("source.ts")).unwrap(),
    )
    .unwrap();
    std::fs::write(p.join("plan.json"), plan_fixture().to_string()).unwrap();
    for name in ["source.ts", "copy.md"] {
        let result = agent::execute(&vec![
            "prepare".into(),
            p.join("plan.json").display().to_string(),
            "--document".into(),
            p.join(name).display().to_string(),
            "--out".into(),
            p.join(format!("{name}.request")).display().to_string(),
        ]);
        assert!(result.is_err(), "accepted source evidence: {name}");
    }
}

#[test]
fn pit_native_score_counts_every_status() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(p.join("rules.json"), business_fixture().to_string()).unwrap();
    std::fs::write(p.join("pit.xml"), r#"<mutations><mutation status="KILLED"/><mutation status="NON_VIABLE"/><mutation status="SURVIVED"/></mutations>"#).unwrap();
    let v = agent::compare(&vec![
        "--rules".into(),
        p.join("rules.json").display().to_string(),
        "--pit".into(),
        p.join("pit.xml").display().to_string(),
        "--out".into(),
        p.join("out.json").display().to_string(),
    ])
    .unwrap();
    assert_eq!(v["detected"], 2);
    assert_eq!(v["denominator"], 3);
    assert!((v["score"].as_f64().unwrap() - 200.0 / 3.0).abs() < 1e-9);
    assert_eq!(v["business_rules"]["verdict"], "FAIL");
}

#[test]
fn rejects_malformed_candidates_and_tampered_proposals() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("source.ts"),
        "export function refund(a:number,b:number,c:number){return c;}",
    )
    .unwrap();
    std::fs::write(p.join("plan.json"), plan_fixture().to_string()).unwrap();
    std::fs::write(p.join("policy.md"), "Return requested amount.").unwrap();
    let path = |s: &str| p.join(s).display().to_string();
    let req = agent::execute(&args(&[
        "prepare",
        &path("plan.json"),
        "--document",
        &path("policy.md"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap();
    let response = json!({"schema_version":1,"candidates":[{"rule":{"id":"RF-01","severity":"critical","before":"return c;","after":"return a;","args":[10,0,3],"expected":3,"approved":true,"operator":"replace_return"},"rationale":"Policy","uncertainty":"none","citations":[{"path":req["documents"][0]["path"],"digest":req["documents"][0]["digest"]}]}]});
    std::fs::write(path("valid.json"), response.to_string()).unwrap();
    let duplicate = response.to_string().replacen(
        "\"schema_version\":1",
        "\"schema_version\":1,\"schema_version\":1",
        1,
    );
    std::fs::write(path("duplicate.json"), duplicate).unwrap();
    assert!(agent::execute(&args(&[
        "import",
        &path("duplicate.json"),
        "--request",
        &path("request.json"),
        "--out",
        &path("duplicate-out.json")
    ]))
    .is_err());
    let proposal = agent::execute(&args(&[
        "import",
        &path("valid.json"),
        "--request",
        &path("request.json"),
        "--out",
        &path("proposal.json"),
    ]))
    .unwrap();
    let mut accepted = vec![];
    for case in 0..5 {
        let mut v = response.clone();
        match case {
            0 => {
                v["extra"] = json!(true);
            }
            1 => {
                v["candidates"][0]["extra"] = json!(true);
            }
            2 => {
                v["candidates"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("uncertainty");
            }
            3 => {
                v["candidates"][0]["uncertainty"] = json!({});
            }
            _ => {
                v["candidates"][0]["rule"]["operator"] = json!("omit_term");
            }
        }
        std::fs::write(path("bad.json"), v.to_string()).unwrap();
        if agent::execute(&args(&[
            "import",
            &path("bad.json"),
            "--request",
            &path("request.json"),
            "--out",
            &path(&format!("bad-{case}.json")),
        ]))
        .is_ok()
        {
            accepted.push(format!("candidate-{case}"));
        }
    }
    let approval = agent::execute(&args(&[
        "approve",
        &path("proposal.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("original-approval.json"),
    ]))
    .unwrap();
    let mut edited = proposal.clone();
    edited["candidates"][0]["rule"]["expected"] = json!(4);
    std::fs::write(path("edited.json"), edited.to_string()).unwrap();
    let new_approval = agent::execute(&args(&[
        "approve",
        &path("edited.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("edited-approval.json"),
    ]))
    .unwrap();
    assert_ne!(
        approval["candidate_digest"],
        new_approval["candidate_digest"]
    );
    let mut tampered = proposal.clone();
    tampered["candidates"][0]["citations"] = json!([]);
    std::fs::write(path("tampered.json"), tampered.to_string()).unwrap();
    if agent::execute(&args(&[
        "approve",
        &path("tampered.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("approval.json"),
    ]))
    .is_ok()
    {
        accepted.push("empty-citations-approval".into());
    }
    assert!(
        accepted.is_empty(),
        "accepted malformed candidates: {accepted:?}"
    );
}

#[test]
fn rejects_malformed_native_and_business_reports() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).display().to_string();
    let business = json!({"schema_version":1,"mode":"run","verdict":"FAIL","exit_code":1,"counts":{"killed":0,"survived":1,"incomplete_links":0},"rules":[],"inputs":{},"baseline":[],"mutants":[],"runs":[],"policy":{},"errors":[]});
    std::fs::write(path("business.json"), business.to_string()).unwrap();
    let mut accepted = vec![];
    for (name, kind, report) in [
        (
            "unclosed",
            "--pit",
            "<mutations><mutation status=\"KILLED\"/>",
        ),
        (
            "root",
            "--pit",
            "<outside><mutation status=\"KILLED\"/></outside>",
        ),
        (
            "schema",
            "--stryker",
            r#"{"files":{"a":{"mutants":[{"status":"Killed"}]}}}"#,
        ),
    ] {
        std::fs::write(path(name), report).unwrap();
        if agent::compare(&args(&[
            "--rules",
            &path("business.json"),
            kind,
            &path(name),
            "--out",
            &path(&format!("{name}.out")),
        ]))
        .is_ok()
        {
            accepted.push(name);
        }
    }
    std::fs::write(
        path("pit.xml"),
        "<mutations><mutation status=\"KILLED\"/></mutations>",
    )
    .unwrap();
    for (name, v) in [
        ("incomplete", json!({"schema_version":1,"verdict":"FAIL"})),
        ("arbitrary", {
            let mut v = business;
            v["verdict"] = json!("anything");
            v
        }),
    ] {
        std::fs::write(path(name), v.to_string()).unwrap();
        if agent::compare(&args(&[
            "--rules",
            &path(name),
            "--pit",
            &path("pit.xml"),
            "--out",
            &path(&format!("{name}.out")),
        ]))
        .is_ok()
        {
            accepted.push(name);
        }
    }
    assert!(
        accepted.is_empty(),
        "accepted invalid reports: {accepted:?}"
    );
}

fn business_fixture() -> serde_json::Value {
    json!({"schema_version":1,"mode":"run","verdict":"FAIL","exit_code":1,"counts":{"killed":0,"survived":1,"incomplete_links":0},"rules":[],"inputs":{},"baseline":[],"mutants":[],"runs":[],"policy":{},"errors":[]})
}
fn stryker_fixture(statuses: &[&str]) -> serde_json::Value {
    json!({"schemaVersion":"2.0","thresholds":{"high":80,"low":60},"files":{"a.ts":{"language":"typescript","source":"return a;","mutants":statuses.iter().enumerate().map(|(i,s)|json!({"id":i.to_string(),"mutatorName":"Return","location":{"start":{"line":1,"column":1},"end":{"line":1,"column":9}},"status":s})).collect::<Vec<_>>()}}})
}

fn plan_fixture() -> serde_json::Value {
    json!({"version":1,"language":"typescript","module":"source.ts","function":"refund","runner":"vitest","timeout_seconds":30,"policy":{"critical":100,"high":90,"normal":80},"rules":[]})
}

#[test]
fn pit_detected_statuses_match_native_contract() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(p.join("rules.json"), business_fixture().to_string()).unwrap();
    let statuses = [
        "KILLED",
        "TIMED_OUT",
        "NON_VIABLE",
        "MEMORY_ERROR",
        "RUN_ERROR",
        "EQUIVALENT",
        "SURVIVED",
        "NO_COVERAGE",
        "STARTED",
        "NOT_STARTED",
    ];
    let xml = format!(
        "<mutations>{}</mutations>",
        statuses
            .iter()
            .map(|s| format!("<mutation status=\"{s}\"/>"))
            .collect::<String>()
    );
    std::fs::write(p.join("pit.xml"), xml).unwrap();
    let v = agent::compare(&vec![
        "--rules".into(),
        p.join("rules.json").display().to_string(),
        "--pit".into(),
        p.join("pit.xml").display().to_string(),
        "--out".into(),
        p.join("out.json").display().to_string(),
    ])
    .unwrap();
    assert_eq!(v["detected"], 6);
    assert_eq!(v["denominator"], 10);
    assert_eq!(v["score"], 60.0);
}

#[test]
fn compare_preserves_invalid_business_report_and_rejects_malformed_variants() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).display().to_string();
    std::fs::write(
        path("pit.xml"),
        "<mutations><mutation status=\"KILLED\"/></mutations>",
    )
    .unwrap();
    let mut report = business_fixture();
    report["verdict"] = json!("INVALID");
    report["exit_code"] = json!(2);
    report["counts"] = serde_json::Value::Null;
    report["score"] = serde_json::Value::Null;
    report["errors"] = json!([{"code":"INVALID_INPUT","affected_id":null,"message":"Invalid input","recovery":"Correct the input"}]);
    for mode in ["run", "improve"] {
        report["mode"] = json!(mode);
        std::fs::write(path("rules.json"), report.to_string()).unwrap();
        let result = agent::compare(&args(&[
            "--rules",
            &path("rules.json"),
            "--pit",
            &path("pit.xml"),
            "--out",
            &path("out.json"),
        ]))
        .expect("contract-valid INVALID report must be accepted");
        assert_eq!(result["business_rules"], report);
        std::fs::remove_file(path("out.json")).unwrap();
    }
    for (key, value) in [
        ("exit_code", json!(1)),
        (
            "counts",
            json!({"killed":0,"survived":0,"incomplete_links":0}),
        ),
        ("counts", json!({"killed":"bad"})),
    ] {
        let mut malformed = report.clone();
        malformed[key] = value;
        std::fs::write(path("rules.json"), malformed.to_string()).unwrap();
        assert!(agent::compare(&args(&[
            "--rules",
            &path("rules.json"),
            "--pit",
            &path("pit.xml"),
            "--out",
            &path("out.json")
        ]))
        .is_err());
    }
}
