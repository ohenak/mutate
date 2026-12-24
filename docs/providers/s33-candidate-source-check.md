# S33 candidate source check

This record compares the code at commit `d4790e845ac1af3e0479cce38d9711decc476c31` with specification rule S33.

Each fact has a `file:line` citation.

Each claim is labeled as read in the code or quoted from the specification.

This record changes no code and no test.

## S33 statement, method, and result

Quoted from the specification: the rule identifier is `S33`. (`docs/providers/specification.yaml:202`)

Quoted from the specification: the title is `Candidate source check`. (`docs/providers/specification.yaml:203`)

Quoted from the specification: the statement is "The import and generate commands reject a candidate that the engine cannot apply to the inspected source." (`docs/providers/specification.yaml:204`)

Quoted from the specification: the method is "Build a temporary project with the request source and a one-rule plan, then run the existing engine validation. The temporary plan copy has approved true and never leaves that directory." (`docs/providers/specification.yaml:206-208`)

Quoted from the specification: the result is "The error names the candidate ID and the engine error code." (`docs/providers/specification.yaml:209`)

## Where import and generate call the candidate source check

Read in the code: the `import` command reads the request and the response, then calls `build_proposals`. (`src/agent/mod.rs:477-480`)

Read in the code: `build_proposals` calls `check_request`, then `candidates`, then `check_source`. (`src/agent/mod.rs:294-301`)

Read in the code: `check_source` receives the response candidates and the request. (`src/agent/mod.rs:301`)

Read in the code: the command name `generate` calls `provider::generate`. (`src/agent/mod.rs:436-437`)

Read in the code: `generate` parses the answer and then calls `build_proposals` with the request and the response. (`src/agent/provider.rs:858-859`)

Read in the code: the comment on `check_source` states that the function runs the engine validation for each candidate on a temporary copy of the request source. (`src/agent/mod.rs:261-262`)

## How the temporary project is built from the request source and a one-rule plan

Read in the code: `check_source` creates a temporary directory with `tempfile::tempdir`. (`src/agent/mod.rs:263`)

Read in the code: `check_source` clones `request["plan_template"]` into `plan`. (`src/agent/mod.rs:264`)

Read in the code: `check_source` joins the plan module path to the temporary directory path. (`src/agent/mod.rs:265`)

Read in the code: `check_source` creates the parent directory of that module path. (`src/agent/mod.rs:266`)

Read in the code: `check_source` writes `request["source"]` to the module path in the temporary directory. (`src/agent/mod.rs:267`)

Read in the code: `check_source` sets the plan path to `rulemut-candidate.json` in the temporary directory. (`src/agent/mod.rs:268`)

Read in the code: for each candidate, `check_source` sets `plan["rules"]` to a one-element array. (`src/agent/mod.rs:269-270`)

Read in the code: that one-element array holds `approved(&c["rule"])`. (`src/agent/mod.rs:270`)

Read in the code: `check_source` writes the plan to the plan path. (`src/agent/mod.rs:271`)

Read in the code: `check_source` then calls `rulemut::validate` on the plan path. (`src/agent/mod.rs:272`)

Read in the code: `rulemut::validate` calls `plan::validate`. (`src/lib.rs:26-27`)

Read in the code: `plan::validate` calls `load`. (`src/plan.rs:1226-1227`)

Read in the code: `load` reads the plan file from the given path. (`src/plan.rs:1004-1005`)

Read in the code: `load` uses the parent of the plan path as the project root. (`src/plan.rs:1031-1036`)

Read in the code: `load` reads the module source from that project root. (`src/plan.rs:1037-1044`)

Read in the code: `load` requires that the rule `before` text matches exactly one syntax node. (`src/plan.rs:1166-1171`)

Read in the code: `load` returns the engine error code `STALE_TARGET` when the match count is not one. (`src/plan.rs:1167-1171`)

Read in the code: `load` returns `INVALID_PLAN` when the rule arguments do not match the target signature. (`src/plan.rs:73-74`, `src/plan.rs:1093-1100`)

