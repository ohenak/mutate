# S26 Authentication selection

Document mode: Investigation record.

Basis commit: `d4790e845ac1af3e0479cce38d9711decc476c31`.

This record is read-only.
This record changes no code.
This record changes no test.
This record starts no login.
This record makes no paid live call.
This record contacts no real provider.

Each claim has one label.
The labels are measured, read in the code, quoted from the record, or inferred.

## Question and done check

The question asks four facts about S26.
The first fact is whether `--auth` selects `api` or `subscription`.
The first fact also asks whether `api` is the default when `--auth` is absent.
The second fact is whether the generate command form matches the listed command.
The third fact is whether each of the four rejected cases stops before any start or send.
The fourth fact is whether the default timeouts are api 300, subscription 300, and command 60.

The done check has five parts.
The record quotes S26 from `docs/providers/specification.yaml`.
The record answers the four facts with `file:line` citations.
The record lists each command and its result.
The record lists every difference between S26 and the code.
The record states each point that the code and the commands do not show.

## S26 quote

Quoted from the record: `docs/providers/specification.yaml:109-121` holds this text.

```
  - id: S26
    title: Authentication selection
    statement: The --auth option selects api or subscription, with api as the default value.
    implements: [R17, R18]
    command: >-
      rulemut agent generate <request.json> --provider <name> [--auth api|subscription] [--model <id>]
      [--timeout-seconds <n>] [--allow-external-send] --out <proposals.json>
    rejected_before_any_start:
      - An --auth value other than api or subscription.
      - --auth with the command provider.
      - --auth subscription with gemini.
      - --auth subscription with --endpoint, --api-key-env, or --provider-cmd.
    default_timeout_seconds: {api: 300, subscription: 300, command: 60}
```

Measured: `nl -ba docs/providers/specification.yaml` printed those thirteen lines at 109 through 121.
Quoted from the record: line 111 is the S26 statement.
Quoted from the record: lines 113 through 115 hold the listed command.
Quoted from the record: lines 116 through 120 hold the four rejected cases.
Quoted from the record: line 121 holds the default timeout map.
Quoted from the record: `docs/providers/requirements.yaml:114-117` holds R17.
Quoted from the record: `docs/providers/requirements.yaml:119-122` holds R18.

## Overview

Quoted from the record: S26 states that `--auth` selects `api` or `subscription`.
Quoted from the record: S26 states that `api` is the default value.
Read in the code: `src/agent/provider.rs:239-240` treats a missing `--auth` and `--auth api` as the API path.
Read in the code: `src/agent/provider.rs:241-243` treats `--auth subscription` as the vendor path.
Measured: a grok loopback run with no `--auth` wrote proposals and sent one loopback request.
Measured: a grok loopback run with `--auth api` wrote proposals and sent one loopback request.
Measured: a grok run with `--auth subscription` started the grok double and wrote proposals.
Measured: each of the four S26 reject cases exited 2.
Measured: those reject runs left the vendor log empty.
Measured: those reject runs left the loopback request list empty.
Measured: those reject runs did not create the command start file.
Measured: an API loopback run passed `--max-time` `300` to curl.
Measured: a hanging grok double timed out after 300 seconds.
Measured: a hanging command double timed out after 60 seconds.

## Key concepts

Quoted from the record: S26 names two `--auth` values, `api` and `subscription`.
Quoted from the record: S26 names `api` as the default value.
Read in the code: `src/agent/provider.rs:160` stores the `--auth` value in `auth`.
Read in the code: `src/agent/provider.rs:132` stores the vendor choice in `subscription`.
Read in the code: `src/agent/provider.rs:240` sets `subscription` to `None` for the API path.
Read in the code: `src/agent/provider.rs:68-98` gives a vendor to OpenAI, Anthropic, and Grok.
Read in the code: `src/agent/provider.rs:97` gives no vendor to Gemini or Command.
Quoted from the record: S26 lists four cases that Rulemut must reject before any start.
Quoted from the record: S26 lists default timeouts 300, 300, and 60.
Read in the code: `src/agent/provider.rs:212-221` sets the timeout from `--timeout-seconds` or from those defaults.

## How it works

