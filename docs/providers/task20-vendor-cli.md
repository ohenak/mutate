# TASK-20 vendor CLI argument check

Document mode: Reference.

This file records the TASK-20 vendor CLI argument check.
The check used help, version, and status commands.
No model prompt was sent.
No login started.
This record stores no credential, email, or account name.
This record claims no product benefit.

Each command result below is a measured result from the attached TASK-20 checks.
The date of those checks is 24 December 2026, about 09:10 PT.

## Why TASK-20 was open

TASK-20 was open because `docs/providers/evidence.md` said the vendor CLIs were not installed on the earlier test machine.
The Vendor arguments section of that file contains that statement.

TASK-20 asks this question: Do the vendor CLIs accept the S28 arguments, print the S31 status forms, and keep their login?

The method is to run the version, help, and status commands.
The method sends no prompt.

## Claude

`claude --version` printed `2.1.357 (Claude Code)`.

`claude --help` lists these S28 argument names:

- `-p, --print`
- `--output-format` with choice `json`
- `--tools` with `""` for none
- `--strict-mcp-config`
- `--safe-mode`
- `--no-session-persistence`
- `--system-prompt`

All of these S28 names are present in Claude Code 2.1.357 help.

`claude auth --help` lists the command `status`.
`claude auth status` exited 0.
The output is JSON and contains the key `authMethod`.
The value of `authMethod` is `claude.ai`.
S31 accepts exit 0 and `authMethod` equal to `claude.ai` or `oauth_token`.
The measured value matches `claude.ai`.

## Codex on Kane's Mac

The Homebrew cask path is `/opt/homebrew/Caskroom/codex/0.179.0/bin/codex`.
The Codex install on Kane's Mac, cask 0.179.0, did not return from `--version` or `--help`.
The process stayed in `_dyld_start`.
After 25 seconds the process stack was still `_dyld_start`.
The binary has the extended attribute `com.apple.quarantine`.
The quarantine attribute was not removed.
This Mac install did not confirm the S28 arguments.

## Codex on Linux

Codex CLI 0.180.0 on Linux listed the S28 exec arguments.
`codex --version` printed `codex-cli 0.180.0`.

`codex exec --help` lists these S28 argument names:

- `exec`
- `--sandbox` with value `read-only`
- `--ephemeral`
- `--skip-git-repo-check`
- `--ignore-user-config`
- `--ignore-rules`
- `-o, --output-last-message`

The same help says that if the prompt is not provided, or if `-` is used, instructions are read from stdin.
The S28 argument `-` is present in that help text.

`codex login --help` lists the command `status`.
`codex login status` exited 1 with `Not logged in`.
The accepted text `Logged in using ChatGPT` was not observed.
This Linux install is not logged in.
The Codex logged-in status form is unconfirmed.

## Grok

`grok` was not found on the Mac PATH.
`grok --version` printed `grok 1.0.116 (d45bc0d81417)`.

Help lists these S28 argument names:

- `--prompt-file`
- `--output-format` with value `json`
- `--verbatim`
- `--no-memory`
- `--no-subagents`
- `--disable-web-search`
- `--max-turns`
- `--sandbox <PROFILE>`
- `--deny`

Help does not list `--no-auto-update`.
`grok --no-auto-update --version` exited 0 and printed the version.
`grok --definitely-not-a-flag --version` exited 2 with `unexpected argument`.
Grok 1.0.116 accepts `--no-auto-update` even though help does not list it.

`grok --sandbox strict --version` exited 0.
`grok --sandbox definitely-not-a-profile --version` also exited 0.
`--sandbox strict` was not validated as a profile name.

Grok help lists no status command.
The help commands include `login`.
No Grok login was started.

## S28 comparison

Claude S28 arguments: `-p`, `--output-format json`, `--tools ""`, `--strict-mcp-config`, `--safe-mode`, `--no-session-persistence`, and `--system-prompt`.
All of these names are present in Claude Code 2.1.357 help.

Codex S28 arguments: `exec`, `--sandbox read-only`, `--ephemeral`, `--skip-git-repo-check`, `--ignore-user-config`, `--ignore-rules`, `--output-last-message`, and `-`.
All of these are present in Codex CLI 0.180.0 help.
The Mac cask 0.179.0 did not start.

Grok S28 arguments: `--prompt-file`, `--output-format json`, `--no-auto-update`, `--verbatim`, `--no-memory`, `--no-subagents`, `--disable-web-search`, `--max-turns 1`, `--sandbox strict`, and `--deny`.
The listed names are present, except `--no-auto-update`.
`--no-auto-update` is absent from help and accepted by `--version`.
The profile `strict` was not validated.

## TASK-20 status

TASK-20 stays open.
The Codex logged-in status form is unconfirmed.
A required S31 Codex subscription status form is still unconfirmed.
`--sandbox strict` was not validated as a Grok profile name.

## Open conditions

DOD-11 stays open.
No paid live call ran.
OD-01 stays open for the Claude subscription path.

## What this record does not answer

This record does not show the Codex text `Logged in using ChatGPT`.
This record does not show that Grok validates the profile name `strict`.
This record does not close DOD-11.
This record does not release the Claude subscription path.

## Remaining work

- Unblocked private work done here: TASK-20 record.
- Blocked: merge of pull requests 2, 3, and 4.
- Blocked: package publication.
- Blocked: DOD-11, because a live provider call needs account-owner consent and can spend money.
- Blocked: release of the Claude subscription path, while OD-01 is open.
- Later, not this release: pricing, hosting, first customers, and the paid AaaS.
- Not required: rerun of the other five pilots after the boundary change. Only Compress COMP-01 uses operator boundary among the kept pilot rule files.
