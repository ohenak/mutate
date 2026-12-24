# S37 test command

This record is a documentation investigation of specification rule S37.
The source commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.
Each fact has a file and line citation from that commit.
Each claim has one label: measured, read in the code, or quoted from the specification.

## Question and done check

The question is this: what does the code show for the S37 test command?
The done check is this: the record covers each required S37 point with a citation.
The record also names each mismatch.
If the code does not show a point, the record uses the required sentence.

## Overview

Quoted from the specification: S37 states that the agent test command assembles the execution plan when necessary and then runs the existing engine.
The citation is `docs/providers/specification.yaml:262`.

Quoted from the specification: the command is `rulemut agent test <proposals.json> --approval <approval.json>... --plan <plan.json> --out <report-dir>`.
The citation is `docs/providers/specification.yaml:264`.

Quoted from the specification: S37 lists two checks.
The first check is: if `<plan.json>` does not exist, assemble it with the S36 checks.
The second check is: if `<plan.json>` exists, continue only when its JSON equals the S36 result.
The citation is `docs/providers/specification.yaml:265-267`.

Quoted from the specification: S37 lists three result points.
The first result is: run the same engine path as `rulemut run`.
The second result is: print the engine report.
The third result is: keep the engine exit codes 0, 1, 2, 3, and 4.
The citation is `docs/providers/specification.yaml:268-271`.

Quoted from the specification: the note is that the engine makes mutants from the approved rules with the built-in operators.
The citation is `docs/providers/specification.yaml:272`.

Quoted from the specification: S36 lists six checks for the assemble command.
The citation is `docs/providers/specification.yaml:246-252`.

## Key concepts

Read in the code: `src/main.rs` sends `agent test` to `agent::test`.
The citation is `src/main.rs:10-12`.

Read in the code: other agent commands go through `agent::execute` and map each error to exit 2.
The citation is `src/main.rs:14`.

Read in the code: `agent::test` calls `test_plan`, then calls `rulemut::run`.
The citation is `src/agent/mod.rs:415-417`.

Read in the code: `rulemut::run` calls `engine::run`.
The citation is `src/lib.rs:29-31`.

Read in the code: `engine::run` calls `run_excluding`.
The citation is `src/engine.rs:66-68`.

## How it works

### Command interface

Read in the code: `test_plan` takes the first argument as the proposals path.
The citation is `src/agent/mod.rs:420`.

Read in the code: `test_plan` allows only `--approval`, `--plan`, and `--out`.
The citation is `src/agent/mod.rs:421`.

Read in the code: `opt` requires exactly one `--plan` value and exactly one `--out` value.
The citation is `src/agent/mod.rs:117-121` and `src/agent/mod.rs:422`.

Read in the code: `opts` collects each `--approval` value.
The citation is `src/agent/mod.rs:111-115` and `src/agent/mod.rs:423`.

Read in the code: `read` loads the proposals path as JSON without duplicate keys.
The citation is `src/agent/mod.rs:96-98` and `src/agent/mod.rs:423`.

Read in the code: `flags` rejects an unknown option.
The citation is `src/agent/mod.rs:817-826`.

Measured: a local `prepare`, `import`, and `approve` sequence used the TypeScript example.
The run made no provider call.
The proposals path was `/tmp/s37-work/proposals.json`.
The approval path was `/tmp/s37-work/approval-rf02.json`.

### Check 1

Quoted from the specification: if `<plan.json>` does not exist, assemble it with the S36 checks.
The citation is `docs/providers/specification.yaml:266`.

Read in the code: `test_plan` calls `Path::exists` on the plan path.
The citation is `src/agent/mod.rs:424`.

Read in the code: if the path does not exist, `test_plan` calls `assemble`.
The citation is `src/agent/mod.rs:424-425`.

Read in the code: `assemble` calls `assembled_plan`.
The citation is `src/agent/mod.rs:395`.

Read in the code: `assembled_plan` rejects an empty approval list.
The citation is `src/agent/mod.rs:347-349`.

Read in the code: `assembled_plan` checks the request digest, the candidate digest, and the approved rule.
The citation is `src/agent/mod.rs:367-376`.

Read in the code: `assembled_plan` rejects a duplicate rule ID.
The citation is `src/agent/mod.rs:377-379`.

Read in the code: `assembled_plan` resolves the module from the plan directory and checks the source digest.
The citation is `src/agent/mod.rs:382-388`.

Read in the code: `assembled_plan` copies the template plan and sets `rules` from the approval records.
The citation is `src/agent/mod.rs:389-391`.

Read in the code: `assemble` writes the plan, then calls `rulemut::validate`.
The citation is `src/agent/mod.rs:396-397`.

Read in the code: `rulemut::validate` calls `plan::validate`.
The citation is `src/lib.rs:26-28`.