Read in the code: `src/main.rs:10-14` sends `agent` arguments to `agent::execute`.
Read in the code: `src/agent/mod.rs:436-437` sends `generate` arguments to `provider::generate`.
Read in the code: `src/agent/provider.rs:800` calls `parse_generate_args` first.
Read in the code: `src/agent/provider.rs:198-200` stores `--auth` with `set_once`.
Read in the code: `src/agent/provider.rs:236-237` rejects any `--auth` value with `--provider command`.
Read in the code: `src/agent/provider.rs:239-244` accepts `api` and `subscription` and rejects every other value.
Read in the code: `src/agent/provider.rs:246-247` rejects `--auth subscription` with `--endpoint` or `--api-key-env`.
Read in the code: `src/agent/provider.rs:233-234` rejects `--provider-cmd` for every provider other than `command`.
Read in the code: `src/agent/provider.rs:809` reads the request file after parse succeeds.
Read in the code: `src/agent/provider.rs:812-817` starts the command provider after that read.
Read in the code: `src/agent/provider.rs:818-831` starts the subscription path after that read.
Read in the code: `src/agent/provider.rs:832-849` starts the API path after that read.
Inferred: a parse reject occurs before any command start, vendor start, or HTTP send.

### Point 1. Auth selection and the default value

Quoted from the record: S26 states that `--auth` selects `api` or `subscription`.
Quoted from the record: S26 states that `api` is the default value when the option is absent.

Read in the code: `src/agent/provider.rs:239-240` holds this match arm.

```
        None | Some("api") => None,
```

Read in the code: that arm sets `subscription` to `None`.
Read in the code: `src/agent/provider.rs:241-243` holds this match arm.

```
        Some("subscription") => Some(provider.vendor().ok_or(
            "this provider has no subscription run; use --auth api, or select gpt, claude, or grok",
        )?),
```

Read in the code: `src/agent/provider.rs:832` takes the API path when `subscription` is `None`.
Read in the code: `src/agent/provider.rs:818` takes the subscription path when `subscription` holds a vendor.

Measured: `rulemut agent generate` with `--provider grok` and a loopback `--endpoint` exited 0.
Measured: that run used no `--auth` option.
Measured: that run sent one loopback request.
Measured: that run started no grok double.
Measured: that run wrote `default-api.json`.
Measured: the same grok loopback run with `--auth api` exited 0.
Measured: that `--auth api` run sent one loopback request.
Measured: that `--auth api` run started no grok double.
Measured: a gpt loopback run with no `--auth` exited 0 and sent one loopback request.
Measured: a gpt loopback run with `--auth api` exited 0 and sent one loopback request.

Measured: `--provider grok --auth subscription --allow-external-send` exited 0.
Measured: that run started the grok double.
Measured: that run sent no loopback request.
Measured: `--provider gpt --auth subscription --allow-external-send` exited 0.
Measured: that gpt run started the codex double.
Measured: `--provider openai --auth subscription --allow-external-send` exited 0.
Measured: `--provider claude --auth subscription --allow-external-send` exited 0.
Measured: that claude run started the claude double.
Measured: `--provider anthropic --auth subscription --allow-external-send` exited 0.
Measured: `tests/agent_providers.rs:534-548` ran grok with and without `--auth api`.
Measured: that test passed.

Inferred: a missing `--auth` selects the same API path as `--auth api`.
Read in the code: `src/agent/provider.rs:239-240` uses one arm for both cases.
Measured: the loopback runs for both cases exited 0.

### Point 2. Generate command form

Quoted from the record: S26 lists this command form.

```
rulemut agent generate <request.json> --provider <name> [--auth api|subscription] [--model <id>]
[--timeout-seconds <n>] [--allow-external-send] --out <proposals.json>
```

Read in the code: `src/agent/provider.rs:148-151` requires the request path as the first argument.
Read in the code: `src/agent/provider.rs:174-176` reads `--provider`.
Read in the code: `src/agent/provider.rs:198-200` reads `--auth`.
Read in the code: `src/agent/provider.rs:182-184` reads `--model`.
Read in the code: `src/agent/provider.rs:202-204` reads `--timeout-seconds`.
Read in the code: `src/agent/provider.rs:167-172` reads `--allow-external-send`.
Read in the code: `src/agent/provider.rs:178-180` reads `--out`.
Read in the code: `src/agent/provider.rs:210` requires `--provider`.
Read in the code: `src/agent/provider.rs:211` requires `--out`.

Measured: the listed flags with a missing request file passed parse.
Measured: that command then exited 2 with stderr `No such file or directory (os error 2)`.
Measured: `rulemut agent generate` with the request path first, `--provider grok`, and `--out` exited 2.
Measured: that command used the default grok endpoint.
Measured: that command printed `non-loopback endpoint requires --allow-external-send`.
Measured: that command started no double and sent no loopback request.
Measured: a command that placed `--provider` before the request path exited 2.
Measured: that command printed `missing request path`.
Measured: a loopback command that placed `--out` before `--provider` exited 0.