Read in the code: `load` applies the change to a copy of the source after the match check and the operator check. (`src/plan.rs:1191-1197`)

The record does not show a copy of files other than the request source and the plan into the temporary directory. The read code writes those two items. (`src/agent/mod.rs:267`, `src/agent/mod.rs:271`)

## Whether the temporary plan copy has approved true

Read in the code: the one-rule array holds `approved(&c["rule"])`. (`src/agent/mod.rs:270`)

Read in the code: `approved` clones the rule and sets `approved` to `true`. (`src/agent/mod.rs:277-280`)

Read in the code: `check_source` writes that plan, with the approved rule, to the plan path. (`src/agent/mod.rs:270-271`)

Read in the code: `load` rejects a rule when `approved` is false. (`src/plan.rs:1090-1091`)

## Whether that temporary plan copy stays in the temporary directory

Read in the code: the plan path is `dir.path().join("rulemut-candidate.json")`. (`src/agent/mod.rs:268`)

Read in the code: `check_source` writes the plan only to that plan path. (`src/agent/mod.rs:271`)

Read in the code: `check_source` passes that same plan path to `rulemut::validate`. (`src/agent/mod.rs:272`)

Read in the code: `load` reads the plan from the given path. (`src/plan.rs:1004-1005`)

The record does not show a write of the temporary plan copy to a path outside the temporary directory.

The record does not show the drop behavior of `tempfile::TempDir`. The package file names `tempfile` version `3.27.0`. (`Cargo.toml:11`)

## Whether a candidate that the engine cannot apply is rejected

Read in the code: when `rulemut::validate` returns an error, `check_source` returns an error. (`src/agent/mod.rs:272-273`)

Read in the code: `build_proposals` uses `?` on `check_source`, so that error stops proposal construction. (`src/agent/mod.rs:301`)

Read in the code: the `import` command calls `save` only after `build_proposals` succeeds. (`src/agent/mod.rs:480-481`)

Read in the code: `generate` calls `save` only after `parse_response` and `build_proposals` succeed. (`src/agent/provider.rs:858-861`)

Read in the code: `check_source` checks each candidate in the array and returns on the first validation error. (`src/agent/mod.rs:269-273`)

## Whether the error names the candidate ID and the engine error code

Read in the code: the `check_source` error text is `candidate {} does not apply: {e}`, and the identifier comes from `c["rule"]["id"]`. (`src/agent/mod.rs:273`)

Read in the code: `EngineError` holds a `code` field and a `message` field. (`src/lib.rs:6-8`)

Read in the code: `EngineError` display writes the code, then the message. (`src/lib.rs:11-14`)

Read in the code: `rulemut::validate` returns `EngineError` on failure. (`src/lib.rs:26-27`)

Read in the code: `STALE_TARGET` is an engine error code that `load` can return. (`src/plan.rs:1167-1171`)

Read in the code: `INVALID_PLAN` is an engine error code that `invalid` returns. (`src/plan.rs:73-74`)

## Mismatch between the code and S33

The quoted S33 statement, method, and result match the code that this record cites on these points:

- The `import` command and the `generate` command both call `check_source` through `build_proposals`. (`src/agent/mod.rs:301`, `src/agent/mod.rs:477-480`, `src/agent/provider.rs:858-859`)
- `check_source` builds a temporary directory, writes the request source, writes a one-rule plan, and calls `rulemut::validate`. (`src/agent/mod.rs:263-272`)
- The temporary plan copy sets `approved` to `true`. (`src/agent/mod.rs:270`, `src/agent/mod.rs:277-280`)
- The temporary plan copy is written to a path in the temporary directory. (`src/agent/mod.rs:268-271`)
- A validation error from the engine rejects the candidate set. (`src/agent/mod.rs:272-273`, `src/agent/mod.rs:301`)
- The error text includes the candidate identifier and the engine error display, and that display includes the engine error code. (`src/agent/mod.rs:273`, `src/lib.rs:11-14`)

The record does not show a mismatch on those points.

The record does not show the drop behavior of the temporary directory after `check_source` returns.

The record does not show a write of the temporary plan copy outside the temporary directory.

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
