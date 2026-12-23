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
        "export function refund(a:number,b:number,c:number):number{return c;}",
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
        "export function refund(a:number,b:number,c:number):number{return c;}",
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
        "export function refund(a:number,b:number,c:number):number{return c;}",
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

static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct EnvGuard {
    key: String,
    previous: Option<String>,
}

impl EnvGuard {
    fn set(key: &str, value: &str) -> Self {
        let previous = std::env::var(key).ok();
        std::env::set_var(key, value);
        Self {
            key: key.to_string(),
            previous,
        }
    }

    fn unset(key: &str) -> Self {
        let previous = std::env::var(key).ok();
        std::env::remove_var(key);
        Self {
            key: key.to_string(),
            previous,
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.previous {
            Some(v) => std::env::set_var(&self.key, v),
            None => std::env::remove_var(&self.key),
        }
    }
}

#[derive(Debug)]
struct CapturedRequest {
    method: String,
    target: String,
    headers: std::collections::BTreeMap<String, String>,
    body: String,
}

fn read_http_request(stream: &mut std::net::TcpStream) -> CapturedRequest {
    use std::io::{BufRead, BufReader, Read};
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).unwrap();
    let mut parts = request_line.trim_end().split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("").to_string();
    let mut headers = std::collections::BTreeMap::new();
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            let key = name.trim().to_ascii_lowercase();
            let val = value.trim().to_string();
            if key == "content-length" {
                content_length = val.parse().unwrap_or(0);
            }
            headers.insert(key, val);
        }
    }
    let mut body_bytes = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body_bytes).unwrap();
    }
    CapturedRequest {
        method,
        target,
        headers,
        body: String::from_utf8(body_bytes).unwrap(),
    }
}

