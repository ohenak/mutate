# S24 Provider names

This record is a private investigation of specification item S24.
The base commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.
The investigation changes no code, test, or existing file.

Each claim has one label.
The labels are measured, read in the code, quoted from the record, or inferred.

## Question

The question asks six facts about `--provider` of `rulemut agent generate`.
The facts cover listed names, listed aliases, alias mapping, `--auth` values, other names, case, and the unsupported-provider error.

## Done check

The record quotes S24 from `docs/providers/specification.yaml`.
The record answers points 1 to 6 with `file:line` citations.
The record lists each command and its output.
The record states each point that the code and the commands do not show.

## S24 text

Quoted from the record: `docs/providers/specification.yaml:60-70` holds this text.

```
  - id: S24
    title: Provider names
    statement: The --provider option accepts the listed names and aliases, and Rulemut maps each alias to one provider.
    implements: [R16]
    names:
      - {provider: openai, aliases: [gpt], auth: [api, subscription]}
      - {provider: anthropic, aliases: [claude], auth: [api, subscription]}
      - {provider: grok, aliases: [], auth: [api, subscription]}
      - {provider: gemini, aliases: [], auth: [api]}
      - {provider: command, aliases: [], auth: []}
```

Measured: `nl -ba docs/providers/specification.yaml` printed those eleven lines at 60 through 70.
Line 70 is empty.
The next item starts at line 71 with `S25`.

## Overview

Read in the code: `src/main.rs:10-14` sends `agent` arguments to `agent::execute`.
Read in the code: `src/agent/mod.rs:435-437` sends `generate` arguments to `provider::generate`.
Read in the code: `src/agent/provider.rs:800` calls `parse_generate_args` first.
Read in the code: `src/agent/provider.rs:210` calls `ProviderKind::parse` on the `--provider` value.
Read in the code: `src/agent/provider.rs:23-33` accepts seven exact strings.
Those strings are `openai`, `gpt`, `anthropic`, `claude`, `grok`, `gemini`, and `command`.
Read in the code: `src/agent/provider.rs:25` maps `openai` and `gpt` to `ProviderKind::OpenAi`.
Read in the code: `src/agent/provider.rs:26` maps `anthropic` and `claude` to `ProviderKind::Anthropic`.
Read in the code: `src/agent/provider.rs:236-244` checks `--auth` after the provider parse.

Measured: each listed name and alias passed parse when the request file was absent.
The process then stopped with `No such file or directory (os error 2)` and exit 2.
Measured: `xai`, `chatgpt`, `google`, `bard`, `OpenAI`, `GPT`, and other rejected values gave the unsupported-provider error.

## Key concepts

Quoted from the record: S24 lists provider names `openai`, `anthropic`, `grok`, `gemini`, and `command`.
Quoted from the record: S24 lists alias `gpt` for `openai`.
Quoted from the record: S24 lists alias `claude` for `anthropic`.
Quoted from the record: S24 lists `auth: [api, subscription]` for `openai`, `anthropic`, and `grok`.
Quoted from the record: S24 lists `auth: [api]` for `gemini`.
Quoted from the record: S24 lists `auth: []` for `command`.
Read in the code: `src/agent/provider.rs:14-19` defines `ProviderKind` with `OpenAi`, `Anthropic`, `Grok`, `Gemini`, and `Command`.
Read in the code: `src/agent/provider.rs:239-240` treats a missing `--auth` and `--auth api` as the API path.

## How it works

Read in the code: `src/agent/provider.rs:174-176` stores the `--provider` value with `set_once`.
Read in the code: `src/agent/provider.rs:210` rejects a missing `--provider` with `require --provider`.
Read in the code: `src/agent/provider.rs:24-29` matches the stored string with no case fold and no trim.
Read in the code: `src/agent/provider.rs:30-32` returns the unsupported-provider error for every other string.
Read in the code: `src/agent/provider.rs:68-98` gives a vendor CLI to `OpenAi`, `Anthropic`, and `Grok`.
Read in the code: `src/agent/provider.rs:97` gives no vendor to `Gemini` or `Command`.
Read in the code: `src/agent/provider.rs:236-237` rejects any `--auth` value with `--provider command`.
Read in the code: `src/agent/provider.rs:241-243` rejects `--auth subscription` when `vendor()` returns `None`.
Read in the code: `src/agent/provider.rs:809` reads the request file after parse succeeds.