Read in the code: if validation fails, `assemble` removes the new plan file.
The citation is `src/agent/mod.rs:397-399`.

Read in the code: these steps apply the S36 checks that `assembled_plan` and engine validation implement.
The citations are `src/agent/mod.rs:341-412` and `docs/providers/specification.yaml:246-252`.

Measured: when `plan-rf02.json` was absent, `agent test` wrote that plan and then ran the engine.
The process exit code was 0.
The report listed rule `RF-02` and one mutant with operator `boundary`.

Measured: when no `--approval` value was present, the command exited 2.
The error text was `require one or more --approval`.
The command wrote no new plan file.

### Check 2

Quoted from the specification: if `<plan.json>` exists, continue only when its JSON equals the S36 result.
The citation is `docs/providers/specification.yaml:267`.

Read in the code: if `Path::exists` is true, `test_plan` does not call `assemble`.
The citation is `src/agent/mod.rs:424-426`.

Read in the code: `test_plan` compares `read` of the plan path with `assembled_plan`.
The citation is `src/agent/mod.rs:426`.

Read in the code: `read` parses JSON into a value.
The citation is `src/agent/mod.rs:96-98`.

Read in the code: the comparison uses value inequality, not raw file bytes.
The citation is `src/agent/mod.rs:426`.

Read in the code: `assembled_plan` does not call `rulemut::validate`.
The citation is `src/agent/mod.rs:341-392`.

Read in the code: if the values differ, `test_plan` returns this error text: `{plan_path} differs from the approved rules; select a new --plan path`.
The citation is `src/agent/mod.rs:427-429`.

Read in the code: `agent::test` maps each `test_plan` error to exit 2.
The citation is `src/agent/mod.rs:416`.

Measured: `agent assemble` wrote `assembled-rf02.json`.
The parsed JSON of that file equalled the plan that `agent test` wrote.

Measured: a compact copy of the same JSON continued, and the command exited 0.
This run shows that equality is JSON value equality.

Measured: a plan with one extra rule exited 2.
The error text was `/tmp/s37-work/project/plan-extra.json differs from the approved rules; select a new --plan path`.
The command wrote no report directory.

Measured: an existing plan path that was a directory exited 2.
The error text was `Is a directory (os error 21)`.

Measured: an existing plan path with invalid JSON exited 2.
The error text was `expected ident at line 1 column 2`.

### Exists and symbolic links

Read in the code: S37 does not name the exists test.
Quoted from the specification: S37 uses the words "does not exist" and "exists".
The citation is `docs/providers/specification.yaml:266-267`.

Read in the code: the code decides exists with `Path::exists`.
The citation is `src/agent/mod.rs:424`.

Read in the code: `assemble` creates the plan with `create_new`.
The citation is `src/agent/mod.rs:104-107`.

Measured: a live symbolic link to a matching plan made `Path::exists` true.
The JSON comparison continued.
The engine then exited 3.
The error text was `WORKSPACE_ERROR: Project symlinks are unsupported`.
The command wrote no report directory.

Read in the code: the workspace snapshot rejects a symbolic link in the project.
The citation is `src/workspace.rs:40-41`.

Read in the code: that workspace error uses exit code 3.
The citation is `src/workspace.rs:12-13`.

Measured: a dangling symbolic link made a path-exists test false.
The command took the assemble path.
`create_new` then failed.
The exit code was 2.
The error text was `cannot create /tmp/s37-work/project/plan-dangle.json: File exists (os error 17)`.
The dangling link stayed in place.
The command wrote no report directory.

Mismatch: S37 says that a missing plan is assembled with the S36 checks.
A dangling symbolic link is absent for `Path::exists`.
The assemble write then fails because the directory entry exists.
The command does not assemble the plan.

### Result 1

Quoted from the specification: run the same engine path as `rulemut run`.
The citation is `docs/providers/specification.yaml:269`.

Read in the code: the `run` branch calls `rulemut::run` with the plan path and the output path.
The citation is `src/main.rs:22-25`.

Read in the code: `agent::test` calls `rulemut::run` with the plan path and the `--out` path.
The citation is `src/agent/mod.rs:417`.

Read in the code: both paths use `rulemut::run`, which calls `engine::run`.
The citations are `src/lib.rs:29-31` and `src/engine.rs:66-68`.

Measured: `rulemut run` on `plan-rf02.json` exited 0.
The report verdict was `PASS`.
The counts, rules, and mutant operator equalled the `agent test` report for that plan.

### Result 2

Quoted from the specification: print the engine report.
The citation is `docs/providers/specification.yaml:270`.

Read in the code: on success, `main` prints the returned JSON value.
The citation is `src/main.rs:36-37`.

Read in the code: `engine::run` returns the report value after it writes `report.json`.
The citation is `src/engine.rs:434-435`.

Measured: the standard output of a successful `agent test` equalled `report.json`.
This was true for the missing-plan run, the existing-plan run, and the compact-JSON run.