Inferred: the listed flags match parser flags.
Measured: the listed order is one accepted order.
Inferred: the listed form omits other accepted options.
This record lists those form differences later.

### Point 3. Rejected cases before any start or send

Quoted from the record: S26 lists four cases under `rejected_before_any_start`.
Read in the code: `src/agent/provider.rs:800` parses arguments before any later generate step.
Measured: each reject command below used a real request file.
Measured: each reject command placed vendor doubles first on `PATH`.
Measured: each reject command used a loopback server or a command start file.
Measured: each reject command used sentinel key values.

#### Case 1. An `--auth` value other than api or subscription

Quoted from the record: S26 rejects an `--auth` value other than `api` or `subscription`.
Read in the code: `src/agent/provider.rs:244` holds this line.

```
        Some(_) => return Err("invalid --auth value; use api or subscription".into()),
```

Measured: `--provider gpt --auth oauth --endpoint <loopback>` exited 2.
Measured: that command printed `invalid --auth value; use api or subscription`.
Measured: that command started no double.
Measured: that command sent no loopback request.
Measured: `--auth API` gave the same error, exit, and empty start logs.
Measured: `--auth` with an empty value gave the same error, exit, and empty start logs.
Measured: `tests/agent_providers.rs:500` rejects `--auth oauth`.
Measured: that test passed.

#### Case 2. `--auth` with the command provider

Quoted from the record: S26 rejects `--auth` with the command provider.
Read in the code: `src/agent/provider.rs:236-237` holds these lines.

```
    if auth.is_some() && provider == ProviderKind::Command {
        return Err("--auth is not valid with --provider command".into());
    }
```

Measured: `--provider command --auth api` with a `touch` command exited 2.
Measured: that command printed `--auth is not valid with --provider command`.
Measured: that command did not create the start file.
Measured: `--provider command --auth subscription` gave the same error and no start file.
Measured: `tests/agent_providers.rs:501-505` rejects both command `--auth` values.
Measured: that test passed.
Measured: `--provider command` with no `--auth` and a local command double exited 0.

#### Case 3. `--auth subscription` with gemini

Quoted from the record: S26 rejects `--auth subscription` with gemini.
Read in the code: `src/agent/provider.rs:97` gives no vendor to Gemini.
Read in the code: `src/agent/provider.rs:241-243` then returns the no-subscription error.

Measured: `--provider gemini --auth subscription --allow-external-send` exited 2.
Measured: that command printed this stderr line.

```
this provider has no subscription run; use --auth api, or select gpt, claude, or grok
```

Measured: that command started no double.
Measured: that command sent no loopback request.
Measured: `tests/agent_providers.rs:506` rejects gemini subscription.
Measured: that test passed.
Measured: `--provider gemini --auth api` with a missing request file passed parse.
Measured: that parse command then exited 2 on the missing file.

#### Case 4. `--auth subscription` with `--endpoint`, `--api-key-env`, or `--provider-cmd`

Quoted from the record: S26 rejects `--auth subscription` with `--endpoint`, `--api-key-env`, or `--provider-cmd`.
Read in the code: `src/agent/provider.rs:246-247` holds these lines.

```
    if subscription.is_some() && (endpoint.is_some() || api_key_env.is_some()) {
        return Err("--auth subscription does not accept --endpoint or --api-key-env".into());
    }
```

Read in the code: `src/agent/provider.rs:233-234` holds these lines.

```
    } else if provider_cmd.is_some() {
        return Err("--provider-cmd is only valid for --provider command".into());
    }
```

Measured: `--provider gpt --auth subscription --endpoint <loopback>` exited 2.
Measured: that command printed `--auth subscription does not accept --endpoint or --api-key-env`.
Measured: that command started no double and sent no loopback request.
Measured: `--provider gpt --auth subscription --api-key-env OPENAI_API_KEY` exited 2.
Measured: that command printed the same subscription option error.
Measured: that command started no double.
Measured: `--provider gpt --auth subscription --provider-cmd` with a `touch` command exited 2.
Measured: that command printed `--provider-cmd is only valid for --provider command`.
Measured: that command did not create the start file.
Measured: `tests/agent_providers.rs:507-518` rejects those three subscription combinations.
Measured: that test passed.
Measured: `tests/agent_providers.rs:528-530` asserts an empty double log, no loopback request, and no start file.
Measured: that test passed.

