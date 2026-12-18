use crate::{
    plan::{parse_exception_expected, value_matches_type, Plan, Rule, ValueType},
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

pub(crate) fn escape_string_literal(s: &str, java: bool) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            c if c.is_control() => {
                let code = c as u32;
                if java && code <= 0xff {
                    out.push_str(&format!("\\{:03o}", code));
                } else if code <= 0xffff {
                    out.push_str(&format!("\\u{:04x}", code));
                } else {
                    out.push_str(&format!("\\u{{{:x}}}", code));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn render_typed_literal(v: &Value, ty: ValueType, java: bool) -> Option<String> {
    match ty {
        ValueType::Int => v
            .as_i64()
            .filter(|x| i32::try_from(*x).is_ok())
            .map(|x| x.to_string()),
        ValueType::Long => v.as_i64().map(|x| format!("{x}L")),
        ValueType::Double => v
            .as_f64()
            .filter(|x| x.is_finite())
            .map(|x| format!("{x:?}")),
        ValueType::Number => {
            if let Some(i) = v.as_i64() {
                Some(i.to_string())
            } else {
                v.as_f64()
                    .filter(|x| x.is_finite())
                    .map(|x| format!("{x:?}"))
            }
        }
        ValueType::Boolean => v.as_bool().map(|b| b.to_string()),
        ValueType::String => v.as_str().map(|s| escape_string_literal(s, java)),
    }
}

pub(crate) fn render_typed_args(
    args: &[Value],
    param_types: &[ValueType],
    java: bool,
) -> Option<String> {
    if args.len() != param_types.len() {
        return None;
    }
    let mut rendered = Vec::with_capacity(args.len());
    for (arg, ty) in args.iter().zip(param_types) {
        rendered.push(render_typed_literal(arg, *ty, java)?);
    }
    Some(rendered.join(","))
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

fn build_witness_source(
    p: &Plan,
    r: &Rule,
    args_src: &str,
    java: bool,
) -> Result<String, EngineError> {
    let exc_expected = parse_exception_expected(&r.expected, java).is_some();
    if java {
        let (cls, method) = p
            .function
            .rsplit_once('.')
            .ok_or_else(|| error("Invalid Java target function"))?;
        let catch_block = if exc_expected {
            r#"System.out.println("RULEMUT_RESULT:{\"kind\":\"exception\",\"name\":" + esc(e.getClass().getName()) + ",\"simple\":" + esc(e.getClass().getSimpleName()) + ",\"message\":" + esc(e.getMessage()) + "}");"#
        } else {
            r#"if (e instanceof IllegalArgumentException) { System.out.println("RULEMUT_RESULT:{\"kind\":\"limit\",\"message\":" + esc(e.getMessage()) + "}"); } else { throw (e instanceof RuntimeException) ? (RuntimeException) e : new RuntimeException(e); }"#
        };
        Ok(format!(
            r#"public class RulemutWitness {{
    private static String esc(String s) {{
        if (s == null) return "null";
        StringBuilder b = new StringBuilder("\"");
        for (int i = 0; i < s.length(); i++) {{
            char c = s.charAt(i);
            if (c == '\\') b.append("\\\\");
            else if (c == '"') b.append("\\\"");
            else if (c == '\n') b.append("\\n");
            else if (c == '\r') b.append("\\r");
            else if (c == '\t') b.append("\\t");
            else if (c == '\b') b.append("\\b");
            else if (c == '\f') b.append("\\f");
            else if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
            else b.append(c);
        }}
        return b.append('"').toString();
    }}
    private static String fmt(int v) {{ return Integer.toString(v); }}
    private static String fmt(long v) {{ return Long.toString(v); }}
    private static String fmt(double v) {{ return (Double.isNaN(v) || Double.isInfinite(v)) ? "null" : Double.toString(v); }}
    private static String fmt(boolean v) {{ return Boolean.toString(v); }}
    private static String fmt(String v) {{ return v == null ? "null" : esc(v); }}
    public static void main(String[] a) {{
        try {{
            var v = {cls}.{method}({args_src});
            System.out.println("RULEMUT_RESULT:{{\"kind\":\"value\",\"value\":" + fmt(v) + "}}");
        }} catch (Throwable e) {{
            {catch_block}
        }}
    }}
}}"#
        ))
    } else {
        let catch_block = if exc_expected {
            "const name = (e && typeof e === 'object' && e.constructor && typeof e.constructor.name === 'string') ? e.constructor.name : (e instanceof Error ? e.name : typeof e); const message = (e && typeof e === 'object' && typeof e.message === 'string') ? e.message : String(e); console.log('RULEMUT_RESULT:' + JSON.stringify({ kind: 'exception', name, message }));"
        } else {
            "if (e instanceof RangeError) console.log('RULEMUT_RESULT:' + JSON.stringify({ kind: 'limit', message: e.message })); else throw e;"
        };
        Ok(format!(
            "import {{ {} as target }} from './{}';\ntry {{\n  const v = target({});\n  if (typeof v === 'number' && !Number.isFinite(v)) {{\n    console.log('RULEMUT_RESULT:' + JSON.stringify({{ kind: 'invalid' }}));\n  }} else {{\n    console.log('RULEMUT_RESULT:' + JSON.stringify({{ kind: 'value', value: v ?? null }}));\n  }}\n}} catch (e) {{\n  {}\n}}\n",
            p.function, p.module, args_src, catch_block
        ))
    }
}

pub(crate) fn parse_witness_stdout(
    stdout: &str,
    expected: &Value,
    return_type: ValueType,
    java: bool,
) -> Value {
    let Some(line) = stdout
        .lines()
        .rev()
        .map(|l| l.trim_end_matches('\r'))
        .find_map(|l| l.strip_prefix("RULEMUT_RESULT:"))
    else {
        return Value::Null;
    };
    let Ok(payload) = serde_json::from_str::<Value>(line) else {
        return Value::Null;
    };
    match payload["kind"].as_str() {
        Some("limit") => {
            if payload["message"] == "limit" {
                json!("limit")
            } else {
                Value::Null
            }
        }
        Some("value") => {
            let val = &payload["value"];
            if value_matches_type(val, return_type) {
                val.clone()
            } else {
                Value::Null
            }
        }
        Some("exception") => {
            let Some((exp_type, _)) = parse_exception_expected(expected, java) else {
                return Value::Null;
            };
            let name = if java && !exp_type.contains('.') {
                payload["simple"].as_str()
            } else {
                payload["name"].as_str()
            };
            match name {
                Some(n) => json!({"exception": n, "message": payload["message"]}),
                None => Value::Null,
            }
        }
        _ => Value::Null,
    }
}

fn infer_type(v: &Value, java: bool) -> ValueType {
    if v.is_boolean() {
        ValueType::Boolean
    } else if v.is_string() {
        ValueType::String
    } else if v.as_i64().is_some() {
        if java {
            if v.as_i64().is_some_and(|x| i32::try_from(x).is_ok()) {
                ValueType::Int
            } else {
                ValueType::Long
            }
        } else {
            ValueType::Number
        }
    } else if java {
        ValueType::Double
    } else {
        ValueType::Number
    }
}

pub fn witness_typed(
    root: &Path,
    p: &Plan,
    r: &Rule,
    param_types: &[ValueType],
    return_type: ValueType,
) -> Result<(Value, Vec<ProcessResult>), EngineError> {
    let execution = crate::workspace::isolated_execution(root)?;
    let root = execution.path();
    let java = p.language == "java";
    let args_src = render_typed_args(&r.args, param_types, java)
        .ok_or_else(|| error("Cannot render rule arguments"))?;
    let code = build_witness_source(p, r, &args_src, java)?;
    let mut runs = vec![];
    let result = if java {
        fs::write(root.join("RulemutWitness.java"), code).map_err(error)?;
        let build = execute(
            root,
            "javac",
            &[
                "-encoding",
                "UTF-8",
                "-cp",
                "target/classes",
                "RulemutWitness.java",
            ],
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
        fs::write(root.join(".rulemut-witness.mjs"), code).map_err(error)?;
        execute(
            root,
            "node",
            &["--experimental-strip-types", ".rulemut-witness.mjs"],
            p.timeout_seconds,
        )?
    };
    let value = if result.status == Some(0) && !result.timed_out {
        parse_witness_stdout(&result.stdout, &r.expected, return_type, java)
    } else {
        Value::Null
    };
    runs.push(result);
    Ok((value, runs))
}

pub fn witness(
    root: &Path,
    p: &Plan,
    r: &Rule,
) -> Result<(Value, Vec<ProcessResult>), EngineError> {
    let java = p.language == "java";
    let param_types: Vec<_> = r.args.iter().map(|a| infer_type(a, java)).collect();
    let return_type =
        if r.expected == "limit" || parse_exception_expected(&r.expected, java).is_some() {
            if java {
                ValueType::Int
            } else {
                ValueType::Number
            }
        } else {
            infer_type(&r.expected, java)
        };
    witness_typed(root, p, r, &param_types, return_type)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Policy;

    fn sample_plan(language: &str) -> Plan {
        Plan {
            version: 1,
            language: language.into(),
            module: if language == "java" {
                "src/main/java/shop/App.java".into()
            } else {
                "src/app.ts".into()
            },
            function: if language == "java" {
                "shop.App.eval".into()
            } else {
                "eval".into()
            },
            runner: if language == "java" {
                "maven-junit".into()
            } else {
                "vitest".into()
            },
            timeout_seconds: 30,
            policy: Policy {
                critical: 100,
                high: 100,
                normal: 80,
            },
            rules: vec![],
        }
    }

    #[test]
    fn renders_typed_arguments_for_java_and_typescript() {
        let args = vec![
            json!(42),
            json!(5000000000i64),
            json!(10),
            json!(true),
            json!(" a\n\"b\" "),
        ];
        let java_types = vec![
            ValueType::Int,
            ValueType::Long,
            ValueType::Double,
            ValueType::Boolean,
            ValueType::String,
        ];
        assert_eq!(
            render_typed_args(&args, &java_types, true).unwrap(),
            "42,5000000000L,10.0,true,\" a\\n\\\"b\\\" \""
        );
        let ts_args = vec![json!(10.5), json!(false), json!(" hi ")];
        let ts_types = vec![ValueType::Number, ValueType::Boolean, ValueType::String];
        assert_eq!(
            render_typed_args(&ts_args, &ts_types, false).unwrap(),
            "10.5,false,\" hi \""
        );
    }

    #[test]
    fn parses_witness_output_without_trimming_string_spaces() {
        let exact_str = parse_witness_stdout(
            "noise\nRULEMUT_RESULT:{\"kind\":\"value\",\"value\":\"  spaced  \"}\n",
            &json!("  spaced  "),
            ValueType::String,
            true,
        );
        assert_eq!(exact_str, json!("  spaced  "));

        let simple_exc = parse_witness_stdout(
            "RULEMUT_RESULT:{\"kind\":\"exception\",\"name\":\"java.lang.IllegalStateException\",\"simple\":\"IllegalStateException\",\"message\":\" bad \"}\n",
            &json!({"exception": "IllegalStateException", "message": " bad "}),
            ValueType::Int,
            true,
        );
        assert_eq!(
            simple_exc,
            json!({"exception": "IllegalStateException", "message": " bad "})
        );

        let qual_exc = parse_witness_stdout(
            "RULEMUT_RESULT:{\"kind\":\"exception\",\"name\":\"java.lang.IllegalStateException\",\"simple\":\"IllegalStateException\",\"message\":\"bad\"}\n",
            &json!({"exception": "java.lang.IllegalStateException", "message": "bad"}),
            ValueType::Int,
            true,
        );
        assert_eq!(
            qual_exc,
            json!({"exception": "java.lang.IllegalStateException", "message": "bad"})
        );
    }

    #[test]
    fn builds_exception_and_value_witness_sources() {
        let ts_plan = sample_plan("typescript");
        let ts_rule = Rule {
            id: "T-01".into(),
            severity: "critical".into(),
            before: "a < b".into(),
            after: "a <= b".into(),
            args: vec![json!(1), json!("x")],
            expected: json!({"exception": "TypeError", "message": "bad"}),
            approved: true,
            operator: "boundary".into(),
        };
        let ts_src = build_witness_source(&ts_plan, &ts_rule, "1,\"x\"", false).unwrap();
        assert!(ts_src.contains("e.constructor.name"));
        assert!(ts_src.contains("kind: 'exception'"));

        let v1_rule = Rule {
            expected: json!("limit"),
            ..ts_rule
        };
        let v1_src = build_witness_source(&ts_plan, &v1_rule, "1,\"x\"", false).unwrap();
        assert!(v1_src.contains("if (e instanceof RangeError)"));
        assert!(v1_src.contains("else throw e;"));
    }
}