struct MockServer {
    addr: String,
    rx: std::sync::mpsc::Receiver<CapturedRequest>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl MockServer {
    fn recv(&self) -> CapturedRequest {
        self.rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
    }

    fn finish(mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn spawn_mock_http_server(bind_addr: &str, status: u16, response_body: String) -> MockServer {
    use std::io::Write;
    let listener = std::net::TcpListener::bind(bind_addr).unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let host_port = match addr {
        std::net::SocketAddr::V4(v4) => format!("{}:{}", v4.ip(), v4.port()),
        std::net::SocketAddr::V6(v6) => format!("[{}]:{}", v6.ip(), v6.port()),
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_flag = stop.clone();
    let handle = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !stop_flag.load(std::sync::atomic::Ordering::Relaxed)
            && std::time::Instant::now() < deadline
        {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let req = read_http_request(&mut stream);
                    let _ = tx.send(req);
                    let reason = match status {
                        200 => "OK",
                        401 => "Unauthorized",
                        500 => "Internal Server Error",
                        _ => "Status",
                    };
                    let reply = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        response_body.len(),
                        response_body
                    );
                    let _ = stream.write_all(reply.as_bytes());
                    let _ = stream.flush();
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });
    MockServer {
        addr: host_port,
        rx,
        stop,
        handle: Some(handle),
    }
}

fn prepare_test_request(dir: &std::path::Path) -> serde_json::Value {
    std::fs::write(
        dir.join("source.ts"),
        "export function refund(a:number,b:number,c:number):number{return c;}",
    )
    .unwrap();
    std::fs::write(dir.join("rules.json"), plan_fixture().to_string()).unwrap();
    std::fs::write(dir.join("business.md"), "Return requested amount.").unwrap();
    let path = |s: &str| dir.join(s).to_str().unwrap().to_owned();
    agent::execute(&args(&[
        "prepare",
        &path("rules.json"),
        "--document",
        &path("business.md"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap()
}

fn valid_candidate_response(req: &serde_json::Value) -> serde_json::Value {
    let cite = json!({
        "path": req["documents"][0]["path"],
        "digest": req["documents"][0]["digest"]
    });
    json!({
        "schema_version": 1,
        "candidates": [{
            "rule": {
                "id": "RF-01",
                "severity": "critical",
                "before": "return c;",
                "after": "return a;",
                "args": [10, 0, 3],
                "expected": 3,
                "approved": true,
                "operator": "replace_return"
            },
            "rationale": "Business document requires requested amount",
            "uncertainty": "none",
            "citations": [cite]
        }]
    })
}

#[test]
fn generate_openai_anthropic_gemini_via_loopback() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let candidate_json = valid_candidate_response(&req).to_string();

    // 1. OpenAI
    let openai_key = "sk-test-openai-secret-123";
    let _g_openai = EnvGuard::set("RULEMUT_TEST_OPENAI_KEY_1", openai_key);
    let openai_body = json!({"choices": [{"message": {"content": candidate_json}}]}).to_string();
    let openai_srv = spawn_mock_http_server("127.0.0.1:0", 200, openai_body);
    let openai_url = format!("http://{}/v1/chat/completions", openai_srv.addr);
    let openai_proposals = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &openai_url,
        "--api-key-env",
        "RULEMUT_TEST_OPENAI_KEY_1",
        "--out",
        &path("proposals-openai.json"),
    ]))
    .unwrap();
    let captured = openai_srv.recv();
    openai_srv.finish();
    assert_eq!(captured.method, "POST");
    assert_eq!(
        captured.headers.get("authorization").map(String::as_str),
        Some("Bearer sk-test-openai-secret-123")
    );
    assert!(captured
        .body
        .contains(req["documents"][0]["digest"].as_str().unwrap()));
    assert_eq!(openai_proposals["schema_version"], 1);
    assert_eq!(openai_proposals["request"], req);
    assert_eq!(openai_proposals["documents"], req["documents"]);
    assert_eq!(
        openai_proposals["request_digest"].as_str().unwrap().len(),
        64
    );
    assert_eq!(openai_proposals["candidates"][0]["rule"]["approved"], false);
    assert!(!std::fs::read_to_string(path("proposals-openai.json"))
        .unwrap()
        .contains(openai_key));
    let approved_openai = agent::execute(&args(&[
        "approve",
        &path("proposals-openai.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("approval-openai.json"),
    ]))
    .unwrap();
    assert_eq!(approved_openai["rule"]["approved"], true);

    // 2. Anthropic
    let anthropic_key = "sk-test-anthropic-secret-456";
    let _g_anthropic = EnvGuard::set("RULEMUT_TEST_ANTHROPIC_KEY_1", anthropic_key);
    let anthropic_body = json!({"content": [{"type": "text", "text": candidate_json}]}).to_string();
    let anthropic_srv = spawn_mock_http_server("127.0.0.1:0", 200, anthropic_body);
    let anthropic_url = format!("http://{}/v1/messages", anthropic_srv.addr);
    let anthropic_proposals = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "anthropic",
        "--endpoint",
        &anthropic_url,
        "--api-key-env",
        "RULEMUT_TEST_ANTHROPIC_KEY_1",
        "--out",
        &path("proposals-anthropic.json"),
    ]))
    .unwrap();
    let captured = anthropic_srv.recv();
    anthropic_srv.finish();
    assert_eq!(captured.method, "POST");
    assert_eq!(
        captured.headers.get("x-api-key").map(String::as_str),
        Some(anthropic_key)
    );
    assert!(captured.headers.contains_key("anthropic-version"));
    assert!(captured
        .body
        .contains(req["documents"][0]["digest"].as_str().unwrap()));
    assert_eq!(
        anthropic_proposals["candidates"][0]["rule"]["approved"],
        false
    );
    assert!(!std::fs::read_to_string(path("proposals-anthropic.json"))
        .unwrap()
        .contains(anthropic_key));
    agent::execute(&args(&[
        "approve",
        &path("proposals-anthropic.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("approval-anthropic.json"),
    ]))
    .unwrap();

    // 3. Gemini (with markdown fence wrapping to test extraction, and header-only auth)
    let gemini_key = "sk-test-gemini-secret-789";
    let _g_gemini = EnvGuard::set("RULEMUT_TEST_GEMINI_KEY_1", gemini_key);
    let fenced_json = format!("```json\n{candidate_json}\n```");
    let gemini_body =
        json!({"candidates": [{"content": {"parts": [{"text": fenced_json}]}}]}).to_string();
    let gemini_srv = spawn_mock_http_server("127.0.0.1:0", 200, gemini_body);
    let gemini_url = format!(
        "http://{}/v1beta/models/gemini-2.5-flash:generateContent",
        gemini_srv.addr
    );
    let gemini_proposals = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "gemini",
        "--endpoint",
        &gemini_url,
        "--api-key-env",
        "RULEMUT_TEST_GEMINI_KEY_1",
        "--out",
        &path("proposals-gemini.json"),
    ]))
    .unwrap();
    let captured = gemini_srv.recv();
    gemini_srv.finish();
    assert_eq!(captured.method, "POST");
    assert_eq!(
        captured.headers.get("x-goog-api-key").map(String::as_str),
        Some(gemini_key)
    );
    assert!(!captured.target.contains('?'));
    assert!(!captured.target.contains(gemini_key));
    assert!(captured
        .body
        .contains(req["documents"][0]["digest"].as_str().unwrap()));
    assert_eq!(gemini_proposals["candidates"][0]["rule"]["approved"], false);
    assert!(!std::fs::read_to_string(path("proposals-gemini.json"))
        .unwrap()
        .contains(gemini_key));
    agent::execute(&args(&[
        "approve",
        &path("proposals-gemini.json"),
        "--id",
        "RF-01",
        "--reviewer",
        "Owner",
        "--out",
        &path("approval-gemini.json"),
    ]))
    .unwrap();
}