## Point 1. Listed names

The `--provider` option accepts `openai`, `anthropic`, `grok`, `gemini`, and `command`.

Read in the code: `src/agent/provider.rs:25-29` accepts those five names.
Measured: each of those five names, with a missing request file, passed parse.
The command for `command` also gave `--provider-cmd true`.
Each of those five commands exited 2 with stderr `No such file or directory (os error 2)`.
Measured: `tests/agent_workflow.rs:1432-1516` sent a loopback request for `openai`, `anthropic`, `grok`, and `gemini`.
That test passed.
Measured: `tests/agent_workflow.rs:842-851` ran `--provider command` with a local command.
That test passed.

## Point 2. Listed aliases

The `--provider` option accepts `gpt` and `claude`.

Read in the code: `src/agent/provider.rs:25` accepts `gpt`.
Read in the code: `src/agent/provider.rs:26` accepts `claude`.
Measured: `--provider gpt` and `--provider claude`, with a missing request file, passed parse.
Each command exited 2 with stderr `No such file or directory (os error 2)`.
Measured: `tests/agent_workflow.rs:1457-1476` sent a loopback request for `gpt` and `claude`.
That test passed.
Read in the code: `README.md:48-49` lists names `gpt`, `openai`, `claude`, and `anthropic`.

## Point 3. Alias mapping

Rulemut maps `gpt` to the OpenAI provider.
Rulemut maps `claude` to the Anthropic provider.
Each alias maps to one `ProviderKind` value.

Read in the code: `src/agent/provider.rs:25` maps `gpt` only in the `OpenAi` arm.
Read in the code: `src/agent/provider.rs:26` maps `claude` only in the `Anthropic` arm.
Read in the code: `src/agent/provider.rs:38-39` gives default model `gpt-6-luna` to `OpenAi` and `claude-sonnet-5-6` to `Anthropic`.
Read in the code: `src/agent/provider.rs:60-61` gives key variable `OPENAI_API_KEY` to `OpenAi` and `ANTHROPIC_API_KEY` to `Anthropic`.
Measured: `tests/agent_workflow.rs:1450-1462` sent `openai` and `gpt` with header `Bearer sentinel-openai` and model `gpt-6-luna`.
Measured: `tests/agent_workflow.rs:1464-1476` sent `anthropic` and `claude` with header `sentinel-anthropic` and model `claude-sonnet-5-6`.
The test `api_provider_names_send_the_specified_request` passed.
Inferred: the shared kind, key, header, and model show that `gpt` maps to the same provider as `openai`.
Inferred: the shared kind, key, header, and model show that `claude` maps to the same provider as `anthropic`.
The code stores `ProviderKind`, and it does not store the canonical name string after parse.

## Point 4. Auth values

Quoted from the record: S24 lists the auth values in `docs/providers/specification.yaml:65-69`.
This point compares those values with `--auth api` and `--auth subscription`.

### openai

Quoted from the record: S24 lists `auth: [api, subscription]` for `openai`.
Read in the code: `src/agent/provider.rs:239-240` accepts `--auth api` for `OpenAi`.
Read in the code: `src/agent/provider.rs:70-75` and `src/agent/provider.rs:241-243` accept `--auth subscription` for `OpenAi`.
Measured: `--provider openai --auth api` passed parse and then failed on the missing request file.
Measured: `--provider openai --auth subscription` passed parse and then failed on the missing request file.

### gpt

The alias `gpt` uses the same `OpenAi` kind.
Measured: `--provider gpt --auth api` passed parse and then failed on the missing request file.
Measured: `--provider gpt --auth subscription` passed parse and then failed on the missing request file.
Read in the code: `tests/agent_providers.rs:588-590` starts a subscription parse path for `gpt`.
That test expects the later consent error `--allow-external-send`.
The test passed.

