# S21 citation binding

This record is an investigation of S21 at commit `d4790e845ac1af3e0479cce38d9711decc476c31`.

Each claim has one label:

- `quoted from the record`
- `read in the code`
- `measured`
- `inferred`

If the source does not show a point, this record says that the record does not show that point.

This investigation made no provider call. This investigation used no real API key. This investigation started no login.

## 1. S21 text

S21 is in `docs/providers/specification.yaml` at lines 22-31. Label: `quoted from the record`.

The S21 text is:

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

Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

S21 applies to four commands: `import`, `generate`, `approve`, and `assemble`. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:26`.

## 2. Citation validity

S21 states: "A citation is valid only when its path and digest match the source reference or one request document." Label: `quoted from the record`. Source: `docs/providers/specification.yaml:24`.

The function `candidates` reads each citation. Label: `read in the code`. Source: `src/agent/mod.rs:154-184`.

The function requires that `path` and `digest` of the citation equal `path` and `digest` of `source_ref`, or equal `path` and `digest` of one entry in `documents`. Label: `read in the code`. Source: `src/agent/mod.rs:176-181`.

The match uses both fields on the same object. Label: `read in the code`. Source: `src/agent/mod.rs:176-181`.

If the pair matches no source reference and no request document, the function returns `citation not bound to the request source or documents`. Label: `read in the code`. Source: `src/agent/mod.rs:180`.

A local CLI run used the TypeScript example source and one business document. Label: `measured`.

The prepare command wrote this source reference:

- path: `src/refund.ts`
- digest: `53c56d0c7f3a1c98f376888d226880dee036f24691575b100c15337b3afa35a6`

Label: `measured`.

The same run wrote this document reference:

- path: `business.md`
- digest: `dc6f515400dac842ab5c91215691109f32af88a439b2998db216e37b8ac6f96d`

Label: `measured`.

Import accepted a citation that copied the source reference. Exit code: 0. Label: `measured`.

Import accepted a citation that copied the document path and digest. Exit code: 0. Label: `measured`.

Import rejected a citation with the source path and digest `forged`. Exit code: 2. Message: `citation not bound to the request source or documents`. Label: `measured`.

Import rejected a citation with path `other.ts` and the source digest. Exit code: 2. Message: `citation not bound to the request source or documents`. Label: `measured`.

Import rejected a citation with the source path and the document digest. Exit code: 2. Message: `citation not bound to the request source or documents`. Label: `measured`.

These measured results agree with the S21 statement. A citation is valid only when its path and digest match the source reference or one request document. Label: `measured`.

The source also applies extra citation rules. Section 6 records those rules.

## 3. The four commands

### 3.1 import

The CLI sends `agent import` to `agent::execute`. Label: `read in the code`. Source: `src/main.rs:10-14`.

The import branch reads the request and the response. Label: `read in the code`. Source: `src/agent/mod.rs:477-481`.

The import branch calls `build_proposals`. Label: `read in the code`. Source: `src/agent/mod.rs:480`.

`build_proposals` calls `check_request`. Label: `read in the code`. Source: `src/agent/mod.rs:294-295`.

`build_proposals` calls `candidates` on the response candidates and the request. Label: `read in the code`. Source: `src/agent/mod.rs:300`.

The import citation check is `candidates`. Label: `read in the code`. Source: `src/agent/mod.rs:300` and `src/agent/mod.rs:176-181`.

The local import runs in section 2 measured this check. Label: `measured`.

### 3.2 generate

The CLI sends `agent generate` to `provider::generate`. Label: `read in the code`. Source: `src/agent/mod.rs:436-437`.

`generate` calls `check_request` on the request before any provider start. Label: `read in the code`. Source: `src/agent/provider.rs:809-810`.

After an answer, `generate` calls `parse_response` and then `build_proposals`. Label: `read in the code`. Source: `src/agent/provider.rs:858-860`.

`build_proposals` calls `candidates`. Label: `read in the code`. Source: `src/agent/mod.rs:300`.

The generate citation check is the same `candidates` function that import uses. Label: `read in the code`. Source: `src/agent/provider.rs:859` and `src/agent/mod.rs:300`.

This investigation did not run `generate` with a valid request. That run needs a provider. The record of this investigation does not show a measured generate citation result.

A local `generate` run used a request with a bad `source_ref.path`. The command was `--provider command --provider-cmd "echo SHOULD_NOT_RUN"`. Exit code: 2. Message: `source reference mismatch`. The command wrote no output file. Label: `measured`.

A local `generate` run used a request with a bad `source_ref.digest`. Exit code: 2. Message: `source reference mismatch`. The command wrote no output file. Label: `measured`.

These two generate runs measured `check_request` before a provider start. Label: `measured`. Source of the call: `src/agent/provider.rs:810`.

The test `generate_enforces_import_validation_and_citations` sends a loopback HTTP answer with a forged citation digest. Label: `read in the code`. Source: `tests/agent_workflow.rs:1054-1110`. This investigation did not run that test.

### 3.3 approve

The approve branch reads the proposals file. Label: `read in the code`. Source: `src/agent/mod.rs:483-485`.

The approve branch calls `check_proposals`. Label: `read in the code`. Source: `src/agent/mod.rs:485`.

`check_proposals` calls `check_request` on the stored request. Label: `read in the code`. Source: `src/agent/mod.rs:332`.

`check_proposals` calls `candidates` on the stored candidates and the stored request. Label: `read in the code`. Source: `src/agent/mod.rs:333`.

The approve citation check is `candidates`. Label: `read in the code`. Source: `src/agent/mod.rs:333` and `src/agent/mod.rs:176-181`.

Approve then copies the candidate citations into the approval record. Label: `read in the code`. Source: `src/agent/mod.rs:496-498`.

S35 states: "The citation check follows S21." Label: `quoted from the record`. Source: `docs/providers/specification.yaml:238`.

A local approve run accepted proposals with a source citation. Exit code: 0. Label: `measured`.

A local approve run accepted proposals with a document citation. Exit code: 0. Label: `measured`.

A local approve run used proposals with an empty citations array. Exit code: 2. Message: `empty citations`. Label: `measured`.

A local approve run used proposals with a forged citation digest. Exit code: 2. Message: `citation not bound to the request source or documents`. Label: `measured`.

The test `rejects_malformed_candidates_and_tampered_proposals` sets citations to an empty array and then calls approve. Label: `read in the code`. Source: `tests/agent_workflow.rs:251-267`. This investigation ran that test. Result: ok. Label: `measured`.

The test `citation_binds_to_source_or_document_only` calls approve after a bound import. Label: `read in the code`. Source: `tests/agent_workflow.rs:1297-1359`. This investigation ran that test. Result: ok. Label: `measured`.

### 3.4 assemble

The assemble branch calls `assemble`. Label: `read in the code`. Source: `src/agent/mod.rs:501`.

`assemble` calls `assembled_plan`. Label: `read in the code`. Source: `src/agent/mod.rs:394-395`.

`assembled_plan` calls `check_proposals`. Label: `read in the code`. Source: `src/agent/mod.rs:346`.

`check_proposals` calls `candidates`. Label: `read in the code`. Source: `src/agent/mod.rs:333`.

The assemble citation check is `candidates` through `check_proposals`. Label: `read in the code`. Source: `src/agent/mod.rs:346` and `src/agent/mod.rs:333`.

Assemble also requires that the approval record citations equal the candidate citations. Label: `read in the code`. Source: `src/agent/mod.rs:372`.

S21 does not list that approval-record equality. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

A local assemble run used valid proposals and a valid approval. Exit code: 0. The plan contained rule `RF-01`. Label: `measured`.

A local assemble run used proposals with an empty citations array. Exit code: 2. Message: `empty citations`. Label: `measured`.

A local assemble run used proposals with a forged citation digest. Exit code: 2. Message: `citation not bound to the request source or documents`. Label: `measured`.

A local assemble run used a valid proposals file and an approval record with changed citations. Exit code: 2. Message: `approval ... does not match the proposals`. Label: `measured`.

The assemble tests `assemble_writes_only_the_approved_rules` and `assemble_rejects_records_that_do_not_match` do not change citation values. Label: `read in the code`. Source: `tests/agent_workflow.rs:1693-1793`. This investigation ran those two tests. Result: ok. Label: `measured`.

## 4. The three S21 checks

### 4.1 source_ref.path equals plan_template.module

S21 lists this check. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:28`.