#[test]
fn generate_command_provider() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let resp = valid_candidate_response(&req).to_string();
    let script_path = p.join("mock_provider.py");
    std::fs::write(
        &script_path,
        format!(
            "import json, sys\nreq = json.load(sys.stdin)\nassert req['schema_version'] == 2\nprint({:?})\n",
            resp
        ),
    )
    .unwrap();
    let cmd = format!("python3 {}", script_path.display());
    let proposals = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "command",
        "--provider-cmd",
        &cmd,
        "--out",
        &path("proposals.json"),
    ]))
    .unwrap();
    assert_eq!(proposals["candidates"][0]["rule"]["approved"], false);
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

    assert!(agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "command",
        "--provider-cmd",
        "exit 7",
        "--out",
        &path("fail-exit.json"),
    ]))
    .is_err());

    assert!(agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "command",
        "--provider-cmd",
        "sleep 3",
        "--timeout-seconds",
        "1",
        "--out",
        &path("fail-timeout.json"),
    ]))
    .is_err());
}

#[test]
fn generate_rejects_non_loopback_without_allow_external_send() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let _g = EnvGuard::set("RULEMUT_TEST_LOOPBACK_KEY", "sk-dummy-loopback");

    for (i, endpoint) in [
        "https://api.openai.com/v1/chat/completions",
        "http://example.com/v1",
        "http://localhost.evil.com/v1",
        "http://localhost@evil.com/v1",
        "file:///tmp/x",
    ]
    .iter()
    .enumerate()
    {
        let out = path(&format!("rejected-{i}.json"));
        let res = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            "openai",
            "--endpoint",
            endpoint,
            "--api-key-env",
            "RULEMUT_TEST_LOOPBACK_KEY",
            "--out",
            &out,
        ]));
        assert!(res.is_err(), "expected rejection for endpoint {endpoint}");
    }

    let candidate_json = valid_candidate_response(&req).to_string();
    let openai_body = json!({"choices": [{"message": {"content": candidate_json}}]}).to_string();

    // 127.0.0.1 without --allow-external-send
    let srv_v4 = spawn_mock_http_server("127.0.0.1:0", 200, openai_body.clone());
    assert!(agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &format!("http://{}/v1/chat/completions", srv_v4.addr),
        "--out",
        &path("allow-v4.json"),
    ]))
    .is_ok());
    srv_v4.finish();

    // localhost without --allow-external-send
    let srv_local = spawn_mock_http_server("127.0.0.1:0", 200, openai_body.clone());
    let local_port = srv_local.addr.rsplit(':').next().unwrap().to_owned();
    assert!(agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &format!("http://localhost:{local_port}/v1/chat/completions"),
        "--out",
        &path("allow-localhost.json"),
    ]))
    .is_ok());
    srv_local.finish();

    // [::1] without --allow-external-send
    let srv_v6 = spawn_mock_http_server("[::1]:0", 200, openai_body);
    assert!(agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &format!("http://{}/v1/chat/completions", srv_v6.addr),
        "--out",
        &path("allow-v6.json"),
    ]))
    .is_ok());
    srv_v6.finish();
}

#[test]
fn generate_rejects_missing_api_key_and_never_leaks_secret() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    prepare_test_request(p);

    // 1. Missing --api-key-env before any HTTP connection
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let res = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &format!("http://{addr}/v1/chat/completions"),
        "--api-key-env",
        "RULEMUT_MISSING_KEY_XYZ",
        "--out",
        &path("missing-env.json"),
    ]));
    assert!(res.is_err());
    assert!(
        listener.accept().is_err(),
        "HTTP connection should not be attempted when api-key-env is missing"
    );

    // 2. Non-loopback endpoint with --allow-external-send when default OPENAI_API_KEY is unset
    {
        let _unset = EnvGuard::unset("OPENAI_API_KEY");
        let res = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            "openai",
            "--endpoint",
            "https://api.openai.com/v1/chat/completions",
            "--allow-external-send",
            "--out",
            &path("missing-default-key.json"),
        ]));
        assert!(res.is_err());
    }

    // 3. HTTP 401 and 500 echoing secret must scrub secret from error message
    let secret = "sk-secret-do-not-leak-999";
    let _g = EnvGuard::set("RULEMUT_TEST_SECRET_SCRUB", secret);
    for (idx, status) in [401u16, 500u16].iter().enumerate() {
        let err_body = json!({"error": format!("auth failed for {secret}")}).to_string();
        let srv = spawn_mock_http_server("127.0.0.1:0", *status, err_body);
        let err = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            "openai",
            "--endpoint",
            &format!("http://{}/v1/chat/completions", srv.addr),
            "--api-key-env",
            "RULEMUT_TEST_SECRET_SCRUB",
            "--out",
            &path(&format!("err-{idx}.json")),
        ]))
        .unwrap_err();
        let _ = srv.recv();
        srv.finish();
        assert!(
            !err.contains(secret),
            "error leaked secret on HTTP {status}: {err}"
        );
    }
}

