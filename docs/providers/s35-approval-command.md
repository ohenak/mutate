# S35 approval command

This record is a documentation investigation of specification rule S35.
The investigation reads the specification and the approve command code.
The investigation also ran local `prepare`, `import`, and `approve` commands.
Those local runs used files under `examples/java`. They made no provider call.

Each claim has one label.
The label is `quoted from the specification`, `read in the code`, or `measured`.

## Question

Does the current approve command match S35?

The done check is a record of each S35 point, with a `file:line` citation.
The record must also state each mismatch.
If the code does not show a point, the record must say that.

## Quoted specification

Quoted from the specification: S35 is `docs/providers/specification.yaml:232-239`.
The exact S35 text is:

```
  - id: S35
    title: Approval command
    statement: The agent approve command keeps its current interface and writes one approval record for one candidate.
    implements: [R21]
    command: rulemut agent approve <proposals.json> --id <id> --reviewer <name> --out <approval.json>
    checks:
      - The citation check follows S21.
    limit: An approval record does not authenticate the reviewer identity.
```

Quoted from the specification: the S35 statement is `docs/providers/specification.yaml:234`.
Quoted from the specification: the S35 command is `docs/providers/specification.yaml:236`.
Quoted from the specification: the S35 check is `docs/providers/specification.yaml:237-238`.
Quoted from the specification: the S35 limit is `docs/providers/specification.yaml:239`.

Quoted from the specification: S21 is `docs/providers/specification.yaml:22-31`.
The exact S21 text is:

```
  - id: S21
    title: Citation binding
    statement: A citation is valid only when its path and digest match the source reference or one request document.
    implements: [R14, R15]
    applies_to: [import, generate, approve, assemble]
    checks:
      - source_ref.path equals plan_template.module.
      - source_ref.digest equals the digest of the source field.
      - Each candidate has one or more citations.
```

Quoted from the specification: S21 applies to approve (`docs/providers/specification.yaml:26`).

## Overview

Read in the code: the current approve interface matches the S35 command.
Read in the code: one approve call writes one approval record for one candidate.
Read in the code: approve runs the S21 citation checks through `check_proposals`.
Read in the code: the approval record stores the `--reviewer` text.
Read in the code: the code does not authenticate the reviewer identity.
Read in the code: the code shows no mismatch with the S35 statement, command, check, or limit.

## Key concepts

Read in the code: `src/main.rs:10-14` sends `agent approve` to `agent::execute`.
Read in the code: `execute` handles the approve branch in `src/agent/mod.rs:434-500`.

## How it works

### Approve command interface

Quoted from the specification: the command is `rulemut agent approve <proposals.json> --id <id> --reviewer <name> --out <approval.json>`.
That command text is `docs/providers/specification.yaml:236`.

Read in the code: CLI usage text in `README.md:120` shows the same arguments.
Read in the code: the README command uses `cargo run --locked -- agent approve`.
Read in the code: the README path, `--id`, `--reviewer`, and `--out` match S35.

Read in the code: the binary prints no approve usage text.
Measured: `rulemut` with no arguments prints `expected validate, run, improve, agent, or compare` (`src/main.rs:4-8`).
Measured: `rulemut agent approve --help` prints `require one --out`.
The record does not show binary help text for the approve command.

Read in the code: `execute` reads the command from `a[0]` (`src/agent/mod.rs:435`).
Read in the code: `execute` reads the positional proposals path from `a[1]` (`src/agent/mod.rs:439`).
Read in the code: a missing second argument gives `missing input` (`src/agent/mod.rs:439`).

Read in the code: `execute` reads `--out` with `opt` before the command branch (`src/agent/mod.rs:440`).
Read in the code: `opt` requires exactly one value for that option (`src/agent/mod.rs:117-121`).
Read in the code: a missing or repeated `--out` gives `require one --out`.

