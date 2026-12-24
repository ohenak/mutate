# S30 subscription billing isolation

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not change isolation behavior.
This record does not change CLI signatures.
This record claims no product benefit.

Checked branch: `cursor/rulemut-cli-providers-1a1c`.
Checked commit: `d4790e845ac1af3e0479cce38d9711decc476c31`.
Checked files: `src/agent/provider.rs` and `docs/providers/specification.yaml`.

Each fact in this record comes from those two files at that commit.
The line numbers in the source findings match the code.
This record corrects no line number.

## S30 statement

`docs/providers/specification.yaml` S30, line 166, states:
"Rulemut removes the listed API key and routing variables from the environment of each vendor CLI."

The listed removed variables are:

- openai, line 169: `OPENAI_API_KEY`, `CODEX_API_KEY`, `OPENAI_BASE_URL`
- anthropic, line 170: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `ANTHROPIC_PROFILE`, `ANTHROPIC_FEDERATION_RULE_ID`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`, `CLAUDE_CODE_USE_FOUNDRY`
- grok, line 171: `XAI_API_KEY`, `GROK_XAI_API_BASE_URL`

## removed_env lists

`src/agent/provider.rs` sets these `removed_env` lists:

- OpenAI, line 74: `OPENAI_API_KEY`, `CODEX_API_KEY`, `OPENAI_BASE_URL`
- Anthropic, lines 80 to 89: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `ANTHROPIC_PROFILE`, `ANTHROPIC_FEDERATION_RULE_ID`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`, `CLAUDE_CODE_USE_FOUNDRY`
- Grok, line 95: `XAI_API_KEY`, `GROK_XAI_API_BASE_URL`

Each list matches the S30 list for that vendor.

`run_subscription` builds the vendor command.
Before the command starts, it removes each name in `vendor.removed_env` with `cmd.env_remove`.
The loop is at lines 660 and 661.
The only `env_remove` call in `src/agent/provider.rs` is that loop.
`run_process` starts the command after that loop.

The same `run` closure starts the login status command and the vendor run command.
Both commands get the same removal.

Each listed variable is removed with `env_remove` before the vendor command starts:

| Vendor | Variable | In `removed_env` | Removed with `env_remove` before start |
| --- | --- | --- | --- |
| openai | `OPENAI_API_KEY` | Yes, line 74 | Yes, lines 660 and 661 |
| openai | `CODEX_API_KEY` | Yes, line 74 | Yes, lines 660 and 661 |
| openai | `OPENAI_BASE_URL` | Yes, line 74 | Yes, lines 660 and 661 |
| anthropic | `ANTHROPIC_API_KEY` | Yes, line 81 | Yes, lines 660 and 661 |
| anthropic | `ANTHROPIC_AUTH_TOKEN` | Yes, line 82 | Yes, lines 660 and 661 |
| anthropic | `ANTHROPIC_BASE_URL` | Yes, line 83 | Yes, lines 660 and 661 |
| anthropic | `ANTHROPIC_PROFILE` | Yes, line 84 | Yes, lines 660 and 661 |
| anthropic | `ANTHROPIC_FEDERATION_RULE_ID` | Yes, line 85 | Yes, lines 660 and 661 |
| anthropic | `CLAUDE_CODE_USE_BEDROCK` | Yes, line 86 | Yes, lines 660 and 661 |
| anthropic | `CLAUDE_CODE_USE_VERTEX` | Yes, line 87 | Yes, lines 660 and 661 |
| anthropic | `CLAUDE_CODE_USE_FOUNDRY` | Yes, line 88 | Yes, lines 660 and 661 |
| grok | `XAI_API_KEY` | Yes, line 95 | Yes, lines 660 and 661 |
| grok | `GROK_XAI_API_BASE_URL` | Yes, line 95 | Yes, lines 660 and 661 |

## CLAUDE_CODE_OAUTH_TOKEN

S30, line 172, says:
"CLAUDE_CODE_OAUTH_TOKEN is a subscription credential, so the Claude CLI receives it unchanged."

`CLAUDE_CODE_OAUTH_TOKEN` is absent from the anthropic `removed_env` list.
The code does not call `env_remove` for `CLAUDE_CODE_OAUTH_TOKEN`.

## Grok user configuration limit

S30, line 173, says:
"A per-model api_key in the Grok user configuration overrides the login, and Rulemut does not read that file."

The code does not read the Grok user configuration file.
`src/agent/provider.rs` has no read of that file.
The only file read in the subscription path is the Codex answer file, at line 764.
This record does not change that behavior.

## SECRET_ENV

`SECRET_ENV` is the redaction list.
The comment at line 111 says:
"Credentials that a vendor process can print and that Rulemut must redact."

`SECRET_ENV` contains `OPENAI_API_KEY`, `CODEX_API_KEY`, `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `XAI_API_KEY`, and `GEMINI_API_KEY`.

`run_subscription` reads the `SECRET_ENV` values at lines 643 to 646.
It uses them to redact vendor output.
It does not pass `SECRET_ENV` to `env_remove`.
The removal loop uses `vendor.removed_env`.
`SECRET_ENV` is the redaction list.
`CLAUDE_CODE_OAUTH_TOKEN` is in `SECRET_ENV` for redaction.
That presence does not remove it from the Claude CLI environment.

## Open items

`TASK-20` stays open.
`DOD-11` stays open.
`OD-01` stays open for the Claude subscription path.
`OF-01` stays open.
`OF-02` stays open.

This record claims no product benefit.
