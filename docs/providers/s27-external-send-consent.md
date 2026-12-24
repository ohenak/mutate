# S27 external send consent

Document mode: Investigation record.

This record is private.
This record changes no code.
This record changes no test.
This record starts no login.
This record makes no paid live call.
This record contacts no real provider.

## Basis commit

The basis commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.
Label: read in the code.
The parent commit is `b2070f8e6abade7c833383d17fa627b5581e694b`.
Label: read in the code.
The checkout of the basis commit was clean before this file was added.
Label: measured.

Each claim has one label.
The labels are measured, read in the code, quoted from the record, or inferred.

## Question and done check

The investigation asks four questions about S27.

1. Without `--allow-external-send`, does Rulemut reject a subscription run before any send?
2. Without `--allow-external-send`, does Rulemut reject a non-loopback API run before any send?
3. In those rejected runs, does Rulemut start no vendor CLI, including its status command?
4. In those rejected runs, does Rulemut open no network connection?

Done check: each answer has a label and a `file:line` citation.
A local command result supports each answer that a local command can show.
The record lists each difference between S27 and the code.
If the code does not show a point, the record says that the record does not show that point.

Stopping condition: stop after the generate consent path is traced and the local rejected-run checks have run.

## S27 text

Quoted from the record: `docs/providers/specification.yaml:123-130` contains this text.

```
  - id: S27
    title: External send consent
    statement: Without --allow-external-send, Rulemut rejects a subscription run or a non-loopback API run before any send.
    implements: [R19]
    checks:
      - Rulemut starts no vendor CLI, which includes its status command.
      - Rulemut opens no network connection.

```

Quoted from the record: R19 states "Rulemut sends repository content to an external service only after the user gives --allow-external-send."
Citation: `docs/providers/requirements.yaml:126`.

## Overview

Without `--allow-external-send`, Rulemut rejects a subscription run before any send.
Label: measured.
The measured subscription providers were `gpt`, `openai`, `claude`, `anthropic`, and `grok`.
Label: measured.

Without `--allow-external-send`, Rulemut rejects a default API run before any send.
Label: measured.
The measured API providers were `gpt`, `openai`, `claude`, `anthropic`, `grok`, and `gemini`.
Label: measured.
Each default API endpoint is a non-loopback HTTPS URL.
Label: read in the code.
Citations: `src/agent/provider.rs:48-52`.

Without `--allow-external-send`, Rulemut rejects an explicit non-loopback `--endpoint` before any send.
Label: measured.

In those rejected runs, Rulemut starts no vendor CLI.
Label: measured.
The status command is a vendor CLI start.
Label: read in the code.
Citations: `src/agent/provider.rs:675`, `src/agent/provider.rs:682`.

In those rejected runs, Rulemut opens no network connection.
Label: measured.
The `strace` records for those runs contain no `socket` call and no `connect` call.
Label: measured.

## Key concepts

`--allow-external-send` is the generate flag that sets consent.
Label: read in the code.
Citations: `src/agent/provider.rs:161`, `src/agent/provider.rs:167-171`.

A subscription run is a generate run with `--auth subscription`.
Label: read in the code.
Citations: `src/agent/provider.rs:239-241`.

A non-loopback API run is an API generate run whose endpoint host is outside the loopback set.
Label: read in the code.
Citations: `src/agent/provider.rs:307-310`.

The loopback hosts are `localhost`, `127.0.0.1`, and `[::1]`.
Label: read in the code.
Citation: `src/agent/provider.rs:308`.
The `localhost` match ignores ASCII case.
Label: read in the code.
Citation: `src/agent/provider.rs:308`.

A send is a vendor CLI start or an HTTP request through `curl`.
Label: inferred.
The inference uses the two S27 checks and the two generate send sites.
Citations: `docs/providers/specification.yaml:128-129`, `src/agent/provider.rs:487`, `src/agent/provider.rs:658`.