### anthropic

Quoted from the record: S24 lists `auth: [api, subscription]` for `anthropic`.
Read in the code: `src/agent/provider.rs:76-89` gives a vendor to `Anthropic`.
Measured: `--provider anthropic --auth api` passed parse and then failed on the missing request file.
Measured: `--provider anthropic --auth subscription` passed parse and then failed on the missing request file.
Read in the code: `README.md:49` marks the Claude subscription CLI as `Not released`.
Read in the code: `README.md:78` states that the Claude subscription path stays unreleased while `OD-01` is open.
The parse path still accepts `--provider anthropic --auth subscription`.

### claude

The alias `claude` uses the same `Anthropic` kind.
Measured: `--provider claude --auth api` passed parse and then failed on the missing request file.
Measured: `--provider claude --auth subscription` passed parse and then failed on the missing request file.
Read in the code: `tests/agent_providers.rs:588-590` starts a subscription parse path for `claude`.
That test passed.

### grok

Quoted from the record: S24 lists `auth: [api, subscription]` for `grok`.
Read in the code: `src/agent/provider.rs:91-96` gives a vendor to `Grok`.
Measured: `--provider grok --auth api` passed parse and then failed on the missing request file.
Measured: `--provider grok --auth subscription` passed parse and then failed on the missing request file.
Measured: `tests/agent_providers.rs:534-547` ran `--provider grok` with a loopback endpoint, with and without `--auth api`.
That test passed.
Read in the code: `tests/agent_providers.rs:588-590` starts a subscription parse path for `grok`.
That test passed.

### gemini

Quoted from the record: S24 lists `auth: [api]` for `gemini`.
Read in the code: `src/agent/provider.rs:97` gives no vendor to `Gemini`.
Measured: `--provider gemini --auth api` passed parse and then failed on the missing request file.
Measured: `--provider gemini --auth subscription` failed at parse with exit 2.
The stderr text was `this provider has no subscription run; use --auth api, or select gpt, claude, or grok`.
Read in the code: `src/agent/provider.rs:241-243` holds that error text.
Read in the code: `tests/agent_providers.rs:506` rejects `gemini` with `--auth subscription`.
That test passed.
Read in the code: `README.md:51` lists Gemini subscription as `None`.

### command

Quoted from the record: S24 lists `auth: []` for `command`.
Read in the code: `src/agent/provider.rs:236-237` rejects `--auth` with `--provider command`.
Measured: `--provider command --provider-cmd true` with no `--auth` passed parse.
That command then failed on the missing request file.
Measured: `--provider command --provider-cmd true --auth api` failed at parse with exit 2.
The stderr text was `--auth is not valid with --provider command`.
Measured: `--provider command --provider-cmd true --auth subscription` failed at parse with the same text.
Read in the code: `tests/agent_providers.rs:501-505` rejects `command` with `--auth api` and with `--auth subscription`.
That test passed.

## Point 5. Other names, aliases, and case

The code accepts no other provider name or alias beyond the seven strings in `ProviderKind::parse`.
Matching is case sensitive.
Matching is exact.

Read in the code: `src/agent/provider.rs:24-32` matches only those seven strings.
Measured: `xai`, `chatgpt`, `google`, and `bard` each gave the unsupported-provider error and exit 2.
Measured: `OpenAI`, `GPT`, `Anthropic`, `Claude`, `GROK`, `Gemini`, `Command`, `OPENAI`, and `CLAUDE` each gave that error and exit 2.
Measured: the value ` openai`, with one leading space, gave that error and exit 2.
Measured: the empty `--provider` value gave `unsupported provider: ; use openai (gpt), anthropic (claude), grok, gemini, or command`.
The investigation ran a sample of other strings.
The match arms show that every other string takes the error arm.

## Point 6. Unsupported provider error

Read in the code: `src/agent/provider.rs:30-32` builds this text.

```
unsupported provider: {s}; use openai (gpt), anthropic (claude), grok, gemini, or command
```

Measured: `--provider xai` printed this stderr line and exit 2.

