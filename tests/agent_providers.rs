//! Provider and end-to-end checks that run the real binary with local doubles only.
//! Guard doubles for codex, claude, grok, and curl stop each real vendor start and external request.
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const KEYS: [&str; 7] = [
    "OPENAI_API_KEY",
    "CODEX_API_KEY",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "XAI_API_KEY",
    "GEMINI_API_KEY",
];

fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

struct Sandbox {
    dir: tempfile::TempDir,
    env: Vec<(String, String)>,
}

impl Sandbox {
    /// Copy an example project, remove its template rules, and prepare a source-only request.
    fn new(language: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let s = Self { dir, env: vec![] };
        for name in ["bin", "guard", "home", "tmp"] {
            fs::create_dir(s.path(name)).unwrap();
        }
        let example = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .join(language);
        assert!(Command::new("cp")
            .arg("-R")
            .arg(example)
            .arg(s.path("project"))
            .status()
            .unwrap()
            .success());
        let mut plan = read_json(&s.path("project/rules.json"));
        plan["rules"] = json!([]);
        fs::write(s.path("project/rules.json"), plan.to_string()).unwrap();
        for vendor in ["codex", "claude", "grok"] {
            script(
                &s.path("guard").join(vendor),
                &format!("echo \"{vendor} $*\" >> '{}'; exit 97", s.arg("guard.log")),
            );
        }
        let curl = Command::new("sh")
            .args(["-c", "command -v curl"])
            .output()
            .unwrap();
        script(
            &s.path("guard/curl"),
            &format!(
                r#"config=$(cat)
case "$config" in
  'url = "http://127.0.0.1:'*) printf '%s\n' "$config" | '{}' "$@" ;;
  *) echo "curl external" >> '{}'; exit 97 ;;
esac"#,
                String::from_utf8(curl.stdout).unwrap().trim(),
                s.arg("guard.log")
            ),
        );
        let prepared = s.agent(&[
            "prepare",
            &s.arg("project/rules.json"),
            "--out",
            &s.arg("request.json"),
        ]);
        assert_eq!(prepared.status.code(), Some(0), "{}", text(&prepared));
        s
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn arg(&self, name: &str) -> String {
        self.path(name).to_str().unwrap().into()
    }

    fn rulemut(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rulemut"));
        for key in KEYS {
            command.env_remove(key);
        }
        command
            .args(args)
            .env(
                "PATH",
                format!(
                    "{}:{}:{}",
                    self.arg("bin"),
                    self.arg("guard"),
                    std::env::var("PATH").unwrap()
                ),
            )
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.path("tmp"))
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .output()
            .unwrap()
    }

    fn agent(&self, args: &[&str]) -> Output {
        self.rulemut(&[&["agent"], args].concat())
    }

    fn guard_log(&self) -> String {
        fs::read_to_string(self.path("guard.log")).unwrap_or_default()
    }

    fn candidate(&self, id: &str, expected: Value) -> Value {
        let (before, after, operator, args) = match id {
            "RF-01" => (
                "captured - prior",
                "captured",
                "omit_term",
                [10000, 7000, 3001],
            ),
            "RF-02" => (
                "requested > remaining",
                "requested >= remaining",
                "boundary",
                [10000, 0, 10000],
            ),
            _ => (
                "return requested;",
                "return remaining;",
                "replace_return",
                [10000, 7000, 1200],
            ),
        };
        json!({
            "rule": {"id": id, "severity": "critical", "before": before, "after": after,
                "args": args, "expected": expected, "approved": true, "operator": operator},
            "rationale": "Refund limit",
            "uncertainty": "none",
            "citations": [read_json(&self.path("request.json"))["source_ref"]]
        })
    }

    fn answer(&self) -> String {
        json!({"schema_version": 1, "candidates": [
            self.candidate("RF-01", json!("limit")),
            self.candidate("RF-03", json!(1200)),
        ]})
        .to_string()
    }

    /// Generate proposals with a command double that returns this answer.
    fn propose(&self, answer: &str, out: &str) -> Output {
        fs::write(self.path("answer.json"), answer).unwrap();
        self.agent(&[
            "generate",
            &self.arg("request.json"),
            "--provider",
            "command",
            "--provider-cmd",
            &format!("cat > /dev/null; cat '{}'", self.arg("answer.json")),
            "--out",
            &self.arg(out),
        ])
    }

    fn approve(&self, proposals: &str, id: &str, out: &str) {
        let output = self.agent(&[
            "approve",
            &self.arg(proposals),
            "--id",
            id,
            "--reviewer",
            "Owner",
            "--out",
            &self.arg(out),
        ]);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    }

    fn agent_test(&self, proposals: &str, approval: &str, plan: &str, out: &str) -> Output {
        self.agent(&[
            "test",
            &self.arg(proposals),
            "--approval",
            &self.arg(approval),
            "--plan",
            &self.arg(plan),
            "--out",
            &self.arg(out),
        ])
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert_eq!(self.guard_log(), "", "a test reached past its doubles");
        }
    }
}

