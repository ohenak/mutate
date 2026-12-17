use crate::{
    plan::{Plan, Rule},
    workspace::{execute, ProcessResult},
    EngineError,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Suite {
    pub tests: BTreeMap<String, String>,
    pub reasons: BTreeMap<String, String>,
    pub complete: bool,
}
fn error(e: impl std::fmt::Display) -> EngineError {
    EngineError::new("ADAPTER_ERROR", e.to_string(), 3)
}
pub fn check(root: &Path, p: &Plan) -> Result<ProcessResult, EngineError> {
    if p.language == "java" {
        execute(
            root,
            "mvn",
            &["-q", "-DskipTests", "test-compile"],
            p.timeout_seconds,
        )
    } else {
        execute(
            root,
            "node",
            &["node_modules/typescript/bin/tsc", "--noEmit"],
            p.timeout_seconds,
        )
    }
}
pub fn suite(root: &Path, p: &Plan) -> Result<(Suite, ProcessResult), EngineError> {
    let execution = crate::workspace::isolated_execution(root)?;
    let root = execution.path();
    let mut tests = BTreeMap::new();
    let mut reasons = BTreeMap::new();
    let mut complete = true;
    let result = if p.language == "java" {
        let reports = root.join("target/surefire-reports");
        if reports.exists() {
            fs::remove_dir_all(&reports).map_err(error)?;
        }
        let result = execute(
            root,
            "mvn",
            &[
                "-q",
                "-DtrimStackTrace=false",
                "-Dsurefire.rerunFailingTestsCount=0",
                "-Djunit.platform.stacktrace.pruning.enabled=false",
                "test",
            ],
            p.timeout_seconds,
        )?;
        if reports.exists() {
            for file in fs::read_dir(reports).map_err(error)? {
                let path = file.map_err(error)?.path();
                if path.extension().is_some_and(|x| x == "xml") {
                    let xml = fs::read_to_string(path).map_err(error)?;
                    let mut reader = quick_xml::Reader::from_str(&xml);
                    let mut current = None;
                    let mut failure_body = false;
                    loop {
                        use quick_xml::events::Event;
                        match reader.read_event() {
                            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                                let name = e.name();
                                if matches!(
                                    name.as_ref(),
                                    b"flakyFailure"
                                        | b"flakyError"
                                        | b"rerunFailure"
                                        | b"rerunError"
                                ) {
                                    complete = false;
                                }
                                if name.as_ref() == b"testcase" {
                                    let mut id = String::new();
                                    for a in e.attributes() {
                                        let a = a.map_err(error)?;
                                        if a.key.as_ref() == b"classname"
                                            || a.key.as_ref() == b"name"
                                        {
                                            id.push_str(&String::from_utf8_lossy(&a.value));
                                            id.push(':')
                                        }
                                    }
                                    if tests.insert(id.clone(), "PASS".into()).is_some() {
                                        complete = false
                                    }
                                    current = Some(id);
                                } else if matches!(
                                    name.as_ref(),
                                    b"failure" | b"error" | b"skipped"
                                ) {
                                    failure_body = true;
                                    if let Some(id) = &current {
                                        let mut reason = String::new();
                                        for a in e.attributes() {
                                            let a = a.map_err(error)?;
                                            if matches!(a.key.as_ref(), b"type" | b"message") {
                                                reason.push_str(&String::from_utf8_lossy(&a.value));
                                                reason.push(':');
                                            }
                                        }
                                        reasons.insert(id.clone(), reason);
                                        tests.insert(
                                            id.clone(),
                                            if name.as_ref() == b"failure"
                                                || name.as_ref() == b"error"
                                            {
                                                "FAIL"
                                            } else {
                                                "ERROR"
                                            }
                                            .into(),
                                        );
                                    } else {
                                        complete = false
                                    }
                                }
                            }
                            Ok(Event::Text(text)) if failure_body => {
                                let body = String::from_utf8_lossy(text.as_ref());
                                if [
                                    "invokeBeforeEach",
                                    "invokeBeforeAll",
                                    "invokeAfterEach",
                                    "invokeAfterAll",
                                    "executeBeforeEach",
                                    "executeAfterEach",
                                ]
                                .iter()
                                .any(|marker| body.contains(marker))
                                {
                                    complete = false;
                                }
                                if let Some(id) = &current {
                                    reasons.entry(id.clone()).or_default().push_str(&body);
                                }
                            }
                            Ok(Event::CData(text)) if failure_body => {
                                let body = String::from_utf8_lossy(text.as_ref());
                                if [
                                    "invokeBeforeEach",
                                    "invokeBeforeAll",
                                    "invokeAfterEach",
                                    "invokeAfterAll",
                                    "executeBeforeEach",
                                    "executeAfterEach",
                                ]
                                .iter()
                                .any(|marker| body.contains(marker))
                                {
                                    complete = false;
                                }
                                if let Some(id) = &current {
                                    reasons.entry(id.clone()).or_default().push_str(&body);
                                }
                            }
                            Ok(Event::End(e))
                                if matches!(e.name().as_ref(), b"failure" | b"error") =>
                            {
                                if let Some(id) = &current {
                                    let body = reasons.get(id).map(String::as_str).unwrap_or("");
                                    if !body.contains("invokeTestMethod") {
                                        complete = false;
                                    }
                                }
                                failure_body = false;
                            }
                            Ok(Event::Eof) => break,
                            Err(_) => {
                                complete = false;
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
        } else {
            complete = false
        }
        result
    } else {
        let report = root.join(".rulemut-suite.json");
        if report.exists() {
            fs::remove_file(&report).map_err(error)?;
        }
        let result = execute(
            root,
            "node",
            &[
                "node_modules/vitest/vitest.mjs",
                "run",
                "--reporter=json",
                "--retry=0",
                "--no-cache",
                "--outputFile=.rulemut-suite.json",
            ],
            p.timeout_seconds,
        )?;
        match fs::read(&report)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        {
            Some(v) => {
                if v["numRuntimeErrorTestSuites"].as_u64().unwrap_or(0) > 0 {
                    complete = false
                }
                if let Some(suites) = v["testResults"].as_array() {
                    for suite in suites {
                        if let Some(assertions) = suite["assertionResults"].as_array() {
                            if assertions.is_empty() {
                                complete = false
                            }
                            for test in assertions {
                                let file = suite["name"].as_str().unwrap_or("");
                                let canonical_root = root.canonicalize().map_err(error)?;
                                let relative = Path::new(file)
                                    .strip_prefix(&canonical_root)
                                    .or_else(|_| Path::new(file).strip_prefix(root))
                                    .unwrap_or(Path::new(file));
                                let id = format!(
                                    "{}::{}",
                                    relative.display(),
                                    test["fullName"].as_str().unwrap_or("")
                                );
                                if test["status"] == "failed" {
                                    let messages = test["failureMessages"]
                                        .as_array()
                                        .map(|a| {
                                            a.iter()
                                                .filter_map(|v| v.as_str())
                                                .collect::<Vec<_>>()
                                                .join("\n")
                                        })
                                        .unwrap_or_default();
                                    if [
                                        "runSuiteHook",
                                        "callSuiteHook",
                                        "beforeEach",
                                        "beforeAll",
                                        "afterEach",
                                        "afterAll",
                                    ]
                                    .iter()
                                    .any(|marker| messages.contains(marker))
                                    {
                                        complete = false;
                                    }
                                    if !messages.contains("AssertionError")
                                        && !messages.contains("expected")
                                        && !messages.starts_with("RangeError: limit")
                                    {
                                        complete = false;
                                    }
                                    reasons.insert(id.clone(), messages);
                                }
                                let outcome = match test["status"].as_str() {
                                    Some("passed") => "PASS",
                                    Some("failed") => "FAIL",
                                    _ => "ERROR",
                                };
                                if tests.insert(id, outcome.into()).is_some() {
                                    complete = false
                                }
                            }
                        } else {
                            complete = false
                        }
                    }
                } else {
                    complete = false
                }
            }
            None => complete = false,
        }
        result
    };
    if tests.is_empty()
        || tests.values().any(|x| x == "ERROR")
        || result.timed_out
        || result.status.is_none()
    {
        complete = false
    }
    let failures = tests.values().any(|x| x == "FAIL");
    if (result.status == Some(0)) == failures {
        complete = false
    }
    for reason in reasons.values_mut() {
        *reason = reason.replace(&root.display().to_string(), "<execution>");
        if let Ok(canonical) = root.canonicalize() {
            *reason = reason.replace(&canonical.display().to_string(), "<execution>");
        }
    }
    Ok((
        Suite {
            tests,
            reasons,
            complete,
        },
        result,
    ))
}
pub fn witness(
    root: &Path,
    p: &Plan,
    r: &Rule,
) -> Result<(Value, Vec<ProcessResult>), EngineError> {
    let execution = crate::workspace::isolated_execution(root)?;
    let root = execution.path();
    let args = r
        .args
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let mut runs = vec![];
    let result = if p.language == "java" {
        let code=format!("public class RulemutWitness {{ public static void main(String[] a) {{try {{ System.out.print(\"VALUE:\"+{}.{}({})); }} catch (IllegalArgumentException e) {{System.out.print(\"LIMIT:\"+e.getMessage());}} }} }}",p.function.rsplit_once('.').unwrap().0,p.function.rsplit_once('.').unwrap().1,args);
        fs::write(root.join("RulemutWitness.java"), code).map_err(error)?;
        let build = execute(
            root,
            "javac",
            &["-cp", "target/classes", "RulemutWitness.java"],
            p.timeout_seconds,
        )?;
        let good = build.status == Some(0) && !build.timed_out;
        runs.push(build);
        if !good {
            return Ok((Value::Null, runs));
        }
        execute(
            root,
            "java",
            &["-cp", ".:target/classes", "RulemutWitness"],
            p.timeout_seconds,
        )?
    } else {
        let code=format!("import {{ {} as target }} from './{}'; try {{let v=target({}); console.log('VALUE:'+v)}} catch(e) {{if(e instanceof RangeError) console.log('LIMIT:'+e.message); else throw e;}}",p.function,p.module,args);
        fs::write(root.join(".rulemut-witness.mjs"), code).map_err(error)?;
        execute(
            root,
            "node",
            &["--experimental-strip-types", ".rulemut-witness.mjs"],
            p.timeout_seconds,
        )?
    };
    let value = if result.status == Some(0) && !result.timed_out {
        let s = result.stdout.trim();
        if s == "LIMIT:limit" {
            json!("limit")
        } else if let Some(v) = s.strip_prefix("VALUE:").and_then(|v| v.parse::<i32>().ok()) {
            json!(v)
        } else {
            Value::Null
        }
    } else {
        Value::Null
    };
    runs.push(result);
    Ok((value, runs))
}
pub fn junit_versions(root: &Path) -> Value {
    let mut jars = std::collections::BTreeSet::new();
    if let Ok(entries) = fs::read_dir(root.join("target/surefire-reports")) {
        for entry in entries.flatten() {
            if entry.path().extension().is_some_and(|x| x == "xml") {
                if let Ok(xml) = fs::read_to_string(entry.path()) {
                    let mut reader = quick_xml::Reader::from_str(&xml);
                    loop {
                        match reader.read_event() {
                            Ok(quick_xml::events::Event::Empty(e))
                                if e.name().as_ref() == b"property" =>
                            {
                                let attrs: Vec<_> = e.attributes().flatten().collect();
                                let classpath = attrs.iter().any(|a| {
                                    a.key.as_ref() == b"name"
                                        && a.value.as_ref() == b"java.class.path"
                                });
                                if classpath {
                                    if let Some(value) =
                                        attrs.iter().find(|a| a.key.as_ref() == b"value")
                                    {
                                        for path in String::from_utf8_lossy(&value.value).split(':')
                                        {
                                            if let Some(name) =
                                                Path::new(path).file_name().and_then(|n| n.to_str())
                                            {
                                                if name.starts_with("junit-")
                                                    && name.ends_with(".jar")
                                                {
                                                    jars.insert(name.to_string());
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Ok(quick_xml::events::Event::Eof) | Err(_) => break,
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    let pom = fs::read_to_string(root.join("pom.xml")).unwrap_or_default();
    let mut declared = serde_json::Map::new();
    for artifact in ["junit-jupiter", "maven-surefire-plugin"] {
        let marker = format!("<artifactId>{}</artifactId>", artifact);
        let version = pom
            .split_once(&marker)
            .and_then(|(_, tail)| tail.split_once("<version>"))
            .and_then(|(_, tail)| tail.split_once("</version>"))
            .map(|(v, _)| v.to_string());
        declared.insert(artifact.into(), json!(version));
    }
    json!({"declared":declared,"observed_junit_jars":jars,"runtime_version_known":!jars.is_empty()})
}
