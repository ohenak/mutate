# S22 document independence

Document mode: Investigation record.

This record is private. It does not change code or tests.

Start revision: `d4790e845ac1af3e0479cce38d9711decc476c31`.
Label: read in the code. The checkout of that revision was clean.

## Question

The investigation asks four questions about S22.

1. Does Rulemut reject a business document that has the path of the inspected source file?
2. Does Rulemut reject a business document that has the content of the inspected source file?
3. Does Rulemut reject a document with a duplicate file name?
4. Does the request store the file name of each document and not its full path?

Done check: each answer has a label, a `file:line` citation, and a measured command result where a local command can show the result.

Stopping condition: stop after the prepare path is traced and the local prepare and import checks for the three S22 points have run.

## Specification text

The next block quotes `docs/providers/specification.yaml:32-39` exactly.
Label: quoted from the record.

```
  - id: S22
    title: Document independence
    statement: Rulemut rejects a business document that has the path or the content of the inspected source file.
    implements: [R15]
    checks:
      - Rulemut rejects a document with a duplicate file name.
      - The request stores the file name of each document and not its full path.
```

R15 states: "A user can add business documents as extra evidence, and Rulemut keeps each document independent from the source."
Label: quoted from the record. Citation: `docs/providers/requirements.yaml:106`.

## Overview

Rulemut rejects a prepare document that is the inspected source file.
Label: measured.

Rulemut rejects a prepare document that has the same content as the inspected source file.
Label: measured.

Rulemut rejects two prepare documents that have the same file name.
Label: measured.

The request stores the file name of each document. It does not store the full path.
Label: measured.

The source has one extra rejection that S22 does not state.
Label: measured. When `plan_template.module` equals the document file name, prepare can reject a different file.

## Key concepts

The inspected source file is the file that the module field of the template plan names.
Label: quoted from the record. Citation: `docs/providers/requirements.yaml:32-33`.

A business document is a file that the user gives with `--document` as extra evidence.
Label: quoted from the record. Citation: `docs/providers/requirements.yaml:35-36`.

Prepare is the agent command that writes the request.
Label: read in the code. Citation: `src/agent/mod.rs:449-476`.

`check_request` is the request check that prepare, import, and approve use.
Label: read in the code. Citations: `src/agent/mod.rs:187`, `src/agent/mod.rs:295`, `src/agent/mod.rs:332`, `src/agent/mod.rs:474`.

## How it works

### Prepare path

Prepare reads the template plan.
Label: read in the code. Citation: `src/agent/mod.rs:451`.

Prepare reads the module field.
Label: read in the code. Citation: `src/agent/mod.rs:452`.

`module_in` resolves that module from the plan directory.
Label: read in the code. Citations: `src/agent/mod.rs:453`, `src/agent/mod.rs:125-139`.

Prepare reads the inspected source text from the resolved module path.
Label: read in the code. Citation: `src/agent/mod.rs:454`.

Prepare then collects each `--document` value.
Label: read in the code. Citations: `src/agent/mod.rs:455-472`.

For each document, prepare reads the file text.
Label: read in the code. Citation: `src/agent/mod.rs:458`.

Prepare compares that text with the inspected source text.
Label: read in the code. Citation: `src/agent/mod.rs:459`.

Prepare also compares the canonical document path with the canonical module path.
Label: read in the code. Citation: `src/agent/mod.rs:459`.

If either comparison is true, prepare returns `"source is not independent business evidence"`.
Label: read in the code. Citations: `src/agent/mod.rs:459-460`.

Prepare does not compare the `--document` string with the module string.
Label: read in the code. Citation: `src/agent/mod.rs:459`. The condition uses `content == source` and canonical paths.

Prepare takes the file name of the document path.
Label: read in the code. Citations: `src/agent/mod.rs:462-465`.

If a stored document already has that file name, prepare returns `"duplicate document name"`.
Label: read in the code. Citations: `src/agent/mod.rs:466-467`.

Prepare stores `path` as that file name, with the digest and the content.
Label: read in the code. Citations: `src/agent/mod.rs:469-471`.

Prepare then writes `source_ref.path` from the module field, not from the document path.
Label: read in the code. Citation: `src/agent/mod.rs:473`.

Prepare then calls `check_request`.
Label: read in the code. Citation: `src/agent/mod.rs:474`.

### Request check

`check_request` rejects a document path that is absolute.
Label: read in the code. Citation: `src/agent/mod.rs:241`.

`check_request` rejects a document path that has a component other than a normal name.
Label: read in the code. Citations: `src/agent/mod.rs:242-244`.

`check_request` rejects a duplicate stored document path.
Label: read in the code. Citation: `src/agent/mod.rs:245`.