#[test]
fn generate_enforces_import_validation_and_citations() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let base = valid_candidate_response(&req);

    // 1. Forged citation digest
    let mut forged = base.clone();
    forged["candidates"][0]["citations"][0]["digest"] = json!("forged");

    // 2. Empty uncertainty
    let mut empty_uncertainty = base.clone();
    empty_uncertainty["candidates"][0]["uncertainty"] = json!("   ");

    // 3. Duplicate rule.id
    let mut dup_id = base.clone();
    let second = dup_id["candidates"][0].clone();
    dup_id["candidates"].as_array_mut().unwrap().push(second);

    // 4. Duplicate JSON keys inside candidate payload
    let dup_key = base.to_string().replacen(
        "\"schema_version\":1",
        "\"schema_version\":1,\"schema_version\":1",
        1,
    );

    // 5. Invalid operator shape
    let mut bad_op = base.clone();
    bad_op["candidates"][0]["rule"]["operator"] = json!("omit_term");

    let cases = [
        ("forged-citation", forged.to_string()),
        ("empty-uncertainty", empty_uncertainty.to_string()),
        ("duplicate-rule-id", dup_id.to_string()),
        ("duplicate-json-key", dup_key),
        ("invalid-operator", bad_op.to_string()),
    ];

    for (name, content) in cases {
        let openai_body = json!({"choices": [{"message": {"content": content}}]}).to_string();
        let srv = spawn_mock_http_server("127.0.0.1:0", 200, openai_body);
        let res = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            "openai",
            "--endpoint",
            &format!("http://{}/v1/chat/completions", srv.addr),
            "--out",
            &path(&format!("bad-{name}.json")),
        ]));
        let _ = srv.recv();
        srv.finish();
        assert!(res.is_err(), "expected validation failure for case {name}");
    }
}

#[test]
fn generate_and_approve_accepts_phase2_typed_rules_and_operators() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    std::fs::write(
        p.join("pricing.ts"),
        "export function quote(units: number, price: number, vip: boolean, code: string): string { if (units <= 0) { throw new Error('bad'); } if (vip && code === 'VIP') { return 'vip'; } return String(units * price); }",
    )
    .unwrap();
    let plan = json!({
        "version": 1,
        "language": "typescript",
        "module": "pricing.ts",
        "function": "quote",
        "runner": "vitest",
        "timeout_seconds": 30,
        "policy": { "critical": 100, "high": 100, "normal": 80 },
        "rules": []
    });
    std::fs::write(p.join("rules.json"), plan.to_string()).unwrap();
    std::fs::write(
        p.join("business.md"),
        "Reject non-positive units and multiply price by units for standard customers.",
    )
    .unwrap();
    let req = agent::execute(&args(&[
        "prepare",
        &path("rules.json"),
        "--document",
        &path("business.md"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap();
    let cite =
        json!({"path": req["documents"][0]["path"], "digest": req["documents"][0]["digest"]});
    let response = json!({
        "schema_version": 1,
        "candidates": [
            {
                "rule": {
                    "id": "PR-01",
                    "severity": "critical",
                    "before": "units <= 0",
                    "after": "units > 0",
                    "args": [0, 10.5, false, "STD"],
                    "expected": {"exception": "Error", "message": "bad"},
                    "approved": true,
                    "operator": "negate_condition"
                },
                "rationale": "Units below or equal to zero must fail",
                "uncertainty": "none",
                "citations": [cite]
            },
            {
                "rule": {
                    "id": "PR-02",
                    "severity": "high",
                    "before": "units * price",
                    "after": "units / price",
                    "args": [2, 3.5, true, "STD"],
                    "expected": "7",
                    "approved": true,
                    "operator": "swap_arithmetic"
                },
                "rationale": "Standard quote multiplies units by price",
                "uncertainty": "none",
                "citations": [cite]
            }
        ]
    });
    let openai_body =
        json!({"choices": [{"message": {"content": response.to_string()}}]}).to_string();
    let srv = spawn_mock_http_server("127.0.0.1:0", 200, openai_body);
    let proposals = agent::execute(&args(&[
        "generate",
        &path("request.json"),
        "--provider",
        "openai",
        "--endpoint",
        &format!("http://{}/v1/chat/completions", srv.addr),
        "--out",
        &path("proposals.json"),
    ]))
    .unwrap();
    let _ = srv.recv();
    srv.finish();
    assert_eq!(proposals["candidates"].as_array().unwrap().len(), 2);
    assert_eq!(proposals["candidates"][0]["rule"]["approved"], false);
    assert_eq!(proposals["candidates"][1]["rule"]["approved"], false);

    let approved = agent::execute(&args(&[
        "approve",
        &path("proposals.json"),
        "--id",
        "PR-01",
        "--reviewer",
        "Rule owner",
        "--out",
        &path("approval.json"),
    ]))
    .unwrap();
    assert_eq!(approved["rule"]["approved"], true);
    assert_eq!(approved["rule"]["operator"], "negate_condition");
    assert_eq!(approved["rule"]["args"].as_array().unwrap().len(), 4);
}

fn repo(path: &str) -> String {
    format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))
}

fn sha256(content: &str) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(content.as_bytes()))
}

