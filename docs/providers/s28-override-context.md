# S28 override context

Document mode: Reference.

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not change CLI signatures.
This record does not add the missing vendor arguments.
This record claims no product benefit.

## Earlier decision

`docs/providers/decisions.tsv` on `cursor/rulemut-cli-providers-1a1c` records this decision:
"Use documented vendor flags and skip unverified flags".
The reason is: "Vendor CLIs are not installed on this machine".
The evidence is `TASK-20`.
The result is `INCONCLUSIVE`.

## Evidence differences

`docs/providers/evidence.md`, in Differences from the specification, records these S28 rows.

The first S28 row names coordinator override 2:
S28 extra isolation flags for Codex, Claude, and Grok: Rulemut passes only the documented flags from coordinator override 2. Reason: vendor CLIs are not installed, and extra flags are unverified.

The second S28 row names coordinator override 2 and the Codex keyring limit:
S28 `--ignore-user-config` and `--ignore-rules` for Codex: both arguments are absent. Reason: coordinator override 2, and a keyring login can fail with `--ignore-user-config`.

## Approved S28 gap record

The approved S28 gap record is `docs/providers/s28-argument-gap.md` on `cursor/s28-argument-gap-589c` at `51c20bf01164081d7e39a66db6100ed74784db58`.
That record lists the missing arguments.
That record does not name coordinator override 2.

## Later TASK-20 check

`docs/providers/task20-vendor-cli.md` on draft pull request 6 at `bf7e09c` records installed CLI help.

Claude Code 2.1.357 help lists these missing S28 argument names:
`--tools` with `""` for none, `--strict-mcp-config`, `--safe-mode`, `--no-session-persistence`, and `--system-prompt`.

Codex CLI 0.180.0 on Linux lists these missing S28 argument names:
`--ignore-user-config` and `--ignore-rules`.
The Mac Codex cask 0.179.0 did not start.

Grok 1.0.116 help lists these missing S28 argument names:
`--verbatim`, `--no-memory`, `--no-subagents`, `--disable-web-search`, `--max-turns`, `--sandbox <PROFILE>`, and `--deny`.

Grok help does not list `--no-auto-update`.
`--no-auto-update` was accepted.
`--sandbox strict` was not validated as a profile name.

The later check shows that most missing S28 argument names exist in installed vendor CLI help.
The later check does not authorize adding the missing arguments.
The Codex keyring limit for `--ignore-user-config` stays recorded.

## Open items

This record does not add the missing vendor arguments.
This record does not change CLI signatures.
`TASK-20` stays open because the Codex logged-in status form is unconfirmed.
`DOD-11` stays open.
`OD-01` stays open for the Claude subscription path.
This record claims no product benefit.