## How it works

### Generate entry

`main` sends `agent` arguments to `agent::execute`.
Label: read in the code.
Citation: `src/main.rs:14`.

`execute` sends `generate` arguments to `provider::generate`.
Label: read in the code.
Citations: `src/agent/mod.rs:436-437`.

`generate` parses the arguments first.
Label: read in the code.
Citation: `src/agent/provider.rs:800`.

The parser stores `--allow-external-send` as a boolean.
Label: read in the code.
Citations: `src/agent/provider.rs:161`, `src/agent/provider.rs:167-171`.

A missing flag leaves that boolean false.
Label: read in the code.
Citation: `src/agent/provider.rs:161`.

`generate` then checks that the output path and the rejected-response path are free.
Label: read in the code.
Citations: `src/agent/provider.rs:801-808`.

`generate` then reads the request file.
Label: read in the code.
Citations: `src/agent/provider.rs:809`, `src/agent/mod.rs:96-97`.

`generate` then calls `check_request`.
Label: read in the code.
Citations: `src/agent/provider.rs:810`, `src/agent/mod.rs:187`.

A generate error becomes exit 2.
Label: read in the code.
Citations: `src/main.rs:14`, `src/main.rs:40-42`.

### Point 1. Subscription reject before any send

S27 states that Rulemut rejects a subscription run before any send when the flag is absent.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125`.

After the request check, `generate` enters the subscription arm when `parsed.subscription` is present.
Label: read in the code.
Citation: `src/agent/provider.rs:818`.

If `allow_external_send` is false, `generate` returns an error.
Label: read in the code.
Citations: `src/agent/provider.rs:819-823`.
Read in the code: `src/agent/provider.rs:819-823` contains this text.

```
        if !parsed.allow_external_send {
            return Err(format!(
                "{} sends the request to an external service; add --allow-external-send",
                vendor.executable
            ));
        }
```

That return occurs before `run_subscription`.
Label: read in the code.
Citations: `src/agent/provider.rs:819-825`.

The error text is `"{executable} sends the request to an external service; add --allow-external-send"`.
Label: read in the code.
Citation: `src/agent/provider.rs:821`.

The executable names are `codex`, `claude`, and `grok`.
Label: read in the code.
Citations: `src/agent/provider.rs:71`, `src/agent/provider.rs:77`, `src/agent/provider.rs:92`.

Measured: each subscription command without the flag exited 2.
Label: measured.
The `gpt` and `openai` runs printed `codex sends the request to an external service; add --allow-external-send`.
Label: measured.
The `claude` and `anthropic` runs printed `claude sends the request to an external service; add --allow-external-send`.
Label: measured.
The `grok` run printed `grok sends the request to an external service; add --allow-external-send`.
Label: measured.
Each of those runs wrote no proposals file.
Label: measured.

A missing request file stops generate before the consent check.
Label: measured.
That run printed `No such file or directory (os error 2)`.
Label: measured.
An existing output file also stops generate before the consent check.
Label: measured.
That run printed `output file already exists`.
Label: measured.
Those earlier stops still occur before any send.
Label: measured.

### Point 2. Non-loopback API reject before any send

S27 states that Rulemut rejects a non-loopback API run before any send when the flag is absent.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125`.

A missing `--auth` value selects the API path.
Label: read in the code.
Citation: `src/agent/provider.rs:240`.

The API path uses the user `--endpoint` or the provider default endpoint.
Label: read in the code.
Citations: `src/agent/provider.rs:837-839`.

`validate_endpoint` then classifies the host.
Label: read in the code.
Citation: `src/agent/provider.rs:840`.

A non-loopback host without consent returns `non-loopback endpoint requires --allow-external-send`.
Label: read in the code.
Citations: `src/agent/provider.rs:309-310`.
Read in the code: `src/agent/provider.rs:307-310` contains this text.

