# S28 argument gap

Document mode: Reference.

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not change CLI signatures.
This record claims no product benefit.

The checked branch is `cursor/rulemut-cli-providers-1a1c`.
The checked commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.

## Specification arguments

`docs/providers/specification.yaml` S28 lists these subscription arguments.

Codex (`docs/providers/specification.yaml:138`):

- `exec`
- `--sandbox`
- `read-only`
- `--ephemeral`
- `--skip-git-repo-check`
- `--ignore-user-config`
- `--ignore-rules`
- `--output-last-message`
- `<answer-file>`
- `"-"`

Claude (`docs/providers/specification.yaml:143`):

- `-p`
- `<fixed instruction>`
- `--output-format`
- `json`
- `--tools`
- `""`
- `--strict-mcp-config`
- `--safe-mode`
- `--no-session-persistence`
- `--system-prompt`
- `<system instruction>`

Grok (`docs/providers/specification.yaml:148`):

- `--prompt-file`
- `<prompt-file>`
- `--output-format`
- `json`
- `--no-auto-update`
- `--verbatim`
- `--no-memory`
- `--no-subagents`
- `--disable-web-search`
- `--max-turns`
- `1`
- `--sandbox`
- `strict`
- `--deny`
- `Bash`
- `--deny`
- `Edit`
- `--deny`
- `Write`
- `--deny`
- `Read`
- `--deny`
- `Grep`
- `--deny`
- `WebFetch`
- `--deny`
- `MCPTool`

S28 states that `TASK-20` confirms these arguments against each installed vendor CLI before implementation.

## Arguments that the code passes

`src/agent/provider.rs` starts these arguments.

Codex (`src/agent/provider.rs:707-715`, `src/agent/provider.rs:744-745`):

- `exec`
- `--sandbox`
- `read-only`
- `--ephemeral`
- `--skip-git-repo-check`
- `--output-last-message`
- `<answer-file>`
- `"-"`

Claude (`src/agent/provider.rs:719-724`):

- `-p`
- `<fixed instruction>`
- `--output-format`
- `json`

Grok (`src/agent/provider.rs:730-736`):

- `--prompt-file`
- `<prompt-file>`
- `--output-format`
- `json`
- `--no-auto-update`

The code adds `--model` only when the user gives `--model` (`src/agent/provider.rs:741-742`).
That rule matches S28.

## S28 arguments that the code does not pass

Codex:

- `--ignore-user-config`
- `--ignore-rules`

Claude:

- `--tools`
- `""`
- `--strict-mcp-config`
- `--safe-mode`
- `--no-session-persistence`
- `--system-prompt`

Grok:

- `--verbatim`
- `--no-memory`
- `--no-subagents`
- `--disable-web-search`
- `--max-turns`
- `1`
- `--sandbox`
- `strict`
- `--deny`
- `Bash`
- `--deny`
- `Edit`
- `--deny`
- `Write`
- `--deny`
- `Read`
- `--deny`
- `Grep`
- `--deny`
- `WebFetch`
- `--deny`
- `MCPTool`

## README

`README.md` says that Codex loads the user Codex configuration (`README.md:93`).
That sentence matches the missing `--ignore-user-config`.

`README.md` says that Grok can use tools (`README.md:96`).
`README.md` says that Grok saves each run in its local session history (`README.md:96`).
Those sentences match the missing Grok isolation arguments.

## Open items

This record does not add the missing vendor arguments.
`TASK-20` stays open (`docs/providers/evidence.md:61`).
`TASK-21` depends on `TASK-20` (`docs/providers/plan.yaml:96`).
`DOD-11` stays open (`docs/providers/requirements.yaml:200`).
`OD-01` stays open for the Claude subscription path (`docs/providers/requirements.yaml:215`).