`check_request` rejects a document path that equals the module string.
Label: read in the code. Citation: `src/agent/mod.rs:246`.

Those path failures return `"invalid independent document path"`.
Label: read in the code. Citation: `src/agent/mod.rs:248`.

`check_request` rejects document content that equals the source text.
Label: read in the code. Citations: `src/agent/mod.rs:250-252`.

That content failure returns `"source is not independent evidence"`.
Label: read in the code. Citation: `src/agent/mod.rs:252`.

Import calls `check_request` on the request before it writes proposals.
Label: read in the code. Citation: `src/agent/mod.rs:295`.

### Point 1: path or content of the inspected source file

S22 states that Rulemut rejects a business document that has the path or the content of the inspected source file.
Label: quoted from the record. Citation: `docs/providers/specification.yaml:34`.

Prepare rejects the inspected source file as a document.
Label: measured. The absolute path case exited 2. The message was `source is not independent business evidence`. The command wrote no request file.

Prepare also rejects a relative path to that same source file.
Label: measured. The relative path case exited 2. The message was `source is not independent business evidence`. The command wrote no request file.

Prepare rejects a symbolic link to the inspected source file.
Label: measured. The symbolic link case exited 2. The message was `source is not independent business evidence`. The command wrote no request file.

Prepare rejects a different file that has the same content as the inspected source file.
Label: measured. The source copy case exited 2. The message was `source is not independent business evidence`. The command wrote no request file.

The existing test `rejects_source_as_independent_evidence` covers the source path and a content copy.
Label: read in the code. Citations: `tests/agent_workflow.rs:90-114`.
Label: measured. `cargo +stable test --locked --test agent_workflow -- --test-threads=1 rejects_source_as_independent_evidence` exited 0. The test passed.

Import rejects a request whose document content equals the source text.
Label: measured. The edited request exited 2. The message was `source is not independent evidence`. The command wrote no proposals file.

Import rejects a request whose document path equals the module path.
Label: measured. The edited request exited 2. The message was `invalid independent document path`. The command wrote no proposals file.

The content comparison uses exact string equality.
Label: read in the code. Citations: `src/agent/mod.rs:459`, `src/agent/mod.rs:251`.

A source copy with one extra trailing space passed prepare.
Label: measured. That case exited 0. The stored document path was `source-copy-space.md`.

S22 does not state a near-match content rule.
Label: quoted from the record. Citation: `docs/providers/specification.yaml:34`.
The record does not show that Rulemut must reject a near copy.

### Point 2: duplicate file name

S22 states that Rulemut rejects a document with a duplicate file name.
Label: quoted from the record. Citation: `docs/providers/specification.yaml:37`.

Prepare rejects two documents that have the same file name in different directories.
Label: measured. That case exited 2. The message was `duplicate document name`. The command wrote no request file.

Prepare rejects the same document path given two times.
Label: measured. That case exited 2. The message was `duplicate document name`. The command wrote no request file.

Import rejects a request that stores the same document path two times.
Label: measured. That case exited 2. The message was `invalid independent document path`. The command wrote no proposals file.

A search of `tests/` found no test that names `duplicate document name`.
Label: read in the code. The search pattern was `duplicate document name`.
The record does not show a dedicated test for this S22 check.

### Point 3: file name storage

S22 states that the request stores the file name of each document and not its full path.
Label: quoted from the record. Citation: `docs/providers/specification.yaml:38`.

Prepare with `--document /tmp/s22-measure/java/notes/policy.md` stored path `policy.md`.
Label: measured. That case exited 0. `source_ref.path` stayed `src/main/java/shop/Refund.java`.

Prepare with `--document notes/policy.md` also stored path `policy.md`.
Label: measured. That case exited 0.

The stored path comes from `file_name`.
Label: read in the code. Citations: `src/agent/mod.rs:462-470`.

A search of `tests/` found no assertion that a nested document path becomes a file name.
Label: read in the code. The workflow tests pass `business.md` or `policy.md` as a file name already.
Citations: `tests/agent_workflow.rs:17-23`, `tests/agent_workflow.rs:148-154`.
The record does not show a dedicated test for nested path storage.

## Measured commands

The default toolchain is Cargo 1.83.0.
Label: measured. `cargo --version` printed `cargo 1.83.0 (5ffbef321 2024-10-29)`.

The default toolchain cannot compile this crate.
Label: measured. `cargo build --locked` exited 101. The message included `feature edition2024 is required` and `Cargo (1.83.0`.

The investigation then used `cargo +stable`.
Label: measured. `cargo +stable build --locked` exited 0.

Each prepare and import command used `/agent/repos/mutate/target/debug/rulemut`.
Label: measured. No command called a provider. No command used a real API key. No command started a login.

