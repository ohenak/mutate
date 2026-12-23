# Delivery status

The Rust implementation is integrated locally on `main`. The original prototype remains in `prototype/rulemut/`. Start with [the README](../../README.md).

## Delivered behavior

- Java/JUnit and TypeScript/Vitest business-rule mutation execution, stable baselines, independent witnesses, isolated observations, and severity policy.
- General function signatures supporting arbitrary parameter counts, optional Java `final` modifiers, typed parameters (`int`, `long`, `double`, `boolean`, `String` in Java; `number`, `boolean`, `string` in TypeScript), and typed or exception expectations.
- Seven AST-validated mutation operators: `omit_term`, `boundary`, `replace_return`, `negate_condition`, `swap_arithmetic`, `swap_logical`, and `remove_conditional`.
- Test improvement as a separate patch with revised-suite validation and protection of existing kills.
- Local AI request preparation (`agent prepare`), citation-bound import (`agent import`), optional live or command provider generation (`agent generate`), and explicit approval records (`agent approve`).
- PIT XML and Stryker JSON comparison (`compare`) with native score semantics kept separate from business-rule verdicts.
- Real-function validation benchmarks in [docs/validation/index.html](../validation/index.html), JSON schemas, an updated proposal, and macOS baseline and Phase 2 verification.

## Portfolio integration

### Phase 2 (general signatures, operators, and live AI providers)

Mode: nested. Both features followed `sd-delivery` and received independent `VERIFIED` verdicts.

| Feature | Branch | Gate | Verdict | Integrated revision | Blockers |
| --- | --- | --- | --- | --- | --- |
| Engine operators | feature/engine-operators | Merge gate | VERIFIED | c1e08e3 | None |
| Agent provider | feature/agent-provider | Re-reviewed merge gate | VERIFIED | 8741c00 | None |

Integration order: `engine-operators`, then `agent-provider`. The rebase of `feature/agent-provider` preserved its stable patch ID (`a331cf9467b2092e854c8fa3b56978be18311b4b`). After wiring `rulemut::validate_rule_json` and fixing error-body secret scrubbing order, `feature/agent-provider` passed independent review and 14 `agent_workflow` tests. All pre-merge claim checks exited 0 with `conflicts: 0`.

Merged executable revision: `257b35373e04f1d3bd4fce57ceaeac2302c159cf`. See [the decision log](decisions.tsv) and [checkpoint](checkpoint.yaml). No remote push, package publication, or deployment occurred.

### Phase 1 (initial engine and local agent workflow)

Mode: flat. Both initial features (`feature/engine` at `bd88f43`, `feature/agent-integration` at `541c894`) merged at `74735dd` and formatted at `2370640`.

## Verification

- **macOS Phase 1 baseline (`849650b`)**: `cargo test --locked -- --test-threads=1` passed 39 tests with 0 failures and 0 ignored in 25m18s. [Baseline evidence](baseline-macos.md).
- **macOS Phase 2 merged (`257b35373e04f1d3bd4fce57ceaeac2302c159cf`)**: `cargo fmt --check`, `cargo build --locked`, and `cargo test --locked -- --test-threads=1` passed **58 tests** with 0 failures and 0 ignored in 36m1s (8 `lib`, 14 `agent_workflow`, 11 `engine_acceptance`, 5 `engine_execution`, 2 `engine_isolation`, 4 `engine_phase_regressions`, 6 `engine_review_regressions`, 8 `engine_validation`). Both `validate` CLI example commands exited 0 (3 rules, 3 mutants each).
- **Linux Phase 1 (`74735dd`)**: Passed 39 serial tests in 306.53s.
- **Linux Phase 2 (`661671056a14f905bb3589f996a821fc327fa818` on `main`)**: GitHub Actions run [51303862609](https://github.com/ohenak/mutate/actions/runs/51303862609) succeeded. Its job `test (ubuntu-latest)` ran `cargo test --locked -- --test-threads=1` and passed **58 tests** with 0 failures and 0 ignored. Its job `test (macos-latest)` also succeeded. This run predates the T05, T06, and T14 checks in `tests/release_gaps.rs`.

## Scope limits

Non-loopback live AI provider endpoints require explicit `--allow-external-send` consent. Temporary project copies are not security sandboxes. Conventional tools (`compare`) import PIT XML or Stryker JSON reports and do not launch PIT or Stryker automatically. Six independent pilot projects and reserved historical defects remain required before claiming comparative product benefit.