fn empty_template(dir: &std::path::Path, example: &str) -> (String, String, String) {
    let mut plan: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(repo(&format!("examples/{example}/rules.json"))).unwrap(),
    )
    .unwrap();
    plan["rules"] = json!([]);
    let module = plan["module"].as_str().unwrap().to_owned();
    let source = std::fs::read_to_string(repo(&format!("examples/{example}/{module}"))).unwrap();
    let target = dir.join(&module);
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, &source).unwrap();
    let plan_path = dir.join("rules.json");
    std::fs::write(&plan_path, plan.to_string()).unwrap();
    (plan_path.to_str().unwrap().into(), module, source)
}

#[test]
fn source_only_request_binds_the_inspected_source() {
    for example in ["java", "typescript"] {
        let d = tempfile::tempdir().unwrap();
        let (plan, module, source) = empty_template(d.path(), example);
        let out = d.path().join("request.json");
        let request = agent::execute(&args(&["prepare", &plan, "--out", out.to_str().unwrap()]))
            .expect("prepare must not need a business document");
        assert_eq!(request["schema_version"], 2);
        assert_eq!(request["documents"], json!([]));
        assert_eq!(request["source"], source);
        assert_eq!(
            request["source_ref"],
            json!({"path": module, "digest": sha256(&source)})
        );
    }
}

#[test]
fn source_only_request_rejects_missing_or_unsafe_modules() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("outside.ts"),
        "export function f(): number { return 1; }",
    )
    .unwrap();
    let project = d.path().join("project");
    std::fs::create_dir(&project).unwrap();
    std::os::unix::fs::symlink(d.path().join("outside.ts"), project.join("link.ts")).unwrap();
    for module in ["absent.ts", "../outside.ts", "link.ts"] {
        let mut plan = plan_fixture();
        plan["module"] = json!(module);
        let plan_path = project.join("rules.json");
        std::fs::write(&plan_path, plan.to_string()).unwrap();
        let out = project.join("request.json");
        assert!(
            agent::execute(&args(&[
                "prepare",
                plan_path.to_str().unwrap(),
                "--out",
                out.to_str().unwrap(),
            ]))
            .is_err(),
            "accepted module {module}"
        );
        assert!(!out.exists());
    }
}

#[test]
fn citation_binds_to_source_or_document_only() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let request = prepare_test_request(p);
    let source = &request["source_ref"];
    let document = json!({"path": request["documents"][0]["path"], "digest": request["documents"][0]["digest"]});
    let import = |name: &str, citation: &serde_json::Value, request: &serde_json::Value| {
        let mut response = valid_candidate_response(request);
        response["candidates"][0]["citations"] = json!([citation]);
        std::fs::write(path("citation-request.json"), request.to_string()).unwrap();
        std::fs::write(path("citation-response.json"), response.to_string()).unwrap();
        agent::execute(&args(&[
            "import",
            &path("citation-response.json"),
            "--request",
            &path("citation-request.json"),
            "--out",
            &path(name),
        ]))
    };
    for (name, citation) in [("source.json", source), ("document.json", &document)] {
        import(name, citation, &request).expect("a bound citation must pass");
        agent::execute(&args(&[
            "approve",
            &path(name),
            "--id",
            "RF-01",
            "--reviewer",
            "Owner",
            "--out",
            &path(&format!("approval-{name}")),
        ]))
        .expect("a bound citation must pass approval");
    }
    for (name, citation) in [
        (
            "forged-digest.json",
            json!({"path": source["path"], "digest": document["digest"]}),
        ),
        (
            "forged-path.json",
            json!({"path": "other.ts", "digest": source["digest"]}),
        ),
    ] {
        assert!(import(name, &citation, &request).is_err(), "{name}");
        assert!(!p.join(name).exists());
    }
    let changed_source = "export function refund(a:number):number{return a;}";
    for (name, key, value) in [
        ("edited-path.json", "path", json!("other.ts")),
        (
            "edited-digest.json",
            "digest",
            json!(sha256(changed_source)),
        ),
    ] {
        let mut edited = request.clone();
        edited["source_ref"][key] = value;
        let citation = edited["source_ref"].clone();
        assert!(import(name, &citation, &edited).is_err(), "{name}");
    }
}