| Case | Command result | Exit | Message or stored path |
| --- | --- | --- | --- |
| Nested independent document | wrote the request | 0 | stored path `policy.md` |
| Nested relative document | wrote the request | 0 | stored path `policy.md` |
| Absolute source path as document | wrote no request | 2 | `source is not independent business evidence` |
| Relative source path as document | wrote no request | 2 | `source is not independent business evidence` |
| Symbolic link to the source | wrote no request | 2 | `source is not independent business evidence` |
| Source content copy | wrote no request | 2 | `source is not independent business evidence` |
| Source copy with one extra space | wrote the request | 0 | stored path `source-copy-space.md` |
| Duplicate file names in two directories | wrote no request | 2 | `duplicate document name` |
| Same document path two times | wrote no request | 2 | `duplicate document name` |
| Different file named `Refund.java` | wrote the request | 0 | stored path `Refund.java` |
| Bare module `source.ts` and another `source.ts` | wrote no request | 2 | `invalid independent document path` |
| Import of the valid nested request | wrote proposals | 0 | empty standard error |
| Import of source content in a document | wrote no proposals | 2 | `source is not independent evidence` |
| Import of the module path as a document path | wrote no proposals | 2 | `invalid independent document path` |
| Import of two documents with one path | wrote no proposals | 2 | `invalid independent document path` |

Label for each row: measured.

The Java plan module in these commands was `src/main/java/shop/Refund.java`.
Label: read in the code. Citation: `examples/java/rules.json:48`.

## Where things are

| Item | Place |
| --- | --- |
| S22 text | `docs/providers/specification.yaml:32-39` |
| Prepare document loop | `src/agent/mod.rs:455-472` |
| Source path and content rejection in prepare | `src/agent/mod.rs:459-460` |
| File name storage | `src/agent/mod.rs:462-470` |
| Duplicate file name rejection in prepare | `src/agent/mod.rs:466-467` |
| Request check entry | `src/agent/mod.rs:187` |
| Document path checks | `src/agent/mod.rs:240-248` |
| Document content check | `src/agent/mod.rs:250-252` |
| CLI exit 2 for agent errors | `src/main.rs:14` |
| Existing source independence test | `tests/agent_workflow.rs:90-114` |

Label for each row: read in the code, except the S22 row, which is quoted from the record.

## Differences between S22 and the source

1. S22 does not name error messages. The source uses three messages for these checks.
Label: quoted from the record and read in the code.
Citations: `docs/providers/specification.yaml:32-39`, `src/agent/mod.rs:460`, `src/agent/mod.rs:467`, `src/agent/mod.rs:248`, `src/agent/mod.rs:252`.

2. S22 says that Rulemut rejects a document with the path of the inspected source file.
Prepare does that with canonical filesystem paths.
Label: read in the code. Citation: `src/agent/mod.rs:459`.
`check_request` does that with string equality of the stored path and the module string.
Label: read in the code. Citation: `src/agent/mod.rs:246`.

3. When the module string equals the document file name, the source rejects a different file with different content.
Label: measured. The bare module case exited 2 with `invalid independent document path`.
S22 does not state this extra rejection.
Label: quoted from the record. Citation: `docs/providers/specification.yaml:32-39`.
When the module string is `src/main/java/shop/Refund.java`, a different file named `Refund.java` passed.
Label: measured. That case exited 0.

4. S22 does not state an exact-match rule for content. The source uses exact string equality.
Label: read in the code. Citations: `src/agent/mod.rs:459`, `src/agent/mod.rs:251`.
A copy with one extra space passed.
Label: measured.

5. The source has no dedicated test for the duplicate file name check or for nested file name storage.
Label: read in the code. The tests do not contain those assertions.
This is a test gap. It is not a prepare behavior gap for the measured commands.

The investigation did not change code to remove a difference.

## Risks

If `canonicalize` fails after a successful read, prepare skips the path comparison.
Label: read in the code. Citation: `src/agent/mod.rs:459` uses `fs::canonicalize(p).ok()`.
The content comparison still runs.
Label: read in the code. Citation: `src/agent/mod.rs:459`.
The record does not show a measured case of a failed `canonicalize` after a successful read.

A plan whose module is a bare file name can reject an independent document with that same file name.
Label: measured. See difference 3.

The record does not show Windows path behavior.
Label: inferred. All measured commands ran on Linux.

The record does not show a live provider call.
Label: measured. The investigation made no provider call.

## What the record does not answer

The record does not show a test that asserts the duplicate file name message.
The record does not show a test that asserts nested path storage.
The record does not show the result of a hard link to the source file.
The record does not show the result of a document path whose `canonicalize` fails after a successful read.
The record does not show behavior on macOS or Windows.