`check_request` reads `plan_template.module`. Label: `read in the code`. Source: `src/agent/mod.rs:204`.

`check_request` requires that `source_ref` equal the object `{"path": module, "digest": digest(source)}`. Label: `read in the code`. Source: `src/agent/mod.rs:233-235`.

If that equality fails, the function returns `source reference mismatch`. Label: `read in the code`. Source: `src/agent/mod.rs:234`.

Prepare writes `source_ref.path` from the plan module. Label: `read in the code`. Source: `src/agent/mod.rs:473`.

Import, approve, and assemble call `check_request`. Label: `read in the code`. Sources: `src/agent/mod.rs:295`, `src/agent/mod.rs:332`, `src/agent/mod.rs:346`.

Generate calls `check_request` before a provider start, and `build_proposals` calls `check_request` again. Label: `read in the code`. Sources: `src/agent/provider.rs:810` and `src/agent/mod.rs:295`.

The local prepare run wrote `source_ref.path` `src/refund.ts` and `plan_template.module` `src/refund.ts`. The two values were equal. Label: `measured`.

A local import run used a request with `source_ref.path` `other.ts`. Exit code: 2. Message: `source reference mismatch`. Label: `measured`.

### 4.2 source_ref.digest equals the digest of the source field

S21 lists this check. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`.

`check_request` reads the `source` field. Label: `read in the code`. Source: `src/agent/mod.rs:202`.

The same equality at line 233 compares `source_ref.digest` with `digest` of the source bytes. Label: `read in the code`. Source: `src/agent/mod.rs:233`.

The function `digest` returns the SHA-256 hex digest. Label: `read in the code`. Source: `src/agent/mod.rs:85-87`.

S21 does not name SHA-256. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`. S20 names "SHA-256 hex of source". Label: `quoted from the record`. Source: `docs/providers/specification.yaml:12`.