```
    let is_loopback =
        host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "[::1]";
    if !is_loopback && !allow_external_send {
        return Err("non-loopback endpoint requires --allow-external-send".into());
    }
```

That return occurs before `resolve_api_key` and before `run_http_provider`.
Label: read in the code.
Citations: `src/agent/provider.rs:840-842`.

`run_http_provider` is the function that starts `curl`.
Label: read in the code.
Citation: `src/agent/provider.rs:487`.

Measured: each default API command without the flag exited 2.
Label: measured.
Each of those runs printed `non-loopback endpoint requires --allow-external-send`.
Label: measured.
Each of those runs wrote no proposals file.
Label: measured.

Measured: `--endpoint https://api.openai.com/v1/chat/completions` without the flag exited 2 with the same consent error.
Label: measured.
The same result occurred for `http://example.com/v1`, `http://localhost.evil.com/v1`, `http://127.0.0.2/v1`, and `http://[::ffff:127.0.0.1]/v1`.
Label: measured.

Measured: a default OpenAI API run with `OPENAI_API_KEY` unset still printed the consent error.
Label: measured.
The consent check runs before the key check.
Label: read in the code.
Citations: `src/agent/provider.rs:840-841`.

### Point 3. No vendor CLI start

S27 states that Rulemut starts no vendor CLI, which includes its status command.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:128`.

`run_subscription` starts the vendor executable.
Label: read in the code.
Citation: `src/agent/provider.rs:658`.

The OpenAI status command is `codex login status`.
Label: read in the code.
Citation: `src/agent/provider.rs:675`.

The Anthropic status command is `claude auth status`.
Label: read in the code.
Citation: `src/agent/provider.rs:682`.

Grok has no status command on this path.
Label: read in the code.
Citations: `src/agent/provider.rs:688-689`.

The consent return occurs before `run_subscription`.
Label: read in the code.
Citations: `src/agent/provider.rs:819-825`.

Measured: each rejected subscription run left the vendor double log empty.
Label: measured.
The `strace` record of each rejected subscription run shows one `execve` of `rulemut`.
Label: measured.
Those records show no `execve` of `codex`, `claude`, or `grok`.
Label: measured.

Measured control: `--provider gpt --auth subscription --allow-external-send` wrote `codex login status` to the double log.
Label: measured.
That control shows that the vendor double records a status start when consent is present.
Label: inferred.

The consent test installs signed-in vendor doubles and then runs subscription generate without the flag.
Label: read in the code.
Citations: `tests/agent_providers.rs:587-590`.
The test then asserts that `double.log` is empty.
Label: read in the code.
Citation: `tests/agent_providers.rs:596`.
Measured: `consent_is_required_before_any_start_or_send` passed.
Label: measured.

### Point 4. No network connection

S27 states that Rulemut opens no network connection.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:129`.

The API send path starts `curl`.
Label: read in the code.
Citation: `src/agent/provider.rs:487`.

The consent reject returns before that start.
Label: read in the code.
Citations: `src/agent/provider.rs:840-842`.

Measured: each rejected API run left the curl double log empty.
Label: measured.
The `strace` filter was `execve,connect,socket,sendto,sendmsg`.
Label: measured.
Each rejected subscription trace and each rejected default API trace contains no `socket` line and no `connect` line.
Label: measured.
Those traces also contain no `curl` `execve`.
Label: measured.

Measured control: `--provider openai --allow-external-send` started the curl double.
Label: measured.
The curl double recorded `url = "https://api.openai.com/v1/chat/completions"`.
Label: measured.
That control used the curl double, so it contacted no real provider.
Label: measured.