Read in the code: on error, `main` prints the error text on standard error.
The citation is `src/main.rs:40-41`.

Measured: the extra-rule run printed only the difference error on standard error.
The command printed no engine report.

Mismatch: S37 says that the command prints the engine report.
On an error before or during the engine run, `main` prints the error text.
It does not print the engine report.

### Result 3

Quoted from the specification: keep the engine exit codes 0, 1, 2, 3, and 4.
The citation is `docs/providers/specification.yaml:271`.

Read in the code: a `test_plan` failure becomes exit 2.
The citation is `src/agent/mod.rs:416`.

Read in the code: a `rulemut::run` error keeps `e.exit_code`.
The citation is `src/agent/mod.rs:417`.

Read in the code: on success, `main` exits with the report `exit_code` field.
The citation is `src/main.rs:38`.

Read in the code: the engine sets exit 0 for `PASS`, exit 1 for `FAIL`, and exit 3 when evidence is incomplete.
The citation is `src/engine.rs:335-348`.

Read in the code: the engine sets exit 4 for `RULE_MISMATCH`.
The citation is `src/engine.rs:350-352`.

Read in the code: an existing output directory is an engine error with exit 2.
The citation is `src/engine.rs:129-134`.

Measured: a failure before the engine run exited 2.
The missing-approval run and the extra-rule run are the examples.

Measured: the `RF-02` run exited 0 with verdict `PASS`.

Measured: the `RF-01` run exited 1 with verdict `FAIL`.

Measured: a second run into the same report directory exited 2.
The error text was `OUTPUT_EXISTS: Output directory already exists`.

Measured: a broken test file made the `RF-02` run exit 3 with verdict `INCOMPLETE`.

Measured: a mismatch approval made the run exit 4 with verdict `RULE_MISMATCH`.
The standard output equalled `report.json`.

Read in the code: the record shows the mapping of test errors and engine exit codes.
The citations are `src/agent/mod.rs:415-417` and `src/main.rs:36-42`.

### Note

Quoted from the specification: the engine makes mutants from the approved rules with the built-in operators.
The citation is `docs/providers/specification.yaml:272`.

Read in the code: `plan::load` rejects a rule when `approved` is false.
The citation is `src/plan.rs:1090-1091`.

Read in the code: `plan::load` matches each rule `before` text to one syntax node for the named operator.
The citation is `src/plan.rs:1132-1166`.

Read in the code: `plan::load` checks the operator restrictions, then writes the changed source.
The citation is `src/plan.rs:1179-1214`.

Read in the code: `validate_rule_json` accepts only the seven named operators.
The citation is `src/plan.rs:978-996`.

Read in the code: `run_excluding` writes each changed source and builds that mutant.
The citation is `src/engine.rs:238-243`.

Read in the code: the report stores the rule operator on each mutant.
The citation is `src/engine.rs:414-415`.

Measured: the `RF-02` report listed one mutant with operator `boundary`.
The `RF-01` report listed a survived mutant for the approved `omit_term` rule.

## Where things are

| Item | Location |
| --- | --- |
| S37 text | `docs/providers/specification.yaml:260-272` |
| S36 checks | `docs/providers/specification.yaml:246-252` |
| CLI dispatch | `src/main.rs:10-12` |
| `run` branch | `src/main.rs:22-25` |
| Print and exit | `src/main.rs:33-42` |
| `test` and `test_plan` | `src/agent/mod.rs:415-432` |
| `assemble` and `assembled_plan` | `src/agent/mod.rs:341-412` |
| Engine run | `src/lib.rs:29-31`, `src/engine.rs:66-68` |
| Approved-rule mutants | `src/plan.rs:1086-1214` |
| Project symbolic links | `src/workspace.rs:40-41` |

## Risks

Mismatch: a dangling symbolic link is treated as a missing plan, then assemble cannot create the file.

Mismatch: an error path prints the error text and does not print the engine report.

Read in the code: check 2 does not call `assemble`.
The citation is `src/agent/mod.rs:426`.

Read in the code: check 2 does not call `rulemut::validate` at the comparison step.
The citation is `src/agent/mod.rs:341-392` and `src/agent/mod.rs:426`.

Read in the code: the later `rulemut::run` path loads the plan.
The citation is `src/engine.rs:75` and `src/plan.rs:1004`.

The record does not show that S37 requires a second engine validation during check 2.
Quoted from the specification: check 2 requires JSON equality with the S36 result.
The citation is `docs/providers/specification.yaml:267`.

Read in the code: a live symbolic link can pass the JSON comparison.
The later engine run can then exit 3.
The citations are `src/agent/mod.rs:424-426` and `src/workspace.rs:40-41`.

The local run used TypeScript only.
The record does not show a measured Java result for S37.

The local run made no provider call.
TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
