# S34 failure and recovery

Document mode: Reference.

This record is a documentation-only investigation of specification rule S34.

The question is whether the generate command matches S34.

The done check is a file:line citation and a claim label for each required point.

The writer read the source at commit `d4790e845ac1af3e0479cce38d9711decc476c31`.

The writer ran no generate command.

The writer made no provider call.

Each claim has one label: quoted from the specification, or read in the code.

## Overview

Quoted from the specification: S34 is in `docs/providers/specification.yaml` at lines 211 to 230.

Quoted from the specification: the S34 statement is "Each failed generate command exits 2, writes no proposals file, and gives a recovery action."

Read in the code: a failed generate command returns an error string.

Read in the code: `src/main.rs` maps that error to exit code 2.

Read in the code: generate writes the proposals file only on the success path.

Mismatch: many failed generate messages give no recovery action.

## Key concepts

Quoted from the specification: S34 lists nine error conditions and nine recovery actions.

Quoted from the specification: S34 has this saved-response rule.

"When a JSON answer fails a candidate check, Rulemut writes it to <proposals.json>.rejected.json with known secrets redacted."

Quoted from the specification: the first listed rule is "Rulemut checks the output path before any send."

Quoted from the specification: the second listed rule is "Rulemut runs no login command and no automatic retry."

Read in the code: `generate` is in `src/agent/provider.rs`.

Read in the code: the proposals path is the `--out` value.

Read in the code: the rejected path is `{out}.rejected.json`.

## How it works

### S34 text

Quoted from the specification: `docs/providers/specification.yaml:211-230` contains this text:

```
  - id: S34
    title: Failure and recovery
    statement: Each failed generate command exits 2, writes no proposals file, and gives a recovery action.
    implements: [R18, R20, R25]
    errors:
      - {condition: A missing consent flag, action: Add --allow-external-send}
      - {condition: A missing or empty API key variable, action: Set the named variable}
      - {condition: A missing vendor CLI, action: Install the CLI from the documented URL}
      - {condition: A missing subscription login, action: "Run codex login, claude auth login, or grok login"}
      - {condition: A timeout, action: Increase --timeout-seconds}
      - {condition: A truncated answer, action: Use a smaller request or another model}
      - {condition: A non-zero exit or an HTTP error, action: Read the reported status and message}
      - {condition: A rejected candidate set, action: Correct the saved response and run agent import}
      - {condition: An existing output file, action: Select a new path}
    saved_response: >-
      When a JSON answer fails a candidate check, Rulemut writes it to <proposals.json>.rejected.json with
      known secrets redacted.
    rules:
      - Rulemut checks the output path before any send.
      - Rulemut runs no login command and no automatic retry.
```

### Exit code

Read in the code: `src/main.rs:10-14` sends an `agent` command to `agent::execute` and maps each error to exit code 2.

Read in the code: `src/agent/mod.rs:434-437` sends the `generate` command to `provider::generate`.

Read in the code: `src/main.rs:40-43` prints the error and exits with that code.

Read in the code: a failed generate command exits 2.

Read in the code: a successful generate command returns the saved proposals value.

Read in the code: `src/main.rs:36-38` then exits 0, because that value has no `exit_code` field.

The record does not show a failed generate path that exits with a code other than 2.

### Proposals file

Read in the code: `src/agent/provider.rs:861` writes the proposals file with `super::save`.

Read in the code: each earlier failure returns `Err` and does not call `super::save`.

Read in the code: failures before the send include argument errors and an existing output path.

Read in the code: those failures also include a bad request, a missing consent flag, and a missing API key.

Read in the code: failures after the answer arrives include an empty answer, a failed candidate check, and a failed save.

Read in the code: those failures write no proposals file on the `Err` paths that return before `super::save`.

Read in the code: `src/agent/mod.rs:103-109` creates the proposals file, then writes the text.

Read in the code: if the write fails after the create, `save_text` returns the error and does not delete the file.

Mismatch: that write-failure path can leave a proposals file after a failed generate command.

### Recovery actions

Quoted from the specification: a missing consent flag has the action "Add --allow-external-send".

Read in the code: `src/agent/provider.rs:819-823` returns "{executable} sends the request to an external service; add --allow-external-send".

Read in the code: `src/agent/provider.rs:309-310` returns "non-loopback endpoint requires --allow-external-send".

Mismatch: the HTTP message does not contain the word "add".

Mismatch: a loopback HTTP endpoint can run with no consent flag.