A loopback API run without the flag starts `curl`.
Label: measured.
That run is outside the S27 reject set.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125`.

## Where things are

| Item | Place |
| --- | --- |
| S27 text | `docs/providers/specification.yaml:123-130` |
| R19 text | `docs/providers/requirements.yaml:124-126` |
| `--allow-external-send` parse | `src/agent/provider.rs:161`, `src/agent/provider.rs:167-171` |
| Default API endpoints | `src/agent/provider.rs:46-54` |
| Loopback host test | `src/agent/provider.rs:307-310` |
| Generate entry | `src/agent/provider.rs:799-810` |
| Subscription consent reject | `src/agent/provider.rs:818-823` |
| API consent reject | `src/agent/provider.rs:837-840` |
| Vendor CLI start | `src/agent/provider.rs:658` |
| Status commands | `src/agent/provider.rs:675`, `src/agent/provider.rs:682` |
| `curl` start | `src/agent/provider.rs:487` |
| CLI exit 2 | `src/main.rs:14`, `src/main.rs:40-42` |
| Consent test | `tests/agent_providers.rs:581-597` |
| P24 consent property | `docs/providers/properties.yaml:66-76` |

Label for each row: read in the code, except the S27 row and the R19 row, which are quoted from the record.

## Differences

1. S27 does not name the error text.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
The subscription error names the vendor executable and tells the user to add `--allow-external-send`.
Label: read in the code.
Citation: `src/agent/provider.rs:821`.
The API error is `non-loopback endpoint requires --allow-external-send`.
Label: read in the code.
Citation: `src/agent/provider.rs:310`.

2. S27 does not name the exit code.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
A generate error exits 2.
Label: read in the code.
Citations: `src/main.rs:14`, `src/main.rs:40-42`.
Measured rejected runs exited 2.
Label: measured.

3. S27 says that Rulemut rejects the run before any send.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125`.
The code reads the request file and checks the request before the consent reject.
Label: read in the code.
Citations: `src/agent/provider.rs:809-810`, `src/agent/provider.rs:819`, `src/agent/provider.rs:840`.
The code also checks the output path before the consent reject.
Label: read in the code.
Citations: `src/agent/provider.rs:802-808`.
Measured: a rejected subscription run opened `/tmp/s27-measure/request.json`.
Label: measured.
Those local file operations are outside the two S27 checks.
Label: inferred.

4. S27 does not state a loopback exception.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
The code permits a loopback API send without `--allow-external-send`.
Label: read in the code.
Citations: `src/agent/provider.rs:307-312`.
Measured: `--endpoint http://127.0.0.1:<port>/v1/chat/completions` without the flag started `curl` and reached a local loopback server.
Label: measured.
Measured: `localhost`, `LOCALHOST`, and `[::1]` without the flag also started the curl double.
Label: measured.

5. S27 does not define the loopback host set.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125`.
The code treats only `localhost`, `127.0.0.1`, and `[::1]` as loopback.
Label: read in the code.
Citation: `src/agent/provider.rs:308`.
Quoted from the record: `README.md:149` names those three hosts.
Quoted from the record: `docs/foundation/phase2-contract.md:50` names those three hosts.

6. S27 does not say that a missing `--endpoint` uses a default HTTPS URL.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
The default endpoints are non-loopback.
Label: read in the code.
Citations: `src/agent/provider.rs:48-52`.
Measured default API runs without the flag printed the non-loopback consent error.
Label: measured.

7. S27 does not mention the command provider.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
The command path starts `sh` with no consent check.
Label: read in the code.
Citations: `src/agent/provider.rs:812-817`, `src/agent/provider.rs:617`.
Measured: `--provider command` without the flag ran the local command.
Label: measured.
Quoted from the record: `docs/foundation/phase2-contract.md:50` states that `command` runs locally without `--allow-external-send`.

8. S27 check 1 names a vendor status command.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:128`.
The Grok subscription path has no status command.
Label: read in the code.
Citations: `src/agent/provider.rs:688-689`.
The Grok consent reject still occurs before any Grok start.
Label: read in the code.
Citations: `src/agent/provider.rs:819-825`.
Measured: the rejected Grok subscription run started no `grok` process.
Label: measured.

