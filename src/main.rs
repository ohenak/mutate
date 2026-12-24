mod agent;
use std::path::Path;
fn execute(a: &[String]) -> Result<serde_json::Value, (i32, String)> {
    if a.is_empty() {
        return Err((
            2,
            "expected validate, run, improve, agent, or compare".into(),
        ));
    }
    if a[0] == "agent" {
        if a.get(1).is_some_and(|command| command == "test") {
            return agent::test(&a[2..]);
        }
        return agent::execute(&a[1..]).map_err(|e| (2, e));
    }
    if a[0] == "compare" {
        return agent::compare(&a[1..]).map_err(|e| (2, e));
    }
    let p = a.get(1).ok_or((2, "missing plan".into()))?;
    let result = match a[0].as_str() {
        "validate" if a.len() == 2 => rulemut::validate(Path::new(p)),
        "run" | "improve" if a.len() == 4 && a[2] == "--out" => {
            if a[0] == "run" {
                rulemut::run(Path::new(p), Path::new(&a[3]))
            } else {
                rulemut::improve(Path::new(p), Path::new(&a[3]))
            }
        }
        _ => return Err((2, "invalid arguments".into())),
    };
    result.map_err(|e| (e.exit_code, format!("{}: {}", e.code, e.message)))
}
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    match execute(&a) {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            std::process::exit(v["exit_code"].as_i64().unwrap_or(0) as i32)
        }
        Err((code, e)) => {
            eprintln!("{e}");
            std::process::exit(code)
        }
    }
}