#[test]
fn citation_request_version_1_asks_for_a_new_prepare() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let request = prepare_test_request(p);
    let response = valid_candidate_response(&request);
    let mut old = request.clone();
    old["schema_version"] = json!(1);
    old.as_object_mut().unwrap().remove("source_ref");
    std::fs::write(path("old.json"), old.to_string()).unwrap();
    std::fs::write(path("response.json"), response.to_string()).unwrap();
    let error = agent::execute(&args(&[
        "import",
        &path("response.json"),
        "--request",
        &path("old.json"),
        "--out",
        &path("proposals.json"),
    ]))
    .unwrap_err();
    assert!(error.contains("agent prepare"), "{error}");
}

#[test]
fn instructions_define_the_response_contract() {
    let d = tempfile::tempdir().unwrap();
    let (plan, _, _) = empty_template(d.path(), "java");
    let out = d.path().join("request.json");
    let request =
        agent::execute(&args(&["prepare", &plan, "--out", out.to_str().unwrap()])).unwrap();
    let instructions = request["instructions"].as_str().unwrap();
    for item in [
        "source_ref",
        "schema_version",
        "candidates",
        "rule",
        "rationale",
        "uncertainty",
        "citations",
        "id",
        "severity",
        "before",
        "after",
        "args",
        "expected",
        "approved",
        "operator",
        "^[A-Z][A-Z0-9]*-[0-9]+$",
        "critical",
        "high",
        "normal",
        "\"limit\"",
        "IllegalArgumentException",
        "RangeError",
        "exception",
        "message",
        "omit_term",
        "boundary",
        "replace_return",
        "negate_condition",
        "swap_arithmetic",
        "swap_logical",
        "remove_conditional",
        "exactly one",
    ] {
        assert!(instructions.contains(item), "instructions omit {item}");
    }
}

#[test]
fn api_provider_names_send_the_specified_request() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let answer = valid_candidate_response(&req).to_string();
    let chat = json!({"choices": [{"finish_reason": "stop", "message": {"content": answer}}]});
    let messages =
        json!({"stop_reason": "end_turn", "content": [{"type": "text", "text": answer}]});
    let gemini = json!({"candidates": [{"content": {"parts": [{"text": answer}]}}]});
    let _keys = [
        EnvGuard::set("OPENAI_API_KEY", "sentinel-openai"),
        EnvGuard::set("ANTHROPIC_API_KEY", "sentinel-anthropic"),
        EnvGuard::set("XAI_API_KEY", "sentinel-xai"),
        EnvGuard::set("GEMINI_API_KEY", "sentinel-gemini"),
    ];
    for (name, header, value, model, reply) in [
        (
            "openai",
            "authorization",
            "Bearer sentinel-openai",
            Some("gpt-4o-mini"),
            &chat,
        ),
        (
            "gpt",
            "authorization",
            "Bearer sentinel-openai",
            Some("gpt-4o-mini"),
            &chat,
        ),
        (
            "anthropic",
            "x-api-key",
            "sentinel-anthropic",
            Some("claude-sonnet-4-20250514"),
            &messages,
        ),
        (
            "claude",
            "x-api-key",
            "sentinel-anthropic",
            Some("claude-sonnet-4-20250514"),
            &messages,
        ),
        (
            "grok",
            "authorization",
            "Bearer sentinel-xai",
            Some("grok-4.7"),
            &chat,
        ),
        ("gemini", "x-goog-api-key", "sentinel-gemini", None, &gemini),
    ] {
        let server = spawn_mock_http_server("127.0.0.1:0", 200, reply.to_string());
        let proposals = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            name,
            "--endpoint",
            &format!("http://{}/answer", server.addr),
            "--out",
            &path(&format!("{name}.json")),
        ]))
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let captured = server.recv();
        server.finish();
        assert_eq!(
            captured.headers.get(header).map(String::as_str),
            Some(value)
        );
        let body: serde_json::Value = serde_json::from_str(&captured.body).unwrap();
        assert_eq!(body["model"].as_str(), model, "{name}");
        assert_eq!(body.get("temperature"), None, "{name}");
        if header == "x-api-key" {
            assert_eq!(captured.headers["anthropic-version"], "2023-06-01");
            assert_eq!(body["max_tokens"], 16000);
        }
        assert!(captured
            .body
            .contains(req["source_ref"]["digest"].as_str().unwrap()));
        assert_eq!(proposals["candidates"][0]["rule"]["approved"], false);
    }
}