```
unsupported provider: xai; use openai (gpt), anthropic (claude), grok, gemini, or command
```

Read in the code: `src/main.rs:40-42` writes the error to standard error and exits with code 2.
The tests that this investigation ran do not assert this full error string.

## Commands and output

The default Cargo on this machine was 1.83.0.
That Cargo failed to parse `getrandom-0.4.4` because the package requires `edition2024`.
The investigation installed the stable toolchain `rustc 1.101.0` and built with that toolchain.
The commands below used the binary `./target/debug/rulemut` from commit `d4790e8`.
Each generate command used a missing request path `/tmp/s24-missing-request.json`.
Each generate command used `--out /tmp/s24-out.json`.
No command started a login.
No command contacted a real provider.
No command made a paid call.

### Build

Command:

```
rustup run stable cargo build --locked
```

Result: exit 0.
The last line was `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 11.92s`.

### Listed names and aliases, default auth

Command:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider openai --out /tmp/s24-out.json
```

Stdout: empty.
Stderr: `No such file or directory (os error 2)`
Exit: 2

The same stdout, stderr, and exit occurred for `--provider anthropic`, `--provider grok`, `--provider gemini`, `--provider gpt`, and `--provider claude`.

Command:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider command --provider-cmd true --out /tmp/s24-out.json
```

Stdout: empty.
Stderr: `No such file or directory (os error 2)`
Exit: 2

### `--auth api`

Command form:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider NAME --auth api --out /tmp/s24-out.json
```

For `NAME` equal to `openai`, `anthropic`, `grok`, `gemini`, `gpt`, and `claude`:
Stdout: empty.
Stderr: `No such file or directory (os error 2)`
Exit: 2

Command:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider command --provider-cmd true --auth api --out /tmp/s24-out.json
```

Stdout: empty.
Stderr: `--auth is not valid with --provider command`
Exit: 2

### `--auth subscription`

Command form:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider NAME --auth subscription --out /tmp/s24-out.json
```

For `NAME` equal to `openai`, `anthropic`, `grok`, `gpt`, and `claude`:
Stdout: empty.
Stderr: `No such file or directory (os error 2)`
Exit: 2

Command:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider gemini --auth subscription --out /tmp/s24-out.json
```

Stdout: empty.
Stderr: `this provider has no subscription run; use --auth api, or select gpt, claude, or grok`
Exit: 2

Command:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider command --provider-cmd true --auth subscription --out /tmp/s24-out.json
```

Stdout: empty.
Stderr: `--auth is not valid with --provider command`
Exit: 2

### Other names, aliases, and case

Command form:

```
./target/debug/rulemut agent generate /tmp/s24-missing-request.json --provider VALUE --out /tmp/s24-out.json
```

Each value below gave empty stdout, the stderr line shown, and exit 2.

| VALUE | Stderr |
| --- | --- |
| `xai` | `unsupported provider: xai; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `chatgpt` | `unsupported provider: chatgpt; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `google` | `unsupported provider: google; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `bard` | `unsupported provider: bard; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `OpenAI` | `unsupported provider: OpenAI; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `GPT` | `unsupported provider: GPT; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `Anthropic` | `unsupported provider: Anthropic; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `Claude` | `unsupported provider: Claude; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `GROK` | `unsupported provider: GROK; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `Gemini` | `unsupported provider: Gemini; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `Command` | `unsupported provider: Command; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `OPENAI` | `unsupported provider: OPENAI; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| `CLAUDE` | `unsupported provider: CLAUDE; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| ` openai` | `unsupported provider:  openai; use openai (gpt), anthropic (claude), grok, gemini, or command` |
| empty string | `unsupported provider: ; use openai (gpt), anthropic (claude), grok, gemini, or command` |

### Tests

Command:

```
rustup run stable cargo test --locked --test agent_workflow api_provider_names_send_the_specified_request -- --test-threads=1 --nocapture
```

Result: `test api_provider_names_send_the_specified_request ... ok`
Exit: 0

Command:

```
rustup run stable cargo test --locked --test agent_providers auth_options_reject_incompatible_values_before_any_start -- --test-threads=1 --nocapture
```

Result: `test auth_options_reject_incompatible_values_before_any_start ... ok`
Exit: 0

Command:

```
rustup run stable cargo test --locked --test agent_workflow generate_command_provider -- --test-threads=1 --nocapture
```

Result: `test generate_command_provider ... ok`
Exit: 0

Command:

```
rustup run stable cargo test --locked --test agent_workflow generate_openai_anthropic_gemini_via_loopback -- --test-threads=1 --nocapture
```

Result: `test generate_openai_anthropic_gemini_via_loopback ... ok`
Exit: 0

Command:

```
rustup run stable cargo test --locked --test agent_providers auth_options_accept_api_as_the_default_value -- --test-threads=1 --nocapture
```

Result: `test auth_options_accept_api_as_the_default_value ... ok`
Exit: 0

Command:

```
rustup run stable cargo test --locked --test agent_providers consent_is_required_before_any_start_or_send -- --test-threads=1 --nocapture
```

Result: `test consent_is_required_before_any_start_or_send ... ok`
Exit: 0

## Differences between S24 and the code

The listed names in S24 match the names that `ProviderKind::parse` accepts.
The listed aliases in S24 match the aliases that `ProviderKind::parse` accepts.
The alias mapping in S24 matches the `OpenAi` and `Anthropic` arms.
The auth lists in S24 match the `--auth` checks for each provider.
S24 does not state case rules.
The code matches names with exact case.
S24 does not state the unsupported-provider error text.
The code defines that text in `src/agent/provider.rs:30-32`.
S24 does not state the default `--auth` value.
Read in the code: `src/agent/provider.rs:239-240` treats a missing `--auth` as the API path.
Quoted from the record: `docs/providers/specification.yaml:111` states that `api` is the default `--auth` value.
That default is in S26.

`README.md:49` and `README.md:78` hold a Claude subscription release hold.
S24 still lists `subscription` for `anthropic`.
The code still accepts `--provider anthropic --auth subscription` at parse.
That README hold is a difference from S24 and from the parse path.
It is a release statement, and this record does not treat it as a parse reject.

`docs/foundation/phase2-contract.md:48` lists `--provider` values `openai`, `anthropic`, `gemini`, and `command`.
That older list omits `grok`, `gpt`, and `claude`.
The current code accepts those three strings.

## Where things are

| Item | Location |
| --- | --- |
| S24 text | `docs/providers/specification.yaml:60-70` |
| Provider parse | `src/agent/provider.rs:23-33` |
| `--provider` option | `src/agent/provider.rs:174-176` |
| `--auth` checks | `src/agent/provider.rs:236-244` |
| Vendor map | `src/agent/provider.rs:68-98` |
| Generate entry | `src/agent/provider.rs:799-810` |
| CLI dispatch | `src/main.rs:10-14`, `src/agent/mod.rs:435-437` |
| Loopback name test | `tests/agent_workflow.rs:1432-1516` |
| Auth reject test | `tests/agent_providers.rs:488-531` |
| README names | `README.md:46-52` |

## Risks

A caller that sends `OpenAI` or `GPT` receives the unsupported-provider error.
A caller that sends `--provider gemini --auth subscription` receives the no-subscription error.
A caller that sends `--auth` with `--provider command` receives the command `--auth` error.
The parse checks used a missing request file.
Those checks show parse acceptance.
They do not show a completed generate run.

## Points that the record does not show

The record does not show a completed API generate for each listed name against a live vendor.
The record does not show a completed subscription generate for `openai`, `anthropic`, or `grok` with a real vendor CLI.
The record does not show a login.
The record does not show every possible rejected string.
The record shows the match arms and a sample of rejected strings.
The record does not show that a test asserts the full unsupported-provider error text.
The tests that this investigation ran do not contain that assertion.
The record does not show macOS behavior.
The commands ran on Linux.
The record does not show the result of `cargo test --locked -- --test-threads=1` for the full suite.
The investigation ran the named tests only.