The local prepare run wrote a source digest that equalled the SHA-256 hex digest of the source field. Label: `measured`.

A local import run used a request with `source_ref.digest` of 64 zero characters. Exit code: 2. Message: `source reference mismatch`. Label: `measured`.

Assemble also compares `source_ref.digest` with the digest of the module file on disk. Label: `read in the code`. Source: `src/agent/mod.rs:382-388`. S21 check 2 names the digest of the source field. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`. The file check is an extra assemble check. Label: `read in the code`.

### 4.3 Each candidate has one or more citations

S21 lists this check. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:30`.

`candidates` requires that `citations` is an array with one or more items. Label: `read in the code`. Source: `src/agent/mod.rs:168-171`.

If the array is empty or absent, the function returns `empty citations`. Label: `read in the code`. Source: `src/agent/mod.rs:171`.

Import, generate, approve, and assemble reach this check through `candidates`. Label: `read in the code`. Sources: section 3 of this record.

A local import run used a candidate with an empty citations array. Exit code: 2. Message: `empty citations`. Label: `measured`.

A local approve run and a local assemble run used proposals with an empty citations array. Each run gave exit code 2 and the message `empty citations`. Label: `measured`.

This investigation did not measure generate with an empty citations array. That run needs a provider answer.

## 5. Shared call path

The four commands use two shared functions for the S21 work:

- `check_request` for the two `source_ref` checks. Label: `read in the code`. Source: `src/agent/mod.rs:187-235`.
- `candidates` for the citation count and the path-and-digest match. Label: `read in the code`. Source: `src/agent/mod.rs:154-184`.

The request instructions tell the provider to copy path and digest from `source_ref` or from one entry in `documents`. Label: `read in the code`. Source: `src/agent/mod.rs:62`.

The system prompt gives the same citation instruction. Label: `read in the code`. Source: `src/agent/provider.rs:8`.

S32 lists "unbound citations" as a reject condition of the response pipeline. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:198`.

## 6. Extra source rules

The source applies these citation rules. S21 does not list them. Label for the S21 gap: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

Each citation must be an object with exactly the fields `path` and `digest`. Label: `read in the code`. Source: `src/agent/mod.rs:173`.

Each citation `path` and `digest` must be a nonempty string. Label: `read in the code`. Source: `src/agent/mod.rs:174-175`.

A local import run used a citation with an extra field. Exit code: 2. Message: `missing or unknown fields`. Label: `measured`.

`check_request` requires exact equality of the full `source_ref` object. Label: `read in the code`. Source: `src/agent/mod.rs:233`.

A local import run used a request whose `source_ref` had an extra field, while path and digest still matched. Exit code: 2. Message: `source reference mismatch`. Label: `measured`.

S21 checks 1 and 2 can both hold for that request. The source still rejects it. Label: `measured`.

## 7. Mismatches between S21 and the source

This section lists each difference that this investigation found.

### 7.1 The S21 checks omit the path-and-digest rule

The S21 statement requires a path match and a digest match. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:24`.

