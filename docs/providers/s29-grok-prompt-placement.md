# S29 Grok prompt file placement

Document mode: Reference.

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not change CLI signatures.
This record does not move the Grok prompt file.
This record claims no product benefit.

The checked branch is `cursor/rulemut-cli-providers-1a1c`.
The checked commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.

## Specification

`docs/providers/specification.yaml` S29 states:
"Each vendor CLI runs in a new empty temporary directory and receives no request content in its arguments."

The S29 checks are:
- The working directory is outside the inspected project.
- Rulemut removes the temporary directory after success, failure, or timeout.
- A timeout stops the complete process group.

## Recorded difference

`docs/providers/evidence.md` records this S29 difference.
The specification cell is "Empty working directory".
The implementation cell is "The Grok prompt file sits beside that directory".
The reason cell is "The request must stay out of the process arguments".

The Grok prompt file sits beside the empty working directory, because the request must stay out of the process arguments.

## Working directory

`src/agent/provider.rs` creates a temporary directory with `tempfile::tempdir()`.
The code creates `dir/work`.
Each vendor command uses `dir/work` as the working directory.

## Grok prompt file

The Grok prompt file is `dir/prompt.txt`.
The comment says to keep the Grok prompt file outside the empty working directory.
The prompt file is outside `work`.
The prompt file is inside the temporary directory `dir`.

Grok receives `--prompt-file` with that path.
The request text is not an argument value.

## Removal and process group

`tempfile::tempdir` removes the temporary directory when the value is dropped.
That removal includes `prompt.txt`.

`run_process` starts a new process group with `setpgid`.
After the run, including a timeout, `run_process` sends `SIGKILL` to that process group.

## Open items

This record does not move the Grok prompt file.
This record does not change isolation behavior.
`TASK-20` stays open.
`DOD-11` stays open.
`OD-01` stays open for the Claude subscription path.
This record claims no product benefit.