Read in the code: the approve branch allows `--id`, `--reviewer`, and `--out` (`src/agent/mod.rs:444`).
Read in the code: `flags` inspects the arguments after the proposals path (`src/agent/mod.rs:448`).
Read in the code: `flags` requires option and value pairs (`src/agent/mod.rs:817-820`).
Read in the code: `flags` rejects an unknown option (`src/agent/mod.rs:821-823`).
Read in the code: `flags` also rejects a value that starts with `--` (`src/agent/mod.rs:822-823`).

Read in the code: the approve branch reads `--id` with `opt` (`src/agent/mod.rs:486`).
Read in the code: the approve branch reads `--reviewer` with `opt` (`src/agent/mod.rs:487`).
Read in the code: a missing or repeated `--id` or `--reviewer` gives `require one` and the option name.

Measured: a missing `--id` exits 2 with `require one --id`.
Measured: a missing `--reviewer` exits 2 with `require one --reviewer`.
Measured: a missing `--out` exits 2 with `require one --out`.
Measured: an unknown `--extra` option exits 2 with `unknown option or missing value`.
Measured: a missing option value exits 2 with `missing option value`.
Measured: a repeated `--id` exits 2 with `require one --id`.
Measured: the listed option order can change.
Measured: `--out`, then `--reviewer`, then `--id` still wrote the RF-01 record.

Read in the code: if the proposals path is absent, `a[1]` is the next token.
Measured: `agent approve --id RF-01 --reviewer Owner --out <file>` exits 2 with `missing option value`.
Measured: the command still rejects that call.
Quoted from the specification: S35 does not name the error text.

### One approval record for one candidate

Quoted from the specification: S35 requires one approval record for one candidate.
That statement is `docs/providers/specification.yaml:234`.

Read in the code: approve reads the proposals file from the positional path (`src/agent/mod.rs:484`).
Read in the code: approve then calls `check_proposals` (`src/agent/mod.rs:485`).
Read in the code: `candidates` rejects a duplicate rule id (`src/agent/mod.rs:163-165`).
Read in the code: approve selects the first candidate whose `rule.id` equals `--id` (`src/agent/mod.rs:491-495`).
Read in the code: an unknown id gives `unknown candidate` (`src/agent/mod.rs:495`).
Read in the code: after `check_proposals`, at most one candidate can have that id.

Read in the code: `save` writes one JSON object to `--out` (`src/agent/mod.rs:496-499`).
Read in the code: `save` creates a new file and does not replace an existing file (`src/agent/mod.rs:103-108`).
Read in the code: `approved` copies the candidate rule and sets `approved` to true (`src/agent/mod.rs:277-280`).

Read in the code: the written approval record has these fields (`src/agent/mod.rs:498`):

- `schema_version`: the number 1
- `candidate_digest`: `hash` of the selected candidate (`src/agent/mod.rs:88-89`)
- `request_digest`: the proposals `request_digest`
- `citations`: the selected candidate citations
- `reviewer`: the `--reviewer` text
- `timestamp_unix`: the current Unix time in seconds
- `rule`: the selected candidate rule with `approved` true

Measured: a proposals file with RF-01 and RF-02 produced one RF-01 approval record.
Measured: that record had `rule.id` RF-01 and `rule.approved` true.
Measured: the record `request_digest` matched the proposals `request_digest`.
Measured: a second call wrote a separate RF-02 record to a new path.
Measured: a second write to an existing `--out` path exited 2 and kept the first file.
Measured: `--id ZZ-99` exited 2 with `unknown candidate`.

### Citation check and S21

Quoted from the specification: the S35 check is `The citation check follows S21.`
That check is `docs/providers/specification.yaml:238`.

Read in the code: approve calls `check_proposals` before it writes a record (`src/agent/mod.rs:485`).
Read in the code: `check_proposals` calls `check_request` on the stored request (`src/agent/mod.rs:332`).
Read in the code: `check_proposals` then calls `candidates` with that request (`src/agent/mod.rs:333`).

Quoted from the specification: S21 check 1 is `source_ref.path` equals `plan_template.module`.
Read in the code: `check_request` reads `plan_template.module` (`src/agent/mod.rs:204`).
Read in the code: `check_request` requires `source_ref` to equal that path and the source digest (`src/agent/mod.rs:233-234`).
Read in the code: a path that differs from `plan_template.module` fails that equality.
Measured: an edited `source_ref.path` on approve exited 2 with `source reference mismatch`.