#[test]
fn api_provider_rejects_a_truncated_answer() {
    let _env_lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    let req = prepare_test_request(p);
    let answer = valid_candidate_response(&req).to_string();
    let chat = json!({"choices": [{"finish_reason": "length", "message": {"content": answer}}]});
    let messages =
        json!({"stop_reason": "max_tokens", "content": [{"type": "text", "text": answer}]});
    for (name, reply) in [("openai", &chat), ("grok", &chat), ("anthropic", &messages)] {
        let server = spawn_mock_http_server("127.0.0.1:0", 200, reply.to_string());
        let out = path(&format!("{name}.json"));
        let result = agent::execute(&args(&[
            "generate",
            &path("request.json"),
            "--provider",
            name,
            "--endpoint",
            &format!("http://{}/answer", server.addr),
            "--out",
            &out,
        ]));
        server.finish();
        assert!(result.is_err(), "{name} accepted a truncated answer");
        assert!(!std::path::Path::new(&out).exists());
    }
}

#[test]
fn source_check_rejects_the_set_and_saves_the_response() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let path = |s: &str| p.join(s).to_str().unwrap().to_owned();
    std::fs::write(
        p.join("source.ts"),
        "export function pick(a: number, b: number): number { if (a > b) return a; if (b > 5) return a; return b; }",
    )
    .unwrap();
    let mut plan = plan_fixture();
    plan["function"] = json!("pick");
    std::fs::write(p.join("rules.json"), plan.to_string()).unwrap();
    let request = agent::execute(&args(&[
        "prepare",
        &path("rules.json"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap();
    let candidate = |id: &str, before: &str, args: serde_json::Value| {
        json!({
            "rule": {"id": id, "severity": "high", "before": before, "after": "return 0;",
                "args": args, "expected": 2, "approved": false, "operator": "replace_return"},
            "rationale": "Return the selected value", "uncertainty": "none",
            "citations": [request["source_ref"]]
        })
    };
    let valid = candidate("OK-01", "return b;", json!([1, 2]));
    for (name, bad, code) in [
        (
            "absent",
            candidate("BAD-01", "return q;", json!([1, 2])),
            "STALE_TARGET",
        ),
        (
            "ambiguous",
            candidate("BAD-02", "return a;", json!([1, 2])),
            "STALE_TARGET",
        ),
        (
            "arguments",
            candidate("BAD-03", "return b;", json!(["1", "2"])),
            "INVALID_PLAN",
        ),
    ] {
        let response = json!({"schema_version": 1, "candidates": [valid, bad]});
        std::fs::write(path("response.json"), response.to_string()).unwrap();
        let command = format!("cat > /dev/null; cat '{}'", path("response.json"));
        let out = path(&format!("{name}.json"));
        let generate = || {
            agent::execute(&args(&[
                "generate",
                &path("request.json"),
                "--provider",
                "command",
                "--provider-cmd",
                &command,
                "--out",
                &out,
            ]))
        };
        let error = generate().expect_err(name);
        assert!(
            error.contains(bad["rule"]["id"].as_str().unwrap()),
            "{error}"
        );
        assert!(error.contains(code), "{error}");
        assert!(!std::path::Path::new(&out).exists());
        let rejected = format!("{out}.rejected.json");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&rejected).unwrap()).unwrap();
        assert_eq!(saved, response);

        std::fs::write(&rejected, "keep").unwrap();
        assert!(generate().is_err());
        assert_eq!(std::fs::read_to_string(&rejected).unwrap(), "keep");

        assert!(agent::execute(&args(&[
            "import",
            &path("response.json"),
            "--request",
            &path("request.json"),
            "--out",
            &out,
        ]))
        .is_err());
        assert!(!std::path::Path::new(&out).exists());
    }
}

/// Prepare two approved candidates for a TypeScript project whose template has another rule.
fn approved_project(dir: &std::path::Path) -> serde_json::Value {
    let path = |s: &str| dir.join(s).to_str().unwrap().to_owned();
    let (_, _, _) = empty_template(dir, "typescript");
    let mut plan: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path("rules.json")).unwrap()).unwrap();
    plan["rules"] = json!([{"id": "TPL-01", "severity": "high", "before": "return requested;",
        "after": "return prior;", "args": [10, 0, 1], "expected": 1, "approved": false,
        "operator": "replace_return"}]);
    std::fs::write(path("rules.json"), plan.to_string()).unwrap();
    let request = agent::execute(&args(&[
        "prepare",
        &path("rules.json"),
        "--out",
        &path("request.json"),
    ]))
    .unwrap();
    let candidate = |id: &str, before: &str, after: &str, operator: &str, args, expected| {
        json!({"rule": {"id": id, "severity": "critical", "before": before, "after": after,
            "args": args, "expected": expected, "approved": false, "operator": operator},
            "rationale": "Refund limit", "uncertainty": "none", "citations": [request["source_ref"]]})
    };
    let response = json!({"schema_version": 1, "candidates": [
        candidate("RF-01", "captured - prior", "captured", "omit_term", json!([10000, 7000, 3001]), json!("limit")),
        candidate("RF-02", "requested > remaining", "requested >= remaining", "boundary", json!([10000, 0, 10000]), json!(10000)),
    ]});
    std::fs::write(path("response.json"), response.to_string()).unwrap();
    agent::execute(&args(&[
        "import",
        &path("response.json"),
        "--request",
        &path("request.json"),
        "--out",
        &path("proposals.json"),
    ]))
    .unwrap();
    for id in ["RF-01", "RF-02"] {
        agent::execute(&args(&[
            "approve",
            &path("proposals.json"),
            "--id",
            id,
            "--reviewer",
            "Owner",
            "--out",
            &path(&format!("{id}.json")),
        ]))
        .unwrap();
    }
    plan
}