#[test]
fn agent_test_runs_only_the_approved_rule_in_both_languages() {
    for language in ["java", "typescript"] {
        let s = Sandbox::new(language);
        let generated = s.propose(&s.answer(), "proposals.json");
        assert_eq!(generated.status.code(), Some(0), "{}", text(&generated));
        s.approve("proposals.json", "RF-01", "approval.json");
        let tested = s.agent_test(
            "proposals.json",
            "approval.json",
            "project/plan.json",
            "report",
        );
        let report = read_json(&s.path("report/report.json"));
        assert_eq!(report["rules"].as_array().unwrap().len(), 1, "{language}");
        assert_eq!(report["rules"][0]["id"], "RF-01");
        assert_eq!(report["mutants"].as_array().unwrap().len(), 1);
        assert_eq!(report["mutants"][0]["operator"], "omit_term");
        assert_eq!(
            serde_json::from_slice::<Value>(&tested.stdout).unwrap(),
            report
        );
        let run = s.rulemut(&[
            "run",
            &s.arg("project/plan.json"),
            "--out",
            &s.arg("run-report"),
        ]);
        assert_eq!(tested.status.code(), run.status.code());
        assert_eq!(
            report["counts"],
            read_json(&s.path("run-report/report.json"))["counts"]
        );

        let kept = fs::read(s.path("report/report.json")).unwrap();
        let repeated = s.agent_test(
            "proposals.json",
            "approval.json",
            "project/plan.json",
            "report",
        );
        assert_eq!(repeated.status.code(), Some(2));
        assert_eq!(fs::read(s.path("report/report.json")).unwrap(), kept);

        let mut plan = read_json(&s.path("project/plan.json"));
        let mut extra = s.candidate("RF-03", json!(1200))["rule"].clone();
        extra["approved"] = json!(true);
        plan["rules"].as_array_mut().unwrap().push(extra);
        fs::write(s.path("project/plan.json"), plan.to_string()).unwrap();
        let rejected = s.agent_test(
            "proposals.json",
            "approval.json",
            "project/plan.json",
            "extra-report",
        );
        assert_eq!(rejected.status.code(), Some(2), "{}", text(&rejected));
        assert!(!s.path("extra-report").exists());
    }
}

#[test]
fn agent_test_keeps_each_engine_exit_code() {
    let s = Sandbox::new("typescript");
    let answer = json!({"schema_version": 1, "candidates": [
        s.candidate("RF-01", json!("limit")),
        s.candidate("RF-02", json!(10000)),
        s.candidate("RF-03", json!(7)),
    ]});
    let generated = s.propose(&answer.to_string(), "proposals.json");
    assert_eq!(generated.status.code(), Some(0), "{}", text(&generated));
    let check = |id: &str, name: &str, verdict: &str, code: i32| {
        s.approve("proposals.json", id, &format!("{name}-approval.json"));
        let output = s.agent_test(
            "proposals.json",
            &format!("{name}-approval.json"),
            &format!("project/{name}.json"),
            name,
        );
        assert_eq!(
            output.status.code(),
            Some(code),
            "{name}: {}",
            text(&output)
        );
        assert_eq!(
            read_json(&s.path(name).join("report.json"))["verdict"],
            verdict
        );
    };
    check("RF-02", "pass", "PASS", 0);
    check("RF-01", "fail", "FAIL", 1);
    check("RF-03", "mismatch", "RULE_MISMATCH", 4);
    fs::write(
        s.path("project/src/broken.test.ts"),
        "import { test } from 'vitest'; test('broken', () => { throw new Error('broken'); });",
    )
    .unwrap();
    check("RF-01", "incomplete", "INCOMPLETE", 3);
}