Measured: each of the four S26 cases is rejected before any start or send.
Measured: the `--provider-cmd` reject uses a different error text.
This record lists that text difference later.

### Point 4. Default timeout values

Quoted from the record: S26 lists `default_timeout_seconds: {api: 300, subscription: 300, command: 60}`.
Read in the code: `src/agent/provider.rs:212-221` holds these lines.

```
    let timeout_seconds = match timeout_raw {
        Some(raw) => {
            let n: u64 = raw.parse().map_err(|_| "invalid --timeout-seconds")?;
            if n == 0 {
                return Err("--timeout-seconds must be greater than 0".into());
            }
            n
        }
        None if provider == ProviderKind::Command => 60,
        None => 300,
    };
```

Read in the code: the API path and the subscription path both use the `None => 300` arm.
Read in the code: `src/agent/provider.rs:486` and `src/agent/provider.rs:495-496` pass that value to curl as `--max-time`.
Read in the code: `src/agent/provider.rs:586` uses that value as the process deadline.
Read in the code: `src/agent/provider.rs:619` passes that value to the command provider.
Read in the code: `src/agent/provider.rs:663` passes that value to the vendor process.

Measured: a grok loopback run with no `--timeout-seconds` passed `--max-time` `300` to curl.
Measured: the same run with `--auth api` also passed `--max-time` `300`.
Measured: a grok subscription run with a hanging double and no `--timeout-seconds` exited 2.
Measured: that run printed `grok timed out after 300s; increase --timeout-seconds`.
Measured: that run elapsed 300.02 seconds.
Measured: a command run with `sleep 90` and no `--timeout-seconds` exited 2.
Measured: that run printed `provider command timed out after 60s; increase --timeout-seconds`.
Measured: that run elapsed 60.01 seconds.
Measured: `tests/agent_providers.rs:551-578` checks that the API curl arguments contain `300`.
Measured: that test passed.
Quoted from the record: `README.md:86` states the same three default timeout values.

## Where things are

| Item | Location |
| --- | --- |
| S26 text | `docs/providers/specification.yaml:109-121` |
| R17 text | `docs/providers/requirements.yaml:114-117` |
| R18 text | `docs/providers/requirements.yaml:119-122` |
| CLI dispatch | `src/main.rs:10-14` |
| Generate dispatch | `src/agent/mod.rs:436-437` |
| `--auth` parse | `src/agent/provider.rs:198-200` |
| Command `--auth` reject | `src/agent/provider.rs:236-237` |
| Auth value match | `src/agent/provider.rs:239-244` |
| Subscription option reject | `src/agent/provider.rs:246-247` |
| `--provider-cmd` reject | `src/agent/provider.rs:233-234` |
| Default timeout | `src/agent/provider.rs:212-221` |
| Generate entry | `src/agent/provider.rs:799-850` |
| Auth reject test | `tests/agent_providers.rs:488-531` |
| Default api test | `tests/agent_providers.rs:534-548` |
| API timeout test | `tests/agent_providers.rs:551-578` |
| README timeout text | `README.md:86` |

## Differences

Inferred: the `--auth` values in S26 match the parser.
Inferred: the default `api` value in S26 matches the parser.
Measured: the four reject cases in S26 match the measured rejects.
Measured: the three default timeout values in S26 match the code and the measurements.

Quoted from the record: S26 lists a generate command that omits `--endpoint`.
Read in the code: `src/agent/provider.rs:186-188` accepts `--endpoint`.
Measured: a loopback API run used `--endpoint` and exited 0.
Quoted from the record: `docs/providers/specification.yaml:106` lists `--endpoint` under S25.
Inferred: the S26 command form omits an option that the parser accepts.

Quoted from the record: S26 lists a generate command that omits `--api-key-env`.
Read in the code: `src/agent/provider.rs:190-192` accepts `--api-key-env`.
Measured: a loopback API run used `--api-key-env S26_KEY` and exited 0.
Quoted from the record: `docs/providers/specification.yaml:106` lists `--api-key-env` under S25.
Inferred: the S26 command form omits an option that the parser accepts.