Quoted from the specification: S21 check 2 is `source_ref.digest` equals the digest of the `source` field.
Read in the code: `digest` is the SHA-256 hex of the source bytes (`src/agent/mod.rs:85-86`).
Read in the code: the same `source_ref` equality uses `digest(source.as_bytes())` (`src/agent/mod.rs:233`).
Measured: an edited `source_ref.digest` on approve exited 2 with `source reference mismatch`.

Quoted from the specification: S21 check 3 is that each candidate has one or more citations.
Read in the code: `candidates` rejects an empty citations array (`src/agent/mod.rs:168-171`).
Measured: empty citations on the selected candidate exited 2 with `empty citations`.
Measured: empty citations on the unselected candidate also stopped approve of RF-01.

Quoted from the specification: a citation is valid only when its path and digest match the source reference or one request document.
Read in the code: `candidates` compares citation `path` and `digest` together (`src/agent/mod.rs:176`).
Read in the code: the citation must match `source_ref` or one request document (`src/agent/mod.rs:177-180`).
Read in the code: a failed match gives `citation not bound to the request source or documents`.
Measured: a source citation on approve wrote a record.
Measured: a document citation on approve wrote a record.
Measured: a forged citation digest on approve exited 2 with the unbound-citation error.

Read in the code: `check_proposals` also checks the proposals fields, version, request digest, and documents (`src/agent/mod.rs:319-336`).
Read in the code: those extra checks do not remove the S21 checks.

### Reviewer identity

Quoted from the specification: an approval record does not authenticate the reviewer identity.
That limit is `docs/providers/specification.yaml:239`.

Read in the code: approve reads `--reviewer` as text (`src/agent/mod.rs:487`).
Read in the code: approve rejects a reviewer whose trim is empty (`src/agent/mod.rs:488-490`).
Read in the code: approve writes that same reviewer text into the record (`src/agent/mod.rs:498`).
Read in the code: the approve branch has no login, signature, or identity check.

Measured: `--reviewer 'Rule owner'` stored `Rule owner` in the record.
Measured: a reviewer of spaces exited 2 with `empty reviewer`.
Read in the code: `README.md:123` states that the record does not authenticate the reviewer.

Read in the code: the code does not authenticate the reviewer identity.
Quoted from the specification: this result matches the S35 limit.

## Where things are

| Item | Place |
| --- | --- |
| S35 | `docs/providers/specification.yaml:232-239` |
| S21 | `docs/providers/specification.yaml:22-31` |
| CLI dispatch | `src/main.rs:10-14` |
| Approve branch | `src/agent/mod.rs:483-500` |
| Allowed approve options | `src/agent/mod.rs:444` |
| Option pair check | `src/agent/mod.rs:817-826` |
| Proposal and citation checks | `src/agent/mod.rs:154-185`, `src/agent/mod.rs:187-235`, `src/agent/mod.rs:318-338` |
| README approve command | `README.md:118-123` |

## Risks

Read in the code: the approval record stores a reviewer name.
Read in the code: the record does not prove who ran the command.
Quoted from the specification: the S35 limit states that the record does not authenticate the reviewer.

Read in the code: approve rechecks citations and the stored request.
Read in the code: approve does not call `check_source` (`src/agent/mod.rs:262-275`).
Quoted from the specification: S35 does not require that source check on approve.
The record does not show a source-applicability check on the approve path.

## Mismatches

Read in the code: the code shows no mismatch with the S35 statement, command, check, or limit.
Read in the code: the current interface accepts the S35 arguments.
Read in the code: the command writes one approval record for one candidate.
Read in the code: the citation check follows S21.
Read in the code: the approval record does not authenticate the reviewer identity.

## Points that the record does not show

Read in the code: the binary prints no approve usage text.
The record does not show that point.

Measured: this investigation made no live provider call.
The record does not show a live provider result.

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