#[test]
fn assemble_writes_only_the_approved_rules() {
    let d = tempfile::tempdir().unwrap();
    let path = |s: &str| d.path().join(s).to_str().unwrap().to_owned();
    let mut expected = approved_project(d.path());
    let summary = agent::execute(&args(&[
        "assemble",
        &path("proposals.json"),
        "--approval",
        &path("RF-02.json"),
        "--approval",
        &path("RF-01.json"),
        "--out",
        &path("plan.json"),
    ]))
    .unwrap();
    assert_eq!(
        summary,
        json!({"plan": path("plan.json"), "rule_ids": ["RF-02", "RF-01"],
            "ignored_template_rules": ["TPL-01"]})
    );
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(path(name)).unwrap()).unwrap()
    };
    expected["rules"] = json!([read("RF-02.json")["rule"], read("RF-01.json")["rule"]]);
    assert_eq!(read("plan.json"), expected);
    assert_eq!(
        rulemut::validate(std::path::Path::new(&path("plan.json"))).unwrap()["rule_count"],
        2
    );
    let before = std::fs::read(path("plan.json")).unwrap();
    assert!(agent::execute(&args(&[
        "assemble",
        &path("proposals.json"),
        "--approval",
        &path("RF-01.json"),
        "--out",
        &path("plan.json"),
    ]))
    .is_err());
    assert_eq!(std::fs::read(path("plan.json")).unwrap(), before);
    let (code, _) = agent::test(&args(&[
        &path("proposals.json"),
        "--approval",
        &path("RF-01.json"),
        "--plan",
        &path("plan.json"),
        "--out",
        &path("report"),
    ]))
    .unwrap_err();
    assert_eq!(code, 2);
}

#[test]
fn assemble_rejects_records_that_do_not_match() {
    let d = tempfile::tempdir().unwrap();
    let path = |s: &str| d.path().join(s).to_str().unwrap().to_owned();
    approved_project(d.path());
    let record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path("RF-01.json")).unwrap()).unwrap();
    let assemble = |records: &[&str]| {
        let mut command = vec!["assemble".to_string(), path("proposals.json")];
        for name in records {
            command.extend(["--approval".into(), path(name)]);
        }
        command.extend(["--out".into(), path("plan.json")]);
        agent::execute(&command)
    };
    let edit = |name: &str, change: &dyn Fn(&mut serde_json::Value)| {
        let mut edited = record.clone();
        change(&mut edited);
        std::fs::write(path(name), edited.to_string()).unwrap();
    };
    edit("edited-rule.json", &|r| r["rule"]["expected"] = json!(5));
    edit("unapproved.json", &|r| r["rule"]["approved"] = json!(false));
    edit("foreign-request.json", &|r| {
        r["request_digest"] = json!(sha256("other"))
    });
    edit("foreign-candidate.json", &|r| {
        r["candidate_digest"] = json!(sha256("other"))
    });
    for records in [
        vec![],
        vec!["RF-01.json", "RF-01.json"],
        vec!["edited-rule.json"],
        vec!["unapproved.json"],
        vec!["foreign-request.json"],
        vec!["foreign-candidate.json"],
        vec!["RF-02.json", "edited-rule.json"],
    ] {
        assert!(assemble(&records).is_err(), "accepted {records:?}");
        assert!(!d.path().join("plan.json").exists(), "{records:?}");
    }
    let source = path("src/refund.ts");
    let original = std::fs::read_to_string(&source).unwrap();
    std::fs::write(&source, format!("{original}// changed\n")).unwrap();
    assert!(assemble(&["RF-01.json"]).is_err());
    assert!(!d.path().join("plan.json").exists());
    std::fs::write(&source, original).unwrap();
    assemble(&["RF-01.json"]).expect("the unchanged case must pass");
}