Quoted from the record: S26 lists a generate command that omits `--provider-cmd`.
Read in the code: `src/agent/provider.rs:194-196` accepts `--provider-cmd`.
Read in the code: `src/agent/provider.rs:225-228` requires `--provider-cmd` for `--provider command`.
Measured: `--provider command` with no `--provider-cmd` exited 2.
Measured: that command printed `require --provider-cmd for command provider`.
Quoted from the record: S26 still lists a command timeout of 60.
Inferred: the S26 command form omits the option that the command provider requires.

Quoted from the record: S26 places `--out` after the optional flags.
Measured: a loopback run with `--out` before `--provider` exited 0.
Inferred: the parser accepts an option order that the S26 command form omits.

Quoted from the record: S26 lists `--auth subscription` with `--provider-cmd` as a reject case.
Measured: the code rejects that case.
Measured: the error text is `--provider-cmd is only valid for --provider command`.
Read in the code: `src/agent/provider.rs:233-234` runs before the subscription match.
Quoted from the record: S26 does not name that error text.
Measured: the reject still occurs before any start.

Quoted from the record: `docs/providers/evidence.md:81` records S26 as `Default timeout of 300 seconds`.
Quoted from the record: that same evidence row records 300 seconds for API and subscription runs, and 60 seconds for command.
Quoted from the record: current S26 lists all three values on line 121.
Inferred: the evidence row and the current S26 line use different specification wording.
Measured: the code matches the current S26 line.

Quoted from the record: `docs/foundation/phase2-contract.md:49` lists generate options.
Quoted from the record: that list omits `--auth`.
Read in the code: `src/agent/provider.rs:198-200` accepts `--auth`.

Quoted from the record: `README.md:49` marks the Claude subscription CLI as `Not released`.
Quoted from the record: `README.md:78` states that the Claude subscription path stays unreleased while `OD-01` is open.
Measured: `--provider claude --auth subscription` started the claude double and exited 0.
Quoted from the record: S26 does not state that Claude hold.
Measured: the parser still accepts the Claude subscription selection.

Quoted from the record: S26 does not state the reject error texts.
Read in the code: those texts sit in `src/agent/provider.rs:234`, `src/agent/provider.rs:237`, `src/agent/provider.rs:242`, `src/agent/provider.rs:244`, and `src/agent/provider.rs:247`.

## Commands and results

Measured: the default Cargo on this machine was 1.83.0.
Measured: that Cargo failed to parse `getrandom-0.4.4`.
Measured: the package requires `edition2024`.
Measured: the investigation installed the stable toolchain.
Measured: the stable Cargo was 1.101.0.
Measured: the commands below used `./target/debug/rulemut` from commit `d4790e8`.
Measured: each successful generate used a prepared TypeScript request.
Measured: each API run used a local loopback server.
Measured: each subscription run used a local vendor double.
Measured: each command run used a local command double.
Measured: each key value was a sentinel value.
No command started a login.
No command contacted a real provider.
No command made a paid call.

### Build

Command:

```
cargo build --locked
```

Measured: exit 101.
Measured: the error named `getrandom-0.4.4` and `edition2024`.

Command:

```
rustup run stable cargo build --locked
```

Measured: exit 0.
Measured: the last line was `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 11.04s`.

### Point 1 commands

Command form:

```
./target/debug/rulemut agent generate <request.json> --provider grok --endpoint <loopback> --out default-api.json
```

Measured: stdout held proposals JSON with `schema_version` 1.
Measured: stderr was empty.
Measured: exit 0.
Measured: loopback requests 1.
Measured: vendor log empty.

Command form:

```
./target/debug/rulemut agent generate <request.json> --provider grok --auth api --endpoint <loopback> --out explicit-api.json
```

Measured: stdout held proposals JSON with `schema_version` 1.
Measured: stderr was empty.
Measured: exit 0.
Measured: loopback requests 1.
Measured: vendor log empty.

Command form:

```
./target/debug/rulemut agent generate <request.json> --provider grok --auth subscription --allow-external-send --out sub.json
```

Measured: stdout held proposals JSON with `schema_version` 1.
Measured: stderr was empty.
Measured: exit 0.
Measured: loopback requests 0.
Measured: vendor log held one grok generate start.

Measured: the same subscription success occurred for `gpt`, `openai`, `claude`, and `anthropic`.
Measured: those runs started the matching vendor double.

### Point 2 commands

Command:

```
./target/debug/rulemut agent generate /tmp/s26-measure/missing.json --provider grok --auth api --model grok-4.7 --timeout-seconds 300 --allow-external-send --out listed.json
```

Measured: stdout empty.
Measured: stderr `No such file or directory (os error 2)`.
Measured: exit 2.