Quoted from the specification: a missing or empty API key variable has the action "Set the named variable".

Read in the code: `src/agent/provider.rs:342-344` returns "missing or empty API key environment variable: {name}; set this variable".

Read in the code: the default names are `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `XAI_API_KEY`, and `GEMINI_API_KEY` at `src/agent/provider.rs:58-65`.

Mismatch: the message says "set this variable" and names the variable in the same sentence.

Read in the code: a loopback HTTP endpoint can omit the default key at `src/agent/provider.rs:350-353`.

Quoted from the specification: a missing vendor CLI has the action "Install the CLI from the documented URL".

Read in the code: `src/agent/provider.rs:663-666` returns "cannot find {name}; install it from {install_url}".

Read in the code: the URLs are `https://learn.chatgpt.com/docs/codex/cli`, `https://code.claude.com/docs/en/setup`, and `https://docs.grok.com/build/overview` at `src/agent/provider.rs:73-94`.

Quoted from the specification: a missing subscription login has the action "Run codex login, claude auth login, or grok login".

Read in the code: `src/agent/provider.rs:691-695` returns "{name} shows no subscription login; run {login}".

Read in the code: the login strings are `codex login`, `claude auth login`, and `grok login` at `src/agent/provider.rs:72-93`.

Read in the code: Grok has no status command, and `signed_in` is true at `src/agent/provider.rs:688-689`.

Read in the code: a later non-zero Grok exit returns "{name} failed with status {:?}: {tail}; if you are not signed in, run {login}" at `src/agent/provider.rs:757-761`.

Mismatch: a missing Grok login is not a separate pre-run failure.

Quoted from the specification: a timeout has the action "Increase --timeout-seconds".

Read in the code: `src/agent/provider.rs:551-553` returns "{label} timed out after {seconds}s; increase --timeout-seconds".

Read in the code: HTTP uses that text at `src/agent/provider.rs:519-520`.

Read in the code: the command provider uses that text at `src/agent/provider.rs:621-623`.

Read in the code: the subscription path uses that text at `src/agent/provider.rs:667`.

Quoted from the specification: a truncated answer has the action "Use a smaller request or another model".

Read in the code: `src/agent/provider.rs:10-11` sets the text "the provider truncated the answer; use a smaller request or another --model".

Read in the code: HTTP uses that text at `src/agent/provider.rs:416-419`.

Read in the code: Grok subscription uses that text at `src/agent/provider.rs:774-775`.

Mismatch: the message says "another --model".

The record does not show a truncation check for the OpenAI subscription path.

The record does not show a truncation check for the Anthropic subscription path.

The record does not show a Gemini `finishReason` check.

Quoted from the specification: a non-zero exit or an HTTP error has the action "Read the reported status and message".

Read in the code: `src/agent/provider.rs:522-527` returns "provider HTTP request failed: {stderr}".

Read in the code: `src/agent/provider.rs:539-542` returns "provider returned HTTP {status_code}: {snippet}".

Read in the code: `src/agent/provider.rs:625-630` returns "provider command failed with status {:?}: {stderr}".

Read in the code: `src/agent/provider.rs:757-761` returns the subscription status text quoted above.

Mismatch: none of those messages contain the instruction "Read the reported status and message".

Quoted from the specification: a rejected candidate set has the action "Correct the saved response and run agent import".

Read in the code: `src/agent/provider.rs:791-793` returns "{error}; correct the saved response {path} and run rulemut agent import".

Mismatch: the message says "run rulemut agent import".

Read in the code: if the answer is not JSON, `src/agent/provider.rs:788-789` returns "{error}; run generate again or select another --model".

Mismatch: that path gives a different recovery action and writes no rejected file.

Quoted from the specification: an existing output file has the action "Select a new path".

Read in the code: `src/agent/provider.rs:802-806` returns "output file already exists: {path}; select a new --out path".

Read in the code: the check covers both `--out` and `{out}.rejected.json`.

Mismatch: the message says "select a new --out path".

### Other generate failures

Read in the code: `parse_generate_args` can fail before the output-path check.

Read in the code: those messages include "missing request path" at `src/agent/provider.rs:148-151`.

Read in the code: those messages include "require --provider" at `src/agent/provider.rs:210`.

Read in the code: those messages include "require --out" at `src/agent/provider.rs:211`.

Read in the code: `src/agent/mod.rs:187-189` can return "unsupported request version; run rulemut agent prepare again".