9. S27 does not state parse rejects that occur before the consent check.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:123-130`.
`--auth subscription` with `gemini` fails at parse.
Label: read in the code.
Citations: `src/agent/provider.rs:241-242`.
Measured: that command printed `this provider has no subscription run; use --auth api, or select gpt, claude, or grok`.
Label: measured.

10. The consent test asserts an empty `double.log`.
Label: read in the code.
Citation: `tests/agent_providers.rs:596`.
Vendor doubles write `double.log`.
Label: read in the code.
Citation: `tests/agent_providers.rs:226`.
The curl guard writes `guard.log`.
Label: read in the code.
Citations: `tests/agent_providers.rs:80-83`.
The consent test does not read `guard.log`.
Label: read in the code.
Citations: `tests/agent_providers.rs:581-597`.
This test gap is a difference in test coverage of S27 check 2.
Label: inferred.
The measured `strace` runs still show no network connection on the rejected API runs.
Label: measured.

11. Quoted from the record: P24 states "Without --allow-external-send, a subscription run or non-loopback API run starts nothing and sends nothing."
Citation: `docs/providers/properties.yaml:68`.
S27 states the reject and the two checks.
Label: quoted from the record.
Citation: `docs/providers/specification.yaml:125-129`.
P24 uses the words "starts nothing".
Label: quoted from the record.
Citation: `docs/providers/properties.yaml:68`.

The investigation changed no code to remove a difference.

## Commands and results

The default Cargo is 1.83.0.
Label: measured.
`cargo --version` printed `cargo 1.83.0 (5ffbef321 2024-10-29)`.
Label: measured.

The default Cargo cannot parse a locked crate.
Label: measured.
`cargo build --locked` exited 101.
Label: measured.
The message included `feature edition2024 is required`.
Label: measured.

The investigation then used `rustup run stable cargo`.
Label: measured.
`rustup run stable cargo build --locked` exited 0.
Label: measured.

Each generate command used `/agent/repos/mutate/target/debug/rulemut`.
Label: measured.
`PATH` started with `/tmp/s27-measure/bin`.
Label: measured.
That directory held doubles for `codex`, `claude`, `grok`, and `curl`.
Label: measured.
Each double appended its start to `/tmp/s27-measure/double.log` and then exited 97.
Label: measured.
The key variables held sentinel values.
Label: measured.
No command started a login.
Label: measured.
No command contacted a real provider.
Label: measured.

The request file was `/tmp/s27-measure/request.json`.
Label: measured.
`rulemut agent prepare examples/java/rules.json --out /tmp/s27-measure/request.json` exited 0.
Label: measured.

Each rejected-run `strace` command used this form:

```
strace -f -o <trace> -e trace=execve,connect,socket,sendto,sendmsg \
  ./target/debug/rulemut agent generate /tmp/s27-measure/request.json <options> --out <file>
```

Label: measured.

| Case | Options | Exit | Standard error | Double log | `socket` or `connect` |
| --- | --- | --- | --- | --- | --- |
| Subscription `gpt` | `--provider gpt --auth subscription` | 2 | `codex sends the request to an external service; add --allow-external-send` | empty | none |
| Subscription `openai` | `--provider openai --auth subscription` | 2 | `codex sends the request to an external service; add --allow-external-send` | empty | none |
| Subscription `claude` | `--provider claude --auth subscription` | 2 | `claude sends the request to an external service; add --allow-external-send` | empty | none |
| Subscription `anthropic` | `--provider anthropic --auth subscription` | 2 | `claude sends the request to an external service; add --allow-external-send` | empty | none |
| Subscription `grok` | `--provider grok --auth subscription` | 2 | `grok sends the request to an external service; add --allow-external-send` | empty | none |
| Default API `gpt` | `--provider gpt` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API `openai` | `--provider openai` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API `claude` | `--provider claude` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API `anthropic` | `--provider anthropic` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API `grok` | `--provider grok` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API `gemini` | `--provider gemini` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Default API with `--auth api` | `--provider gpt --auth api` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| Explicit OpenAI URL | `--provider openai --endpoint https://api.openai.com/v1/chat/completions` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| `example.com` | `--provider openai --endpoint http://example.com/v1` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| `localhost.evil.com` | `--provider openai --endpoint http://localhost.evil.com/v1` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| `127.0.0.2` | `--provider openai --endpoint http://127.0.0.2/v1` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |
| IPv4-mapped IPv6 | `--provider openai --endpoint http://[::ffff:127.0.0.1]/v1` | 2 | `non-loopback endpoint requires --allow-external-send` | empty | none |

