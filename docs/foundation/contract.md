# Implementation contract

Document mode: Reference.

The product is a Rust library and CLI named `rulemut`. Java and TypeScript have equal release requirements.
The original proposal remains the acceptance baseline. The supplied prototype is at `prototype/rulemut/`. Preserve it as a comparison fixture.

## Ownership

| Feature | Owned paths |
| --- | --- |
| engine | Cargo.toml, Cargo.lock, src/lib.rs, src/plan.rs, src/engine.rs, src/policy.rs, src/evidence.rs, src/workspace.rs, src/adapters/, tests/engine*.rs |
| agent-integration | src/main.rs, src/agent/, examples/, tests/agent*.rs, tests/integration/, README.md, docs/_plan/business_rule_mutation_testing_proposal.html |

The engine owns dependency changes. The agent feature requests additions before using new dependencies.
Both features may use `serde` and `serde_json`. The library exposes the following stable interface.

```rust
pub struct EngineError {
    pub code: String,
    pub message: String,
    pub exit_code: i32,
}
pub fn validate(plan_path: &std::path::Path)
    -> Result<serde_json::Value, EngineError>;
pub fn run(plan_path: &std::path::Path, out: &std::path::Path)
    -> Result<serde_json::Value, EngineError>;
pub fn improve(plan_path: &std::path::Path, out: &std::path::Path)
    -> Result<serde_json::Value, EngineError>;
```

These functions are public exports from `rulemut`. Errors implement `Display` and `std::error::Error`.
Evaluation reports return `Ok`, including policy failures and incomplete evaluations. Their `exit_code` determines the CLI exit.
Errors before evaluation return `Err`. Validation success returns `rule_count` and `mutant_count`.
The engine writes evidence. The CLI prints the returned JSON and never recalculates policy.
The engine does not import CLI modules. Agent modules are binary modules and use the library exports.

## Plan and execution

The release plan uses the exact version 1 fields in the proposal.
Each rule requires `id`, `severity`, `before`, `after`, `args`, `expected`, `approved`, and `operator`.
The plan requires `version`, `language`, `module`, `function`, `runner`, `timeout_seconds`, `policy`, and `rules`.
Java uses `maven-junit`; TypeScript uses `vitest`. The module resolves from the plan directory.
Only approved plans execute. Approval provenance lives in a separate review artifact, preserving the strict plan schema.

Tree-sitter selects one allowed AST node inside the named target. Comments, strings, and nested functions never qualify.
The engine compiles or type-checks mutations before witnesses. It checks witnesses separately from existing tests.
The engine repeats baselines and mutant suites twice. Incomplete evidence never becomes a kill or a passing policy.
Timeouts terminate process groups. Temporary workspaces are not security sandboxes.
Input changes invalidate results without restoring user files. Existing output directories are rejected.

The report uses schema version 1 and all fields specified in the proposal.
Exit precedence is 2, 3, 4, 1, 0. Early errors have null counts and no score.
Mutant IDs depend on module path and original and changed source digests. Test edits do not change mutant IDs.
Critical survivors always fail. Conventional scores never replace rule policy.

## Agent workflow

The CLI adds `agent prepare`, `agent import`, and `agent approve` commands.
`rulemut agent prepare rules.json --document business/refunds.md --document business/limits.md --out request.json` creates a local request.
At least one explicit business document is required. The `--document PATH` option is repeatable.
Each document record includes its relative path, SHA-256 digest, and UTF-8 content.
The request contains the source, plan template, and instruction boundaries. Business documents supply independent expected behavior.
A developer gives the request to an agent. The program makes no implicit network call and executes no provider command.
The request asks for candidate rules, document citations, expected results, rationale, and uncertainty.
`rulemut agent import response.json --request request.json --out proposals.json` validates the response against the supplied request.
A response has `schema_version: 1` and `candidates`. Each candidate contains a release-format rule, rationale, and nonempty citations.
Each citation identifies a document relative path and digest from the request. Unknown documents or mismatched digests are rejected.
The importer forces every candidate to unapproved status, including candidates that claim prior approval.
A candidate must not derive expected behavior solely from the current implementation.
The proposal artifact retains the request digest and each cited document binding.
`rulemut agent approve proposals.json --id RF-01 --reviewer NAME --out approval.json` records explicit developer approval.
The approval includes the candidate digest, reviewer, timestamp, approved rule, request digest, and cited document bindings.
Approval never overwrites the execution plan. A developer reviews the artifact and copies approved rules into the plan.
Documentation explains protected-plan use in CI. Declared reviewer names do not establish cryptographic identity.
Tests prove that imported approval flags cannot bypass review and that altered candidates produce different digests.
Tests also reject missing documents, invalid citations, changed document digests, and broken request bindings.

## Conventional reports

`rulemut compare --rules REPORT --pit REPORT --out FILE` imports PIT XML.
`rulemut compare --rules REPORT --stryker REPORT --out FILE` imports Stryker mutation-testing JSON.
Exactly one conventional report is required. The importer rejects malformed reports and unknown result states.
The comparison contains tool identity, counts by status, denominator definition, score, and the unchanged business-rule verdict.
Timeouts and invalid programs remain visible. Neither counts as a business-rule kill.
The Stryker native score counts timeouts as detected and excludes compile and runtime errors from its denominator.
The comparison preserves each tool native scoring semantics separately from the strict business-rule policy.
Imported reports lack verified snapshot binding. The comparison labels this limitation and never asserts matching source revisions.
This phase imports results from existing tools. It does not claim to implement or run PIT or Stryker.

## Acceptance and release

The engine must satisfy T01 through T15 separately for Java and TypeScript with real framework processes.
The agent feature must prove request creation, unapproved import, explicit review, tamper-sensitive digests, and report comparison.
`cargo test --locked` checks unit and integration contracts. Real framework acceptance must not silently skip unavailable dependencies.
`cargo run --locked -- validate examples/java/rules.json` and the TypeScript equivalent return 0.
`run` returns 1 with one kill and two survivors for each original refund fixture.
`improve` returns 0 with three kills and writes a separate test patch. Original project digests remain unchanged.
CI declares Linux and macOS results separately. A missing platform run remains unverified.
Six independent pilot projects and reserved historical defects are required before claiming comparative product benefit.
The supplied refund fixtures establish mechanics only.

## Terms and assumptions

A witness is an approved input and expected result. A mutant contains one deliberate source change.
A kill is a reproducible test failure on a confirmed mutant. An inferred rule remains a proposal until reviewed.
Rust and Maven are installed under `/private/tmp/mutate-tools/` for local verification.
The local JSON agent exchange is the initial AI integration. Hosted model execution requires a later explicit opt-in.