Read in the code: many other request and argument messages contain no recovery action.

Mismatch: S34 states that each failed generate command gives a recovery action.

### Saved response

Quoted from the specification: a JSON answer that fails a candidate check is written to `<proposals.json>.rejected.json` with known secrets redacted.

Read in the code: `src/agent/provider.rs:801` sets the rejected path with `format!("{}.rejected.json", parsed.out)`.

Read in the code: the saved file name comes from the `--out` path.

Read in the code: `src/agent/provider.rs:858-860` calls `save_rejected` when `parse_response` or `build_proposals` fails.

Read in the code: `src/agent/provider.rs:786-796` writes the fence-stripped answer only when that text parses as JSON.

Read in the code: `save_rejected` writes no file when the answer is not JSON.

Read in the code: an empty answer returns at `src/agent/provider.rs:852-856` and does not call `save_rejected`.

Read in the code: a truncated answer returns before `save_rejected`.

Read in the code: `src/agent/provider.rs:364-368` replaces a secret with `[REDACTED]`.

Read in the code: `src/agent/provider.rs:360-361` redacts an answer secret only when the secret has 8 or more characters.

Read in the code: HTTP redacts the response body at `src/agent/provider.rs:545` before text extraction.

Read in the code: the subscription path redacts `SECRET_ENV` values at `src/agent/provider.rs:643-652` and `src/agent/provider.rs:748`.

Read in the code: `SECRET_ENV` is the list at `src/agent/provider.rs:112-120`.

Read in the code: `save_rejected` does not call `scrub_secret` or `scrub_answer`.

Read in the code: the command provider returns stdout at `src/agent/provider.rs:632` with no redaction.

Mismatch: `save_rejected` does not redact known secrets.

Mismatch: a command-provider JSON answer can reach `save_rejected` with no earlier redaction.

Mismatch: a secret shorter than 8 characters stays in an HTTP or subscription answer.

### Output path before send

Quoted from the specification: "Rulemut checks the output path before any send."

Read in the code: `src/agent/provider.rs:802-807` checks the output path and the rejected path.

Read in the code: `src/agent/provider.rs:809-810` then reads and checks the request.

Read in the code: `src/agent/provider.rs:812-850` then starts the command provider, the subscription run, or the HTTP run.

Read in the code: the output-path check occurs before each of those starts.

Read in the code: HTTP consent and the API key check occur after the output-path check and before `curl` starts.

### Login command and retry

Quoted from the specification: "Rulemut runs no login command and no automatic retry."

Read in the code: `src/agent/provider.rs:675` starts `codex` with arguments `login` and `status`.

Read in the code: `src/agent/provider.rs:682` starts `claude` with arguments `auth` and `status`.

Read in the code: those starts are status checks.

Read in the code: the strings `codex login`, `claude auth login`, and `grok login` occur in error text and in the `Vendor` values.

The record does not show a start of `codex login`, `claude auth login`, or `grok login` as the recovery command.

Read in the code: `src/agent/provider.rs:588-590` waits for one process until the timeout.

Read in the code: that wait is not a second generate request.

The record does not show an automatic retry of generate or of a provider request.

## Where things are

| Item | Location |
| --- | --- |
| S34 text | `docs/providers/specification.yaml:211-230` |
| Exit mapping | `src/main.rs:10-14`, `src/main.rs:40-43` |
| Generate entry | `src/agent/mod.rs:434-437` |
| Generate body | `src/agent/provider.rs:799-861` |
| Output-path check | `src/agent/provider.rs:802-807` |
| Consent checks | `src/agent/provider.rs:309-310`, `src/agent/provider.rs:819-823` |
| API key check | `src/agent/provider.rs:333-356` |
| Timeout text | `src/agent/provider.rs:551-553` |
| Truncation text | `src/agent/provider.rs:10-11` |
| `save_rejected` | `src/agent/provider.rs:786-796` |
| Redaction | `src/agent/provider.rs:360-368` |
| File create | `src/agent/mod.rs:103-109` |
| Candidate checks | `src/agent/mod.rs:282-301` |

## Risks

Mismatch: S34 requires a recovery action on each failed generate command, and many messages have none.

Mismatch: several listed recovery texts differ from the code messages.

Mismatch: `save_rejected` does not redact secrets.

Mismatch: a failed write after file create can leave a proposals file.

The record does not show a live generate run.

The record does not show vendor CLI behavior on this machine.

This investigation did not change code.

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