Label for each row: measured.
Each rejected run wrote no proposals file.
Label: measured.
Each rejected `strace` record contains the `rulemut` `execve` and the exit.
Label: measured.
The `sub-gpt` trace is two lines.
Label: measured.
The `api-openai` trace is two lines.
Label: measured.

### Other measured commands

Missing request, subscription: exit 2, `No such file or directory (os error 2)`, empty double log.
Label: measured.

Missing request, API: exit 2, `No such file or directory (os error 2)`, empty double log.
Label: measured.

Existing output file: exit 2, `output file already exists: /tmp/s27-measure/out/exists.json; select a new --out path`.
Label: measured.

Default API with `OPENAI_API_KEY` unset: exit 2, `non-loopback endpoint requires --allow-external-send`.
Label: measured.

Control subscription with consent: exit 2, `codex shows no subscription login; run codex login`.
Label: measured.
The double log contained `codex login status`.
Label: measured.
The vendor double exits 97 after it records the start, so the login text is the later missing-login path.
Label: inferred.

Control default API with consent: exit 2, `provider HTTP request failed:`.
Label: measured.
The double log showed a `curl` start.
Label: measured.
The curl double recorded the default OpenAI URL and the sentinel bearer header.
Label: measured.

Loopback `127.0.0.1` without consent: `curl` connected to the local server.
Label: measured.
The loopback server recorded the POST body.
Label: measured.
This run used the system `curl` against `127.0.0.1` only.
Label: measured.

`localhost`, `LOCALHOST`, and `[::1]` without consent started the curl double.
Label: measured.
The localhost curl config contained `url = "http://localhost:9/v1"`.
Label: measured.

Command provider without consent ran the local command.
Label: measured.
The later candidate check failed because the command answer had an empty `candidates` array.
Label: measured.

`--provider command --allow-external-send` exited 2 with `HTTP provider options are unsupported for command provider`.
Label: measured.

Duplicate `--allow-external-send` exited 2 with `duplicate option --allow-external-send`.
Label: measured.

`--provider gemini --auth subscription` exited 2 with the no-subscription parse error.
Label: measured.

### Test command

```
rustup run stable cargo test --locked --test agent_providers consent_is_required_before_any_start_or_send -- --test-threads=1 --nocapture
```

Result: `test consent_is_required_before_any_start_or_send ... ok`.
Label: measured.
Exit: 0.
Label: measured.

## What the record does not show

The record does not show a completed subscription generate with a real vendor CLI.
The record does not show a completed API generate against a real provider.
The record does not show a login.
The record does not show a packet capture of the whole machine.
The network check used `strace` of the `rulemut` process tree.
The record does not show every possible non-loopback URL.
The record shows the host test and a sample of rejected endpoints.
The record does not show macOS or Windows behavior.
The commands ran on Linux.
The record does not show the full `cargo test --locked` suite.
The investigation ran the named consent test only.
The record does not show that `consent_is_required_before_any_start_or_send` asserts an empty `guard.log`.
The test source does not contain that assertion.
The record does not show the result of `tests/agent_workflow.rs` `generate_rejects_non_loopback_without_allow_external_send`.
That test names live provider hosts in its reject list.
This investigation did not run that test.
The record does not show a product benefit.