Command:

```
./target/debug/rulemut agent generate <request.json> --provider grok --out listed-default.json
```

Measured: stdout empty.
Measured: stderr `non-loopback endpoint requires --allow-external-send`.
Measured: exit 2.
Measured: loopback requests 0.
Measured: vendor log empty.

Command:

```
./target/debug/rulemut agent generate --provider grok <request.json> --out order.json
```

Measured: stdout empty.
Measured: stderr `missing request path`.
Measured: exit 2.

Command:

```
./target/debug/rulemut agent generate <request.json> --out out-first.json --provider grok --endpoint <loopback>
```

Measured: stdout held proposals JSON.
Measured: stderr empty.
Measured: exit 0.

### Point 3 commands

Measured: each command below used `./target/debug/rulemut agent generate <request.json>` plus the listed options.
Measured: each command exited 2.
Measured: each command wrote empty stdout.
Measured: each command started no vendor double.
Measured: each command sent no loopback request.
Measured: each command-provider reject created no start file.

| Case | Options | Stderr |
| --- | --- | --- |
| Other `--auth` value | `--provider gpt --auth oauth --endpoint <loopback>` | `invalid --auth value; use api or subscription` |
| Other `--auth` value | `--provider gpt --auth API --endpoint <loopback>` | `invalid --auth value; use api or subscription` |
| Command and `--auth api` | `--provider command --auth api --provider-cmd <touch>` | `--auth is not valid with --provider command` |
| Command and `--auth subscription` | `--provider command --auth subscription --provider-cmd <touch>` | `--auth is not valid with --provider command` |
| Gemini subscription | `--provider gemini --auth subscription --allow-external-send` | `this provider has no subscription run; use --auth api, or select gpt, claude, or grok` |
| Subscription and `--endpoint` | `--provider gpt --auth subscription --allow-external-send --endpoint <loopback>` | `--auth subscription does not accept --endpoint or --api-key-env` |
| Subscription and `--api-key-env` | `--provider gpt --auth subscription --allow-external-send --api-key-env OPENAI_API_KEY` | `--auth subscription does not accept --endpoint or --api-key-env` |
| Subscription and `--provider-cmd` | `--provider gpt --auth subscription --allow-external-send --provider-cmd <touch>` | `--provider-cmd is only valid for --provider command` |

### Point 4 commands

Measured: a grok loopback run with no `--timeout-seconds` wrote this curl argument pair.

```
--max-time
300
```

Measured: a hanging grok subscription run with no `--timeout-seconds` gave this result.

Measured: stdout empty.
Measured: stderr `grok timed out after 300s; increase --timeout-seconds`.
Measured: exit 2.
Measured: elapsed seconds 300.02.

Measured: a command run with `sleep 90` and no `--timeout-seconds` gave this result.

Measured: stdout empty.
Measured: stderr `provider command timed out after 60s; increase --timeout-seconds`.
Measured: exit 2.
Measured: elapsed seconds 60.01.

### Tests

Command:

```
rustup run stable cargo test --locked --test agent_providers auth_options_reject_incompatible_values_before_any_start -- --test-threads=1 --nocapture
```

Measured: `test auth_options_reject_incompatible_values_before_any_start ... ok`
Measured: exit 0.

Command:

```
rustup run stable cargo test --locked --test agent_providers auth_options_accept_api_as_the_default_value -- --test-threads=1 --nocapture
```

Measured: `test auth_options_accept_api_as_the_default_value ... ok`
Measured: exit 0.

Command:

```
rustup run stable cargo test --locked --test agent_providers api_provider_uses_the_specified_default_timeout -- --test-threads=1 --nocapture
```

Measured: `test api_provider_uses_the_specified_default_timeout ... ok`
Measured: exit 0.

## What the record does not show

The record does not show a completed API generate against a live vendor.
The record does not show a completed subscription generate with a real vendor CLI.
The record does not show a login.
The record does not show every possible rejected `--auth` string.
Measured: the investigation ran the match arm and three rejected strings.
The record does not show macOS behavior.
Measured: the commands ran on Linux.
The record does not show the result of the full `cargo test --locked` suite.
Measured: the investigation ran the named tests only.
The record does not show a default subscription timeout for `codex` or `claude`.
Measured: the 300 second hang used the grok double.
Read in the code: `src/agent/provider.rs:221` uses one `None => 300` arm for every non-command provider.
The record does not show a live default endpoint send.
Measured: the default grok endpoint run stopped at the consent check.
