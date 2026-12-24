# S36 assemble command

This record documents specification rule S36 for the assemble command.
The investigation is documentation only.
The start commit is `d4790e845ac1af3e0479cce38d9711decc476c31`.

## Question

The question is whether `rulemut agent assemble` obeys S36.
The done check is a citation and a label for each required S36 point.

## Overview

S36 is the assemble command rule.
Quoted from the specification, `docs/providers/specification.yaml:241-258`:

```
  - id: S36
    title: Assemble command
    statement: The agent assemble command writes an execution plan that contains only the rules from the given approval records.
    implements: [R22, R21]
    command: rulemut agent assemble <proposals.json> --approval <approval.json>... --out <plan.json>
    checks:
      - One or more approval records are present.
      - Each request_digest equals the request digest of the proposals file.
      - Each candidate_digest equals one candidate, and the approved rule equals that candidate rule with approved true.
      - Rule IDs are unique.
      - The module path, resolved from the directory of the output plan, has the source_ref digest.
      - The existing engine validation accepts the plan.
    plan_content:
      - Copy all template plan fields except rules.
      - Use the approved rules in the order of the --approval options.
    output:
      fields: [plan, rule_ids, ignored_template_rules]
    failure: Exit 2, and leave no new plan file.
```

The command writes a plan from approval records.
Read in the code, `src/agent/mod.rs:394-412` and `src/agent/mod.rs:501`.
The six S36 checks match the measured success path.
Two failure paths can leave a new plan file.

## Key concepts

An approval record is one JSON file for one candidate.
Read in the code, `src/agent/mod.rs:496-499`.

The proposals file holds the request, the request digest, and the candidates.
Read in the code, `src/agent/mod.rs:309-315`.

The template plan is `request.plan_template`.
Read in the code, `src/agent/mod.rs:389-390`.

The engine validation is `rulemut::validate`.
Read in the code, `src/lib.rs:26-27` and `src/plan.rs:1226-1229`.

## How it works

### Command and statement

Quoted from the specification, `docs/providers/specification.yaml:243`:
"The agent assemble command writes an execution plan that contains only the rules from the given approval records."

Quoted from the specification, `docs/providers/specification.yaml:245`:
`rulemut agent assemble <proposals.json> --approval <approval.json>... --out <plan.json>`

The CLI accepts `agent assemble` with `--approval` and `--out`.
Read in the code, `src/main.rs:10-14` and `src/agent/mod.rs:445-448`.

The command reads the proposals file and each `--approval` path.
Read in the code, `src/agent/mod.rs:501` and `src/agent/mod.rs:111-115`.

A local run used `examples/java/rules.json`.
That run made no provider call.
Measured: prepare, import, approve, and assemble completed.
Measured: the written plan held only the approved rules `RF-02` and `RF-01`.
The template plan also held `RF-03`.
Measured: the written plan omitted `RF-03`.

### Check: one or more approval records

Quoted from the specification, `docs/providers/specification.yaml:247`:
"One or more approval records are present."

The code requires one or more `--approval` values.
Read in the code, `src/agent/mod.rs:347-349`.

Measured: assemble with no `--approval` exited 2.
Measured: that run wrote no plan file.
Measured: assemble with one approval record exited 0.

### Check: request_digest

Quoted from the specification, `docs/providers/specification.yaml:248`:
"Each request_digest equals the request digest of the proposals file."

The code first checks the proposals file.
Read in the code, `src/agent/mod.rs:346` and `src/agent/mod.rs:334-335`.
That check requires `request_digest` to equal the hash of `request`.
Read in the code, `src/agent/mod.rs:88-89` and `src/agent/mod.rs:334`.

Each approval `request_digest` must equal `proposals.request_digest`.
Read in the code, `src/agent/mod.rs:367-368`.

Measured: both approval records had the proposals `request_digest`.
Measured: a foreign `request_digest` exited 2 and wrote no plan file.

### Check: candidate_digest and approved rule

Quoted from the specification, `docs/providers/specification.yaml:249`:
"Each candidate_digest equals one candidate, and the approved rule equals that candidate rule with approved true."

The code hashes each candidate and compares `candidate_digest`.
Read in the code, `src/agent/mod.rs:369-371`.

The code compares the approval rule with `approved(&c["rule"])`.
Read in the code, `src/agent/mod.rs:371` and `src/agent/mod.rs:277-280`.
`approved` copies the candidate rule and sets `approved` to true.
Read in the code, `src/agent/mod.rs:277-280`.

The code also requires equal citations.
Read in the code, `src/agent/mod.rs:372`.
S21 applies that citation check to assemble.
Quoted from the specification, `docs/providers/specification.yaml:26`.

Measured: each approval rule equalled its candidate rule with `approved` true.
Measured: a foreign `candidate_digest` exited 2 and wrote no plan file.
Measured: an edited rule exited 2 and wrote no plan file.
Measured: `approved` false exited 2 and wrote no plan file.

### Check: unique rule IDs

Quoted from the specification, `docs/providers/specification.yaml:250`:
"Rule IDs are unique."

The code inserts each approval rule ID into a set.
Read in the code, `src/agent/mod.rs:351` and `src/agent/mod.rs:377-378`.
A second equal ID is an error.
Read in the code, `src/agent/mod.rs:377-378`.

The proposals check also rejects duplicate candidate IDs.
Read in the code, `src/agent/mod.rs:163-164` and `src/agent/mod.rs:333`.

The engine validation also rejects a duplicate rule ID.
Read in the code, `src/plan.rs:1084-1088`.

Measured: two copies of the `RF-01` approval exited 2.
Measured: that run wrote no plan file.

### Check: module path and source_ref digest