The three S21 checks do not name that path-and-digest rule. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:27-30`.

The source applies the path-and-digest rule. Label: `read in the code`. Source: `src/agent/mod.rs:176-181`.

This is a mismatch inside the S21 text. The source follows the S21 statement. Label: `read in the code`.

### 7.2 S21 does not list the extra citation shape rules

S21 does not require that a citation have exactly `path` and `digest`. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

The source requires exactly those two fields. Label: `read in the code`. Source: `src/agent/mod.rs:173`.

S21 does not require nonempty citation strings. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

The source requires nonempty citation strings. Label: `read in the code`. Source: `src/agent/mod.rs:174-175`.

### 7.3 S21 checks 1 and 2 are weaker than the source_ref equality

S21 check 1 names path equality. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:28`.

S21 check 2 names digest equality. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`.

The source requires full object equality of `source_ref`. Label: `read in the code`. Source: `src/agent/mod.rs:233`.

A `source_ref` with an extra field can satisfy the two S21 checks and still fail the source. Label: `measured`.

### 7.4 S21 does not name the digest algorithm

S21 check 2 says "the digest of the source field". Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`.

The source uses SHA-256 hex. Label: `read in the code`. Source: `src/agent/mod.rs:85-87` and `src/agent/mod.rs:233`.

S20 names SHA-256. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:12`.

The S21 text does not name SHA-256. The record of S21 does not show the algorithm name.

### 7.5 Assemble has extra citation and file checks

S21 applies to assemble. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:26`.

The source runs the S21 citation check on assemble. Label: `read in the code`. Source: `src/agent/mod.rs:346` and `src/agent/mod.rs:333`.

The source also requires equal citations on the approval record and the candidate. Label: `read in the code`. Source: `src/agent/mod.rs:372`.

The source also compares `source_ref.digest` with the module file. Label: `read in the code`. Source: `src/agent/mod.rs:384-388`.

S21 does not list those two extra assemble checks. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

S36 lists the module file digest check. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:251`.

### 7.6 P20 names two commands

P20 states: "Only citations that match the source reference or a request document pass import and approve." Label: `quoted from the record`. Source: `docs/providers/properties.yaml:19`.

S21 applies to import, generate, approve, and assemble. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:26`.

The source applies the citation check on all four commands. Label: `read in the code`. Source: section 3 of this record.

P20 is narrower than S21. The source follows S21 on command coverage. Label: `read in the code`.

### 7.7 Points with no mismatch

The source requires a path match and a digest match on the source reference or on one request document. This agrees with the S21 statement. Label: `read in the code` and `measured`.

Each of the four commands performs the citation check. This agrees with `applies_to`. Label: `read in the code`.

Each of the four commands performs the three S21 checks. This agrees with the S21 checks list. Label: `read in the code`. Generate check 3 needs a provider answer. This investigation read that check in the code. Label: `read in the code`.

## 8. Local tests that this investigation ran

Command:

```
cargo +stable test --locked --test agent_workflow -- --test-threads=1 citation_binds_to_source_or_document_only rejects_malformed_candidates_and_tampered_proposals assemble_rejects_records_that_do_not_match assemble_writes_only_the_approved_rules source_only_request_binds_the_inspected_source workflow_and_bindings
```

Result: 6 passed, 0 failed. Label: `measured`.

These tests make no provider call. Label: `read in the code`. Sources: `tests/agent_workflow.rs:8-65`, `tests/agent_workflow.rs:138-272`, `tests/agent_workflow.rs:1248-1263`, `tests/agent_workflow.rs:1297-1359`, `tests/agent_workflow.rs:1693-1793`.

The test `source_only_request_binds_the_inspected_source` checks that prepare writes `source_ref` with the module path and the SHA-256 digest of the source. Label: `read in the code`. Source: `tests/agent_workflow.rs:1248-1263`. Result: ok. Label: `measured`.

## 9. Points that the records do not show

The S21 checks list does not show the path-and-digest match rule. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:27-30`.

S21 does not show the digest algorithm. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:29`.

S21 does not show the extra citation field rules. Label: `quoted from the record`. Source: `docs/providers/specification.yaml:22-31`.

The assemble tests do not show a forged citation. Label: `read in the code`. Source: `tests/agent_workflow.rs:1693-1793`.

This investigation does not show a measured generate citation result for a valid request. That run needs a provider.

P20 does not show generate or assemble. Label: `quoted from the record`. Source: `docs/providers/properties.yaml:19`.
