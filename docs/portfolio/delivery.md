# Delivery status

The Rust implementation is integrated locally on `main`. The original prototype is retained in `prototype/rulemut/`. Start with [the README](../../README.md).

## Delivered behavior

- Java/JUnit and TypeScript/Vitest business-rule mutation execution, stable baselines, independent witnesses, isolated observations, and severity policy.
- Strict plans, syntax-aware mutation targets, reproducible evidence, and explicit invalid or incomplete outcomes.
- Test improvement as a separate patch, with revised-suite validation and protection of existing kills.
- Local AI request preparation, citation-bound proposal import, and explicit approval records.
- PIT XML and Stryker JSON comparison with native score semantics kept separate from business-rule verdicts.
- Example projects, JSON schemas, an updated proposal, and Linux/macOS CI configuration.

## Portfolio integration

Mode: flat. Both features followed `sd-delivery` and received independent `VERIFIED` verdicts.

| Feature | Branch | Reviewed revision | Integrated revision | Gate | Blockers |
| --- | --- | --- | --- | --- | --- |
| Engine | feature/engine | 3a34b9a | bd88f43 | VERIFIED | None |
| Agent integration | feature/agent-integration | 9388970 | 541c894 | VERIFIED | None |

Integration order: engine, then agent integration. Both clean rebases preserved their stable aggregate patch IDs. The final pre-merge claim check exited 0 with `conflicts: 0`. No unmerged features remain; the checker requires at least one branch and was therefore not invoked with an empty list.

The merged source revision is `74735dda176ac1a14cfd0d18c8b5198784cfc2cc`. A subsequent formatting-only commit, `2370640`, passed independent review: all five changed files match rustfmt output byte for byte. Portfolio documentation does not change executable source. See [the decision log](decisions.tsv) and [checkpoint](checkpoint.yaml). No remote push, package publication, or deployment occurred.

## Verification

The pre-merge combined Linux suite passed 39 top-level tests, including T01–T15 for both languages. An independent reviewer checked snapshot contents and reran focused regressions. [Evidence](linux-verification/REPORT.md).

Final merged-base verification passed all **39 tests** with serial execution in 306.53 seconds. The formatting revision then passed 14 focused tests, a locked build, and both actual CLI plan validations. Each example reported three rules and three mutants. [Final verification evidence](merged-verification/REPORT.md).

The macOS parallel full run encountered baseline process timeouts. A serial rerun recorded three library and seven acceptance passes, including the complete patch workflow, but its log has no final suite result. The full macOS matrix remains unverified. Focused macOS regression checks passed, including the final Vitest cache change. [Engine evidence](../engine/acceptance-evidence.md).

## Scope limits

AI interaction is a local JSON exchange; there is no hosted model provider. Conventional tools are report imports, not automatic PIT/Stryker launchers. The initial executable target supports the documented three-integer Java and TypeScript functions. Temporary project copies are not security sandboxes. Production pilot repositories and held-out historical defects were not supplied, so these results establish implementation behavior, not comparative product benefit.