Quoted from the specification, `docs/providers/specification.yaml:251`:
"The module path, resolved from the directory of the output plan, has the source_ref digest."

The code reads `source_ref.path` from the request.
Read in the code, `src/agent/mod.rs:382`.

`module_in` resolves that path from the output plan directory.
Read in the code, `src/agent/mod.rs:125-139` and `src/agent/mod.rs:383`.

The code then compares the file digest with `source_ref.digest`.
Read in the code, `src/agent/mod.rs:383-387`.

Measured: the Java source digest equalled `source_ref.digest`.
Measured: a plan path outside the project directory exited 2.
Measured: that run wrote no plan file.
Measured: a changed source file exited 2 and wrote no plan file.

### Check: engine validation

Quoted from the specification, `docs/providers/specification.yaml:252`:
"The existing engine validation accepts the plan."

`assembled_plan` builds the plan and returns it.
Read in the code, `src/agent/mod.rs:341-392`.
That function has no `rulemut::validate` call.
Read in the code, `src/agent/mod.rs:341-392`.

`assemble` writes the plan, then calls `rulemut::validate`.
Read in the code, `src/agent/mod.rs:395-397`.
The write is before that validation.
Read in the code, `src/agent/mod.rs:396-397`.

If validation fails, the code removes the plan file.
Read in the code, `src/agent/mod.rs:397-399`.

Measured: `rulemut validate` accepted the written plan.
Measured: that validate run reported `rule_count` 2.

A scratch copy forced validation to fail after the write.
Measured: that run exited 2.
Measured: that run left no plan file.

### Plan content

Quoted from the specification, `docs/providers/specification.yaml:254`:
"Copy all template plan fields except rules."

Quoted from the specification, `docs/providers/specification.yaml:255`:
"Use the approved rules in the order of the --approval options."

The code clones `plan_template` and replaces `rules`.
Read in the code, `src/agent/mod.rs:389-390`.

The code pushes each approval rule in `--approval` order.
Read in the code, `src/agent/mod.rs:353-380`.

Measured: the written plan kept the template fields except `rules`.
Measured: `--approval` order `RF-02` then `RF-01` gave that rule order.

### Output fields

Quoted from the specification, `docs/providers/specification.yaml:256-257`:
`fields: [plan, rule_ids, ignored_template_rules]`

The written file is the plan alone.
Read in the code, `src/agent/mod.rs:396` and `src/agent/mod.rs:99-101`.

The function returns an object with `plan`, `rule_ids`, and `ignored_template_rules`.
Read in the code, `src/agent/mod.rs:409-411`.

The CLI prints that object as JSON.
Read in the code, `src/main.rs:36-37`.

Measured: the written file keys were the plan fields.
Measured: the command printed `plan`, `rule_ids`, and `ignored_template_rules`.
Measured: `rule_ids` followed the `--approval` order.
Measured: `ignored_template_rules` listed `RF-01`, `RF-02`, and `RF-03`.

S36 lists the three output fields.
The specification text for S36 gives no field definitions.
The code writes the plan alone and prints the three fields.
Read in the code, `src/agent/mod.rs:396` and `src/agent/mod.rs:409-411`.

### Failure rule

Quoted from the specification, `docs/providers/specification.yaml:258`:
"Exit 2, and leave no new plan file."

`main` maps each `agent` error, except `agent test`, to exit 2.
Read in the code, `src/main.rs:10-14` and `src/main.rs:40-42`.

Assemble errors use that map.
Read in the code, `src/main.rs:14` and `src/agent/mod.rs:501`.

Measured unmodified failure runs each exited 2:
no approval, duplicate ID, foreign digests, edited rule, unapproved rule, missing `--out`, existing output path, wrong plan directory, changed source, and missing proposals file.

Measured: each of those runs left no new plan file.
Measured: an existing output file stayed unchanged.

`save_text` creates the file, then writes the text.
Read in the code, `src/agent/mod.rs:103-109`.
If `write_all` fails, `save_text` returns the error.
Read in the code, `src/agent/mod.rs:109`.
That path leaves the created file in place.
Read in the code, `src/agent/mod.rs:103-109` and `src/agent/mod.rs:396`.

A scratch copy forced `write_all` to fail after create.
Measured: that run exited 2.
Measured: that run left a new plan file of 1 byte.

If validation fails, the code calls `remove_file` and ignores the remove result.
Read in the code, `src/agent/mod.rs:397-399`.

A scratch copy forced validation to fail and skipped `remove_file`.
Measured: that run exited 2.
Measured: that run left a new plan file.

This investigation caused no unmodified `write_all` disk error.
The record does not show that point.
This investigation caused no unmodified `remove_file` error.
The record does not show that point.

## Where things are

- S36 text: `docs/providers/specification.yaml:241-258`
- Assemble command: `src/agent/mod.rs:341-412` and `src/agent/mod.rs:501`
- File write: `src/agent/mod.rs:99-109`
- Module resolve: `src/agent/mod.rs:125-139`
- Exit map: `src/main.rs:10-14` and `src/main.rs:33-43`
- Engine validation: `src/lib.rs:26-27` and `src/plan.rs:1226-1229`
- Assemble tests: `tests/agent_workflow.rs:1693-1793`

## Risks

Mismatch: a failed write after `save_text` creates the file can leave a new plan file.
S36 requires no new plan file.
Read in the code, `src/agent/mod.rs:103-109`.
Measured on a scratch copy: the leftover file remained, and the exit code was 2.

Mismatch: a failed `remove_file` after validation failure can leave a new plan file.
S36 requires no new plan file.
Read in the code, `src/agent/mod.rs:397-399`.
Measured on a scratch copy: the leftover file remained, and the exit code was 2.

The unmodified measured failure paths left no new plan file.
Those measured paths used intact write and remove operations.

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
