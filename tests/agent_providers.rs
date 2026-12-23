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

const VENDORS: [(&str, &str); 3] = [("gpt", "codex"), ("claude", "claude"), ("grok", "grok")];

/// Vendor doubles record each start. The two shell bodies give the status and generation results.
impl Sandbox {
    fn vendor(&self, executable: &str, status: &str, generate: &str) {
        script(
            &self.path("bin").join(executable),
            &format!(
                r#"case "$1 $2" in "login status"|"auth status") phase=status ;; *) phase=generate ;; esac
record='{root}/{executable}'.$phase
echo "{executable} $phase" >> '{root}/double.log'
printf '%s\n' "$@" > "$record.args"
env > "$record.env"
pwd > "$record.cwd"
ls -A > "$record.ls"
if [ $phase = status ]; then
{status}
exit
fi
answer='{root}/{executable}.answer'
while [ $# -gt 0 ]; do
  case "$1" in
    --output-last-message) out=$2 ;;
    --prompt-file) cp "$2" "$record.prompt" ;;
  esac
  shift
done
[ {executable} = grok ] || cat > "$record.prompt"
{generate}"#,
                root = self.arg(""),
            ),
        );
    }

    /// Install a signed-in double that returns this answer in the documented envelope.
    fn ready(&self, executable: &str, answer: &str) {
        let (status, generate, envelope) = match executable {
            "codex" => (
                "echo 'Logged in using ChatGPT' >&2",
                "cp \"$answer\" \"$out\"; echo progress",
                answer.to_string(),
            ),
            "claude" => (
                "echo '{\"authMethod\": \"claude.ai\"}'",
                "cat \"$answer\"",
                json!({"is_error": false, "result": answer}).to_string(),
            ),
            _ => (
                "exit 96",
                "cat \"$answer\"",
                json!({"text": answer, "stopReason": "end_turn"}).to_string(),
            ),
        };
        self.vendor(executable, status, generate);
        fs::write(self.path(&format!("{executable}.answer")), envelope).unwrap();
    }

    fn generate(&self, provider: &str, options: &[&str], out: &str) -> Output {
        self.agent(
            &[
                &[
                    "generate",
                    &self.arg("request.json"),
                    "--provider",
                    provider,
                    "--out",
                    &self.arg(out),
                ],
                options,
            ]
            .concat(),
        )
    }

    fn subscribe(&self, provider: &str, options: &[&str], out: &str) -> Output {
        self.generate(
            provider,
            &[
                &["--auth", "subscription", "--allow-external-send"],
                options,
            ]
            .concat(),
            out,
        )
    }

    fn record(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap_or_default()
    }

    fn set(&mut self, key: &str, value: &str) {
        self.env.push((key.into(), value.into()));
    }

    fn rejected(&self, output: &Output, out: &str, needle: &str) {
        let message = text(output);
        assert_eq!(output.status.code(), Some(2), "{message}");
        assert!(message.contains(needle), "expected {needle:?}: {message}");
        assert!(!self.path(out).exists());
    }
}

