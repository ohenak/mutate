# Phase 2 implementation contract

Document mode: Reference.

This contract extends [contract.md](contract.md) for general signatures, additional operators, and optional live AI providers. All version 1 plans and commands remain valid.

## Feature ownership

| Feature | Owned paths |
| --- | --- |
| engine-operators | `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/plan.rs`, `src/engine.rs`, `src/policy.rs`, `src/evidence.rs`, `src/workspace.rs`, `src/adapters/`, `tests/engine*.rs`, `docs/engine/` |
| agent-provider | `src/main.rs`, `src/agent/`, `tests/agent*.rs`, `examples/`, `README.md`, `README.html`, `docs/_plan/business_rule_mutation_testing_proposal.html`, `docs/agent-integration/` |

The `engine-operators` feature owns `src/lib.rs` and `src/plan.rs`. It exports `validate_rule_json(&serde_json::Value) -> Result<(), String>`.

## General signatures and types

Version 1 plans accept arbitrary parameter counts when `rule.args.len()` equals the function parameter count.

- Java targets require `public static <ReturnType> <name>(...)` on a top-level class.
- Java parameters allow an optional `final` modifier.
- Java supports `int`, `long`, `double`, `boolean`, and `String` for parameters and return values.
- TypeScript targets require `export function <name>(...): <ReturnType>` at top-level program scope.
- TypeScript supports `number`, `boolean`, and `string` for parameters and return values.
- Each element in `rule.args` must match its parameter type.
- Expected values accept `"limit"`, a typed return value, or `{"exception": "<Type>", "message": "<Text>"}`.

Unsupported types, variadic parameters, optional parameters, and type mismatches fail validation with exit code 2.

## Expanded mutation operators

Every operator must match one AST node inside the target function and re-parse without Tree-sitter errors.

| Operator | Source node | Allowed replacement |
| --- | --- | --- |
| `omit_term` | Binary `-` or `+` expression | Exact left operand (or right operand for `+`) |
| `boundary` | Binary `<`, `<=`, `>`, or `>=` | Paired strict or inclusive operator (`<` with `<=`, `>` with `>=`) |
| `replace_return` | `return <expr>;` | `return <target>;` using an in-scope name or compatible literal |
| `negate_condition` | Comparison, boolean literal, or `!expr` | Logical negation (`==` with `!=`, `===` with `!==`, `>` with `<=`, `<` with `>=`, `true` with `false`, `!expr` with `expr`) |
| `swap_arithmetic` | Binary `+`, `-`, `*`, `/`, or `%` | Swapped operator (`+` with `-`, `*` with `/`, `%` with `*` or `/`) |
| `swap_logical` | Binary `&&` or `||` | Paired logical operator (`&&` with `||`) |
| `remove_conditional` | Condition expression of `if` statement | `true` or `false` |

## Optional live AI provider

The CLI adds `rulemut agent generate <request.json> --provider <name> --out <proposals.json>`.

- Supported `--provider` values are `openai`, `anthropic`, `gemini`, and `command`.
- Options include `--model`, `--endpoint`, `--api-key-env`, `--provider-cmd`, `--timeout-seconds`, and `--allow-external-send`.
- Non-loopback remote endpoints require `--allow-external-send`. Loopback hosts (`127.0.0.1`, `localhost`, `[::1]`) and `command` run locally without `--allow-external-send`.
- API keys come from environment variables and never pass in process arguments or output files.
- Output runs through `import` citation and schema checks and forces `approved: false` on every candidate.
- Output preserves the `proposals.json` schema required by `agent approve`.
