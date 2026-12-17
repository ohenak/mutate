use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    env, fs, io,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    language: String,
    rules: Vec<Rule>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    id: String,
    severity: String,
    before: String,
    after: String,
    args: [i32; 3],
    expected: Value,
}
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn child(dir: &Path, exe: &str, args: &[&str]) -> Result<i32> {
    let log = dir.join("stderr.log");
    let mut proc = Command::new(exe)
        .args(args)
        .current_dir(dir)
        .env_remove("NODE_OPTIONS")
        .env_remove("CLASSPATH")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(fs::File::create(&log)?)
        .spawn()
        .map_err(|e| io::Error::other(format!("{exe}: {e}")))?;
    match proc.wait_timeout(Duration::from_secs(30))? {
        Some(s) if s.success() => Ok(0),
        Some(s) => {
            let message = fs::read_to_string(log)?;
            let assertion = if exe == "java" {
                message.contains("java.lang.AssertionError")
                    || (args.last() == Some(&"Tests")
                        && message.contains("java.lang.IllegalArgumentException: limit"))
            } else {
                exe == "node"
                    && (message.contains("ERR_ASSERTION")
                        || (args.last() == Some(&"tests.mts")
                            && message.contains("RangeError: limit")))
            };
            if s.code() == Some(1) && assertion {
                Ok(1)
            } else {
                Err(format!(
                    "{exe} failed: {}",
                    message.chars().take(500).collect::<String>()
                )
                .into())
            }
        }
        None => {
            let _ = proc.kill();
            proc.wait()?;
            Err("timeout".into())
        }
    }
}
fn check(java: bool, r: &Rule) -> String {
    let [a, b, c] = r.args;
    let want = r.expected.to_string();
    if java {
        format!(
            r#"    {{
        String actual;
        try {{ actual = Integer.toString(Refund.refund({a},{b},{c})); }}
        catch (IllegalArgumentException ex) {{
            if (!"limit".equals(ex.getMessage())) throw ex;
            actual = "limit";
        }}
        if (!actual.equals("{}")) throw new AssertionError("{}");
    }}
"#,
            want.trim_matches('"'),
            r.id
        )
    } else {
        format!(
            r#"{{
    let actual: number | string;
    try {{ actual = refund({a},{b},{c}); }}
    catch (ex) {{
        if (!(ex instanceof RangeError && ex.message === "limit")) throw ex;
        actual = "limit";
    }}
    assert.equal(actual, {want}, "{}");
}}
"#,
            r.id
        )
    }
}
fn suite(java: bool, body: &str) -> String {
    if java {
        format!("public class RuleTests {{\n  public static void main(String[] args) {{\n{body}  }}\n}}\n")
    } else {
        format!("import assert from \"node:assert/strict\";\nimport {{refund}} from \"./refund.mts\";\n{body}")
    }
}
struct Project {
    java: bool,
    src: String,
    tests: String,
}
impl Project {
    fn evaluate(&self, source: &str, body: &str, original: bool) -> Result<bool> {
        let tmp = tempfile::tempdir()?;
        let d = tmp.path();
        let java = self.java;
        let (src, tests, added) = names(java);
        fs::write(d.join(src), source)?;
        fs::write(d.join(tests), &self.tests)?;
        fs::write(d.join(added), suite(java, body))?;
        if java && child(d, "javac", &["-proc:none", src, tests, added])? != 0 {
            return Err("javac failed".into());
        }
        let mut result = true;
        for (enabled, name) in [(original, tests), (!body.is_empty(), added)] {
            if !enabled {
                continue;
            }
            let mut last = None;
            for _ in 0..2 {
                let status = if java {
                    child(
                        d,
                        "java",
                        &["-ea", "-cp", ".", name.trim_end_matches(".java")],
                    )?
                } else {
                    child(d, "node", &[name])?
                };
                if status > 1 {
                    return Err("runner failed".into());
                }
                if last.is_some_and(|n| n != status) {
                    return Err("unstable result".into());
                }
                last = Some(status);
                result &= status == 0;
            }
        }
        Ok(result)
    }
}
fn names(java: bool) -> (&'static str, &'static str, &'static str) {
    if java {
        ("Refund.java", "Tests.java", "RuleTests.java")
    } else {
        ("refund.mts", "tests.mts", "rules.test.mts")
    }
}
fn execute() -> Result<i32> {
    let args: Vec<_> = env::args().collect();
    if args.len() < 3
        || !matches!(args[1].as_str(), "validate" | "run" | "improve")
        || args.len() != if args[1] == "improve" { 4 } else { 3 }
    {
        return Ok(2);
    }
    let path = Path::new(&args[2]);
    let plan: Plan = match serde_json::from_str(&fs::read_to_string(path)?) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return Ok(2);
        }
    };
    let java = match plan.language.as_str() {
        "java" => true,
        "typescript" => false,
        _ => return Ok(2),
    };
    let (src, tests, added) = names(java);
    let root = path.parent().unwrap();
    let project = Project {
        java,
        src: fs::read_to_string(root.join(src))?,
        tests: fs::read_to_string(root.join(tests))?,
    };
    let mut ids = BTreeSet::new();
    let mut variants = BTreeSet::new();
    if plan.rules.is_empty() {
        return Ok(2);
    }
    for r in &plan.rules {
        if r.id.is_empty()
            || !r.id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            || !ids.insert(&r.id)
            || !matches!(r.severity.as_str(), "critical" | "high" | "normal")
            || r.before.is_empty()
            || r.before == r.after
            || project.src.matches(&r.before).count() != 1
            || !variants.insert(project.src.replace(&r.before, &r.after))
            || !(r.expected == "limit"
                || r.expected
                    .as_i64()
                    .is_some_and(|n| i32::try_from(n).is_ok()))
        {
            eprintln!("invalid or duplicate rule: {}", r.id);
            return Ok(2);
        }
    }
    if args[1] == "validate" {
        println!(
            "{}",
            json!({"validated":ids.len(),"language":plan.language})
        );
        return Ok(0);
    }
    if !project.evaluate(&project.src, "", true)? {
        return Err("original tests failed".into());
    }
    let mut rows = vec![];
    let mut patch = String::new();
    for r in &plan.rules {
        let witness = check(java, r);
        if !project.evaluate(&project.src, &witness, false)? {
            println!("{}", json!({"error":"BASE_RULE_FAILURE","rule":r.id}));
            return Ok(4);
        }
        let modified = project.src.replace(&r.before, &r.after);
        if project.evaluate(&modified, &witness, false)? {
            return Err(format!("unconfirmed: {}", r.id).into());
        }
        let survived = project.evaluate(&modified, "", true)?;
        if survived {
            patch.push_str(&witness)
        }
        rows.push(json!({"rule":r.id,"severity":r.severity,"before":if survived{"SURVIVED"}else{"KILLED"}}));
    }
    let mut exit = if patch.is_empty() { 0 } else { 1 };
    if args[1] == "improve" && !patch.is_empty() {
        if !project.evaluate(&project.src, &patch, true)? {
            return Err("candidate failed".into());
        }
        for (r, row) in plan.rules.iter().zip(&mut rows) {
            if project.evaluate(&project.src.replace(&r.before, &r.after), &patch, true)? {
                return Err("candidate missed a fault".into());
            }
            row["after"] = json!("KILLED");
        }
        let dest = Path::new(&args[3]);
        fs::create_dir(dest)?;
        fs::write(dest.join(added), suite(java, &patch))?;
        exit = 0;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"language":plan.language,"mode":args[1],"results":rows,"exit_code":exit})
        )?
    );
    Ok(exit)
}
fn main() {
    let code = execute().unwrap_or_else(|err| {
        eprintln!("inconclusive: {err}");
        3
    });
    if code == 2 {
        eprintln!("Usage: rulemut validate PLAN | run PLAN | improve PLAN NEW_DIRECTORY")
    }
    std::process::exit(code)
}