/// A loopback server that gives one fixed reply and records each raw request.
struct Server {
    url: String,
    requests: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Server {
    fn start(status: u16, reply: String) -> Self {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/v1/chat/completions",
            listener.local_addr().unwrap()
        );
        let requests = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let log = requests.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut raw = vec![];
                let mut buffer = [0u8; 65536];
                loop {
                    let n = stream.read(&mut buffer).unwrap_or(0);
                    raw.extend_from_slice(&buffer[..n]);
                    let content = String::from_utf8_lossy(&raw).into_owned();
                    let complete = content.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                        let length = head
                            .lines()
                            .filter_map(|l| l.split_once(": "))
                            .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                            .map_or(0, |(_, v)| v.parse().unwrap());
                        body.len() >= length
                    });
                    if complete || n == 0 {
                        log.lock().unwrap().push(content);
                        break;
                    }
                }
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} Reply\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                );
            }
        });
        Self { url, requests }
    }

    fn chat(answer: &str) -> Self {
        Self::start(
            200,
            json!({"choices": [{"finish_reason": "stop", "message": {"content": answer}}]})
                .to_string(),
        )
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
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

#[test]
fn auth_options_reject_incompatible_values_before_any_start() {
    let mut s = Sandbox::new("typescript");
    for key in ["OPENAI_API_KEY", "GEMINI_API_KEY"] {
        s.set(key, "sentinel-key");
    }
    for (_, executable) in VENDORS {
        s.ready(executable, &s.answer());
    }
    let server = Server::chat(&s.answer());
    let touch = format!("touch '{}'", s.arg("command-started"));
    let subscription = ["--auth", "subscription", "--allow-external-send"];
    for (provider, options) in [
        ("gpt", vec!["--auth", "oauth", "--endpoint", &server.url]),
        ("command", vec!["--auth", "api", "--provider-cmd", &touch]),
        (
            "command",
            vec!["--auth", "subscription", "--provider-cmd", &touch],
        ),
        ("gemini", subscription.to_vec()),
        (
            "gpt",
            [&subscription[..], &["--endpoint", &server.url]].concat(),
        ),
        (
            "gpt",
            [&subscription[..], &["--api-key-env", "OPENAI_API_KEY"]].concat(),
        ),
        (
            "gpt",
            [&subscription[..], &["--provider-cmd", &touch]].concat(),
        ),
    ] {
        let output = s.generate(provider, &options, "proposals.json");
        s.rejected(&output, "proposals.json", "--");
        assert!(
            !text(&output).contains("unknown option"),
            "{provider} {options:?}: {}",
            text(&output)
        );
    }
    assert_eq!(s.record("double.log"), "");
    assert_eq!(server.requests(), Vec::<String>::new());
    assert!(!s.path("command-started").exists());
}

#[test]
fn auth_options_accept_api_as_the_default_value() {
    let s = Sandbox::new("typescript");
    let server = Server::chat(&s.answer());
    for (index, options) in [
        vec!["--endpoint", &server.url],
        vec!["--auth", "api", "--endpoint", &server.url],
    ]
    .iter()
    .enumerate()
    {
        let output = s.generate("grok", options, &format!("{index}.json"));
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    }
    assert_eq!(server.requests().len(), 2);
}

#[test]
fn consent_is_required_before_any_start_or_send() {
    let mut s = Sandbox::new("typescript");
    for key in KEYS {
        s.set(key, "sentinel-key");
    }
    for (provider, executable) in VENDORS {
        s.ready(executable, &s.answer());
        let output = s.generate(provider, &["--auth", "subscription"], "proposals.json");
        s.rejected(&output, "proposals.json", "--allow-external-send");
    }
    for provider in ["gpt", "claude", "grok", "gemini"] {
        let output = s.generate(provider, &[], "proposals.json");
        s.rejected(&output, "proposals.json", "--allow-external-send");
    }
    assert_eq!(s.record("double.log"), "");
}

#[test]
fn isolation_keeps_the_request_out_of_arguments_and_the_project() {
    let s = Sandbox::new("typescript");
    let source_text = "captured - prior";
    let request = read_json(&s.path("request.json"));
    assert!(request["source"].as_str().unwrap().contains(source_text));
    for (provider, executable) in VENDORS {
        s.ready(executable, &s.answer());
        for model in [None, Some("model-x")] {
            let options = model.map_or(vec![], |m| vec!["--model", m]);
            let out = format!("{executable}-{}.json", model.unwrap_or("default"));
            let output = s.subscribe(provider, &options, &out);
            assert_eq!(output.status.code(), Some(0), "{}", text(&output));
            assert_eq!(
                read_json(&s.path(&out))["candidates"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );

            let raw = s.record(&format!("{executable}.generate.args"));
            assert!(!raw.contains(source_text));
            let arguments: Vec<&str> = raw.strip_suffix('\n').unwrap().split('\n').collect();
            let after = |flag: &str| {
                let at = arguments.iter().position(|a| *a == flag).unwrap();
                arguments[at + 1]
            };
            let mut expected = match executable {
                "codex" => vec![
                    "exec",
                    "--sandbox",
                    "read-only",
                    "--ephemeral",
                    "--skip-git-repo-check",
                    "--output-last-message",
                    after("--output-last-message"),
                ],
                "claude" => vec![
                    "-p",
                    after("-p"),
                    "--output-format",
                    "json",
                    "--tools",
                    "",
                    "--strict-mcp-config",
                    "--safe-mode",
                    "--no-session-persistence",
                    "--system-prompt",
                    after("--system-prompt"),
                ],
                _ => vec![
                    "--prompt-file",
                    after("--prompt-file"),
                    "--output-format",
                    "json",
                    "--no-auto-update",
                    "--verbatim",
                    "--no-memory",
                    "--no-subagents",
                    "--disable-web-search",
                    "--max-turns",
                    "1",
                    "--sandbox",
                    "strict",
                    "--deny",
                    "Bash",
                    "--deny",
                    "Edit",
                    "--deny",
                    "Write",
                    "--deny",
                    "Read",
                    "--deny",
                    "Grep",
                    "--deny",
                    "WebFetch",
                    "--deny",
                    "MCPTool",
                ],
            };
            expected.extend(model.map_or(vec![], |m| vec!["--model", m]));
            if executable == "codex" {
                expected.push("-");
            }
            assert_eq!(arguments, expected);

            let prompt = s.record(&format!("{executable}.generate.prompt"));
            assert!(prompt.contains(source_text));
            assert!(prompt.contains(request["source_ref"]["digest"].as_str().unwrap()));
            let cwd = s.record(&format!("{executable}.generate.cwd"));
            let cwd = Path::new(cwd.trim());
            assert!(!cwd.starts_with(s.path("project").canonicalize().unwrap()));
            assert!(!cwd.exists(), "the temporary directory remains");
            let listing = s.record(&format!("{executable}.generate.ls"));
            let only_file = if executable == "grok" {
                Path::new(after("--prompt-file"))
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
            } else {
                ""
            };
            assert_eq!(listing.trim(), only_file);
            assert_eq!(fs::read_dir(s.path("tmp")).unwrap().count(), 0);
        }
    }
}

#[test]
fn isolation_timeout_stops_the_process_group() {
    let s = Sandbox::new("typescript");
    for (provider, executable) in VENDORS {
        s.ready(executable, "");
        let status = match executable {
            "codex" => "echo 'Logged in using ChatGPT' >&2",
            _ => "echo '{\"authMethod\": \"claude.ai\"}'",
        };
        let pid_file = format!("{executable}.pid");
        s.vendor(
            executable,
            status,
            &format!("sleep 60 & echo $! > '{}'; wait", s.arg(&pid_file)),
        );
        let started = std::time::Instant::now();
        let output = s.subscribe(provider, &["--timeout-seconds", "1"], "proposals.json");
        assert!(
            started.elapsed().as_secs() < 20,
            "{executable} ran past its timeout"
        );
        s.rejected(&output, "proposals.json", "--timeout-seconds");
        let pid = s.record(&pid_file);
        let stat = fs::read_to_string(format!("/proc/{}/stat", pid.trim())).unwrap_or_default();
        assert!(
            stat.is_empty() || stat.contains(") Z "),
            "{executable} left a process: {stat}"
        );
        assert_eq!(fs::read_dir(s.path("tmp")).unwrap().count(), 0);
    }
}

#[test]
fn billing_variables_do_not_reach_the_vendor() {
    let removed: [(&str, &str, &[&str]); 3] = [
        (
            "gpt",
            "codex",
            &["OPENAI_API_KEY", "CODEX_API_KEY", "OPENAI_BASE_URL"],
        ),
        (
            "claude",
            "claude",
            &[
                "ANTHROPIC_API_KEY",
                "ANTHROPIC_AUTH_TOKEN",
                "ANTHROPIC_BASE_URL",
                "ANTHROPIC_PROFILE",
                "ANTHROPIC_FEDERATION_RULE_ID",
                "CLAUDE_CODE_USE_BEDROCK",
                "CLAUDE_CODE_USE_VERTEX",
                "CLAUDE_CODE_USE_FOUNDRY",
            ],
        ),
        ("grok", "grok", &["XAI_API_KEY", "GROK_XAI_API_BASE_URL"]),
    ];
    let mut s = Sandbox::new("typescript");
    for (_, _, names) in removed {
        for name in names {
            s.set(name, "1");
        }
    }
    s.set("CLAUDE_CODE_OAUTH_TOKEN", "subscription-token");
    for (provider, executable, names) in removed {
        s.ready(executable, &s.answer());
        let output = s.subscribe(provider, &[], &format!("{executable}.json"));
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
        let phases: &[&str] = if executable == "grok" {
            &["generate"]
        } else {
            &["status", "generate"]
        };
        for phase in phases {
            let environment = s.record(&format!("{executable}.{phase}.env"));
            assert!(environment.contains("HOME="));
            for name in names {
                assert!(
                    !environment
                        .lines()
                        .any(|l| l.starts_with(&format!("{name}="))),
                    "{executable} {phase} received {name}"
                );
            }
        }
    }
    assert!(s
        .record("claude.generate.env")
        .contains("CLAUDE_CODE_OAUTH_TOKEN=subscription-token"));
}

#[test]
fn login_check_fails_closed() {
    let s = Sandbox::new("typescript");
    let cases: [(&str, &str, &str, &[&str]); 2] = [
        (
            "gpt",
            "codex",
            "codex login",
            &[
                "echo 'Not logged in' >&2; exit 1",
                "echo 'API key configured - sk-***' >&2",
                "echo 'Logged in using access token' >&2",
                "echo 'Signed in' >&2",
                "echo 'Logged in using ChatGPT' >&2; exit 1",
                "",
            ],
        ),
        (
            "claude",
            "claude",
            "claude auth login",
            &[
                "echo '{\"authMethod\": \"none\"}'; exit 1",
                "echo '{\"authMethod\": \"api_key\"}'",
                "echo '{\"authMethod\": \"api_key_helper\"}'",
                "echo '{\"authMethod\": \"third_party\"}'",
                "echo '{\"loggedIn\": true}'",
                "echo 'claude.ai'",
                "echo '{\"authMethod\": \"claude.ai\"}'; exit 1",
            ],
        ),
    ];
    for (provider, executable, login, statuses) in cases {
        for status in statuses {
            s.vendor(executable, status, "exit 0");
            let output = s.subscribe(provider, &[], "proposals.json");
            s.rejected(&output, "proposals.json", login);
        }
    }
    let log = s.record("double.log");
    assert_eq!(log.lines().count(), 13);
    assert!(!log.contains("generate"), "{log}");
}

#[test]
fn login_check_accepts_a_claude_subscription_token() {
    let s = Sandbox::new("typescript");
    s.ready("claude", &s.answer());
    s.vendor(
        "claude",
        "echo '{\"authMethod\": \"oauth_token\"}'",
        "cat \"$answer\"",
    );
    let output = s.subscribe("claude", &[], "proposals.json");
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
}

#[test]
fn credential_values_stay_out_of_each_channel() {
    const SECRET: &str = "sentinel-credential-7f3a";
    let mut s = Sandbox::new("typescript");
    for key in KEYS {
        s.set(key, SECRET);
    }
    for file in [
        ".codex/auth.json",
        ".claude/.credentials.json",
        ".grok/auth.json",
    ] {
        let path = s.path("home").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("{{\"token\": \"{SECRET}\"}}")).unwrap();
    }
    let mut outputs = vec![];
    for (provider, executable) in VENDORS {
        s.ready(executable, &s.answer());
        outputs.push(s.subscribe(provider, &[], &format!("{executable}-ok.json")));
        assert_eq!(outputs.last().unwrap().status.code(), Some(0));
        let leak = format!("echo '{SECRET}'; echo '{SECRET}' >&2; exit 1");
        let status = match executable {
            "codex" => "echo 'Logged in using ChatGPT' >&2",
            _ => "echo '{\"authMethod\": \"claude.ai\"}'",
        };
        s.vendor(executable, status, &leak);
        outputs.push(s.subscribe(provider, &[], &format!("{executable}-failed.json")));
        if executable != "grok" {
            s.vendor(executable, &leak, "exit 0");
            outputs.push(s.subscribe(provider, &[], &format!("{executable}-status.json")));
        }
    }
    let mut echo: Value = serde_json::from_str(&s.answer()).unwrap();
    echo["candidates"][0]["rationale"] = json!(format!("The key is {SECRET}"));
    let accepted = Server::chat(&echo.to_string());
    outputs.push(s.generate("gpt", &["--endpoint", &accepted.url], "api-ok.json"));
    assert_eq!(outputs.last().unwrap().status.code(), Some(0));
    echo["candidates"][0]["rule"]["before"] = json!("absent - text");
    echo["candidates"][0]["rule"]["after"] = json!("absent");
    let rejected = Server::chat(&echo.to_string());
    outputs.push(s.generate("gpt", &["--endpoint", &rejected.url], "api-bad.json"));
    assert!(s.path("api-bad.json.rejected.json").exists());
    let denied = Server::start(401, format!("invalid key {SECRET}"));
    outputs.push(s.generate("gpt", &["--endpoint", &denied.url], "api-denied.json"));
    assert!(text(outputs.last().unwrap()).contains("[REDACTED]"));

    for output in &outputs {
        assert!(!text(output).contains(SECRET), "{}", text(output));
    }
    for entry in fs::read_dir(s.dir.path()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if name.ends_with(".json") || name.ends_with(".args") || name.ends_with(".prompt") {
            assert!(!s.record(&name).contains(SECRET), "{name}");
        }
    }
}

#[test]
fn unapproved_candidates_come_from_each_response_path() {
    let s = Sandbox::new("typescript");
    let answer = s.answer();
    let duplicate = answer.replacen(
        "\"approved\":true",
        "\"approved\":true,\"approved\":false",
        1,
    );
    assert_ne!(answer, duplicate);
    for (name, content, code) in [("ok", &answer, 0), ("duplicate", &duplicate, 2)] {
        let server = Server::chat(content);
        let mut outputs = vec![
            ("command", s.propose(content, &format!("{name}-command"))),
            (
                "import",
                s.agent(&[
                    "import",
                    &s.arg("answer.json"),
                    "--request",
                    &s.arg("request.json"),
                    "--out",
                    &s.arg(&format!("{name}-import")),
                ]),
            ),
            (
                "api",
                s.generate(
                    "openai",
                    &["--endpoint", &server.url],
                    &format!("{name}-api"),
                ),
            ),
        ];
        for (provider, executable) in VENDORS {
            s.ready(executable, content);
            outputs.push((
                executable,
                s.subscribe(provider, &[], &format!("{name}-{executable}")),
            ));
        }
        for (path, output) in outputs {
            assert_eq!(
                output.status.code(),
                Some(code),
                "{path}: {}",
                text(&output)
            );
            let out = s.path(&format!("{name}-{path}"));
            assert_eq!(out.exists(), code == 0);
            if code != 0 {
                continue;
            }
            let proposals = read_json(&out);
            for candidate in proposals["candidates"].as_array().unwrap() {
                assert_eq!(candidate["rule"]["approved"], false, "{path}");
            }
            let mut plan = read_json(&s.path("project/rules.json"));
            plan["rules"] = json!([proposals["candidates"][0]["rule"]]);
            fs::write(s.path("project/unapproved.json"), plan.to_string()).unwrap();
            let validated = s.rulemut(&["validate", &s.arg("project/unapproved.json")]);
            assert_eq!(validated.status.code(), Some(2));
        }
    }
}

#[test]
fn failure_of_a_vendor_gives_a_recovery_action() {
    let s = Sandbox::new("typescript");
    let logged_in = |executable: &str| match executable {
        "codex" => "echo 'Logged in using ChatGPT' >&2",
        _ => "echo '{\"authMethod\": \"claude.ai\"}'",
    };
    for (provider, executable) in VENDORS {
        s.ready(executable, &s.answer());
        let deliver = if executable == "codex" {
            "cp \"$answer\" \"$out\""
        } else {
            "cat \"$answer\""
        };
        let mut cases = vec![
            (
                format!("{deliver}; echo 'quota reached' >&2; exit 3"),
                "quota reached",
            ),
            ("exit 0".into(), "answer"),
            ("sleep 30".into(), "--timeout-seconds"),
        ];
        match executable {
            "claude" => cases.push((
                "echo '{\"is_error\": true, \"result\": \"limit reached\"}'".into(),
                "limit reached",
            )),
            "grok" => {
                cases.push((
                    "echo '{\"type\": \"error\", \"message\": \"no session\"}'; exit 1".into(),
                    "grok login",
                ));
                cases.push((
                    "echo '{\"text\": \"{}\", \"stopReason\": \"max_tokens\"}'".into(),
                    "smaller request",
                ));
            }
            _ => {}
        }
        for (generate, needle) in cases {
            let _ = fs::remove_file(s.path("double.log"));
            s.vendor(executable, logged_in(executable), &generate);
            let output = s.subscribe(provider, &["--timeout-seconds", "2"], "proposals.json");
            s.rejected(&output, "proposals.json", needle);
            assert_eq!(s.record("double.log").matches("generate").count(), 1);
        }
    }
}

#[test]
fn failure_of_a_missing_vendor_names_the_install_page() {
    let mut s = Sandbox::new("typescript");
    let empty = s.arg("bin");
    s.set("PATH", &empty);
    for (provider, _) in VENDORS {
        let output = s.subscribe(provider, &[], "proposals.json");
        s.rejected(&output, "proposals.json", "https://");
    }
}

#[test]
fn failure_of_an_api_reports_the_status_and_keeps_existing_files() {
    let s = Sandbox::new("typescript");
    let denied = Server::start(401, "denied".into());
    let output = s.generate("grok", &["--endpoint", &denied.url], "proposals.json");
    s.rejected(&output, "proposals.json", "401");
    assert_eq!(denied.requests().len(), 1);
    fs::write(s.path("existing.json"), "keep").unwrap();
    let output = s.generate("grok", &["--endpoint", &denied.url], "existing.json");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(s.record("existing.json"), "keep");
    assert_eq!(denied.requests().len(), 1);
}

#[test]
fn credential_placeholder_does_not_change_the_answer() {
    let mut s = Sandbox::new("typescript");
    s.set("OPENAI_API_KEY", "limit");
    let server = Server::chat(&s.answer());
    let output = s.generate("gpt", &["--endpoint", &server.url], "proposals.json");
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let candidate = &read_json(&s.path("proposals.json"))["candidates"][0];
    assert_eq!(candidate["rationale"], "Refund limit");
    assert_eq!(candidate["rule"]["expected"], "limit");
}

/// Run the README command that contains this text, with sandbox paths and the local endpoint.
fn run_readme_example(s: &Sandbox, marker: &str, endpoint: &str) -> Output {
    let readme =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
    let line = readme
        .lines()
        .find(|l| l.starts_with("cargo run --locked -- agent generate") && l.contains(marker))
        .unwrap_or_else(|| panic!("README has no generate example with {marker}"));
    let line = line
        .replace("/tmp/", &s.arg(""))
        .replace("http://127.0.0.1:8080/v1/chat/completions", endpoint)
        .replacen("cargo run --locked --", env!("CARGO_BIN_EXE_rulemut"), 1);
    Command::new("sh")
        .args(["-c", &line])
        .env(
            "PATH",
            format!("{}:{}", s.arg("guard"), std::env::var("PATH").unwrap()),
        )
        .env("LOCAL_LLM_KEY", "sentinel-local-key")
        .env_remove("OPENAI_API_KEY")
        .output()
        .unwrap()
}

#[test]
fn extension_examples_in_the_readme_work() {
    let s = Sandbox::new("typescript");
    let server = Server::chat(&s.answer());
    let endpoint = run_readme_example(&s, "--api-key-env LOCAL_LLM_KEY", &server.url);
    assert_eq!(endpoint.status.code(), Some(0), "{}", text(&endpoint));
    assert!(server.requests()[0].contains("Authorization: Bearer sentinel-local-key"));
    let approved = |output: &Output| {
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["candidates"][0]["rule"]
            ["approved"]
            .clone()
    };
    assert_eq!(approved(&endpoint), false);

    fs::write(s.path("response.json"), s.answer()).unwrap();
    let command = run_readme_example(&s, "--provider command", &server.url);
    assert_eq!(command.status.code(), Some(0), "{}", text(&command));
    assert_eq!(approved(&command), false);

    let invalid = s.propose("this is not JSON", "invalid.json");
    s.rejected(&invalid, "invalid.json", "JSON");
}

#[test]
fn local_only_guards_stop_each_external_start() {
    let mut s = Sandbox::new("typescript");
    for key in KEYS {
        s.set(key, "sentinel-key");
    }
    for provider in ["gpt", "claude", "grok", "gemini"] {
        let output = s.generate(provider, &["--allow-external-send"], "proposals.json");
        assert_eq!(output.status.code(), Some(2));
    }
    for (provider, _) in VENDORS {
        let output = s.subscribe(provider, &[], "proposals.json");
        assert_eq!(output.status.code(), Some(2));
    }
    let log = s.guard_log();
    assert_eq!(log.matches("curl external").count(), 4, "{log}");
    for vendor in [
        "codex login status",
        "claude auth status",
        "grok --prompt-file",
    ] {
        assert!(log.contains(vendor), "{log}");
    }
    fs::remove_file(s.path("guard.log")).unwrap();
}
