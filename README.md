# Rulemut

Rulemut combines approved business-rule mutations with imported PIT or Stryker results. The Rust engine supports Java/JUnit and TypeScript/Vitest. The prototype remains in `prototype/rulemut/`.

## Run the examples

Install Rust stable, Java 17+, Maven 3.9+, and Node 24. Prepare trusted dependencies:

```sh
(cd examples/java && mvn test)
(cd examples/typescript && npm ci && npm test && npm run typecheck)
cargo test --locked -- --test-threads=1
cargo run --locked -- validate examples/java/rules.json
cargo run --locked -- run examples/java/rules.json --out /tmp/refund-before
cargo run --locked -- improve examples/java/rules.json --out /tmp/refund-improved
```

The framework acceptance tests run serially to limit machine load.

Use fresh output paths. The initial refund suite should kill one mutant and miss two. Repeat commands with `examples/typescript/rules.json`. A policy failure returns 1. Invalid input returns 2, unreliable evidence returns 3, and an original rule violation returns 4. Verify the final engine acceptance evidence before relying on these examples in CI.

## Supported signatures and operators

Version 1 plans support arbitrary parameter counts when `rule.args` matches the function parameter count. Java targets accept `public static` methods with `int`, `long`, `double`, `boolean`, or `String` types and optional `final` parameters. TypeScript targets accept top-level exported functions with `number`, `boolean`, or `string` types. Expected results accept `"limit"`, a typed return value, or an exception object with `exception` and `message` fields.

The engine supports seven AST operators: `omit_term`, `boundary`, `replace_return`, `negate_condition`, `swap_arithmetic`, `swap_logical`, and `remove_conditional`.

## Generate rules with a provider

For the first CLI release, the specified codebase is the one module and the one function that the plan names. Rulemut does not discover modules or functions automatically. A person approves each rule before the engine uses it.

### 1. Prepare a request

```sh
cargo run --locked -- agent prepare examples/java/rules.json --out /tmp/request.json
```

The request contains the source file from the `module` field of the plan. The `rules` array of that plan can be empty.

To add a business document as extra evidence, add `--document examples/refund-business.md`. You can repeat this option.

### 2. Generate candidates

Select one provider:

| Provider | Names | API key variable | Default API model | Subscription CLI |
| --- | --- | --- | --- | --- |
| GPT | `gpt`, `openai` | `OPENAI_API_KEY` | `gpt-6-luna` | `codex` |
| Claude | `claude`, `anthropic` | `ANTHROPIC_API_KEY` | `claude-sonnet-5-6` | Not released |
| Grok | `grok` | `XAI_API_KEY` | `grok-4.7` | `grok` |
| Gemini | `gemini` | `GEMINI_API_KEY` | `gemini-3.5-flash-lite` | None |
| Local command | `command` | None | None | None |

Vendors retire models. If the vendor rejects the default model, give a current model with `--model`.

**Caution:** `--allow-external-send` sends the source, the plan, and the documents to the vendor. Get permission from the code owner first.

#### Use an API key

Set the key variable, and then run the command:

```sh
export ANTHROPIC_API_KEY='<key>'
cargo run --locked -- agent generate /tmp/request.json --provider claude --model claude-sonnet-5-6 --allow-external-send --out /tmp/proposals.json
```

The vendor bills API use separately from a subscription.

#### Use a subscription

Install the vendor CLI and sign in one time:

| Provider | Install page | Sign-in command |
| --- | --- | --- |
| GPT | <https://learn.chatgpt.com/docs/codex/cli> | `codex login` |
| Grok | <https://docs.grok.com/build/overview> | `grok login` |

Do not release the Claude subscription path while `OD-01` is open. The Claude API-key path can stay.

Then add `--auth subscription`:

```sh
cargo run --locked -- agent generate /tmp/request.json --provider gpt --auth subscription --timeout-seconds 300 --allow-external-send --out /tmp/proposals.json
```

The vendor CLI selects its own model unless you give `--model`. The default timeout is 300 seconds for an API run and a subscription run. The default timeout is 60 seconds for a command run.

Rulemut starts the vendor CLI in a temporary directory and removes the API key variables of that vendor. It does not read vendor credential files.

These limits apply to subscription runs:

- Automated tests use local doubles. No test ran a real vendor CLI.
- Codex can read local files in its read-only sandbox, and it loads your Codex configuration. Use trusted source only.
- The Claude subscription path is not released while `OD-01` is open.
- Grok has no documented status command. An `api_key` in your Grok configuration overrides the login and can cause API charges.
- Grok can use tools, and it saves each run in its local session history.
- Vendor terms can restrict this use. Read the terms for your plan.

#### Import a response manually

Give `/tmp/request.json` to a provider yourself, and save the JSON response. Then import the response:

```sh
cargo run --locked -- agent import /tmp/response.json --request /tmp/request.json --out /tmp/proposals.json
```

The import command makes no network call.

#### Correct a rejected response

Rulemut rejects the complete set if one candidate does not apply to the source. It saves the JSON answer in `<proposals.json>.rejected.json`. Correct that file, and then run `agent import`.

### 3. Approve rules

Read the rule, the witness, the citations, and the uncertainty in the proposals file. A provider can describe a current defect as a rule, so compare each rule with the intended behavior.

Approve each correct rule by its ID:

```sh
cargo run --locked -- agent approve /tmp/proposals.json --id RF-01 --reviewer 'Rule owner' --out /tmp/approval.json
```

Each candidate keeps `approved: false` until you run this command. The approval record contains digests and the reviewer name that you give. It does not authenticate the reviewer.

### 4. Run the mutation test

```sh
cargo run --locked -- agent test /tmp/proposals.json --approval /tmp/approval.json --plan examples/java/approved-rules.json --out /tmp/approved-report
```

Repeat `--approval` for each approved rule. Put the plan in the same directory as the original plan, because the module path is relative to the plan.

If the plan file does not exist, this command writes it. If the plan file exists, it must contain exactly the approved rules. The engine then applies its built-in operators and writes `report.json`. The exit codes are the same as for `run`.

To write the plan without a test run, use `agent assemble`:

```sh
cargo run --locked -- agent assemble /tmp/proposals.json --approval /tmp/approval.json --out examples/java/approved-rules.json
```

### Add another provider

**OpenAI-compatible endpoint.** Give the endpoint, the name of the key variable, and the model:

```sh
cargo run --locked -- agent generate /tmp/request.json --provider openai --endpoint http://127.0.0.1:8080/v1/chat/completions --api-key-env LOCAL_LLM_KEY --model local-model --out /tmp/proposals-endpoint.json
```

A loopback endpoint (`127.0.0.1`, `localhost`, or `[::1]`) does not need `--allow-external-send`. All other endpoints need it.

**Command.** Give a command that reads the request JSON on standard input and writes the response JSON on standard output. The `instructions` field of the request defines the response format. This example replays a saved response:

```sh
cargo run --locked -- agent generate /tmp/request.json --provider command --provider-cmd 'cat > /dev/null; cat /tmp/response.json' --timeout-seconds 30 --out /tmp/proposals-command.json
```

Use a wrapper script to call another API or another vendor CLI. Rulemut cannot control where a command sends data.

**New named provider.** Change the source:

1. Add the name, endpoint, key variable, and default model in `src/agent/provider.rs`.
2. Add the request payload and the answer extraction in the same file.
3. Add a loopback test in `tests/agent_providers.rs`.
4. Add the official sources to `docs/providers/provider-evidence.md`.

## Compare conventional mutation results

```sh
cargo run --locked -- compare --rules /tmp/refund-before/report.json --stryker mutation.json --out /tmp/comparison.json
# Or replace --stryker with --pit and a PIT XML report.
```

The comparison preserves the business report. Conventional timeouts contribute to the conventional score, but never establish a business-rule kill. Imported reports have no verified source-revision binding. This command imports reports; it does not run PIT or Stryker.

## Limits

Run trusted projects only. Temporary copies are not security sandboxes. Linux and macOS acceptance must be recorded separately. The refund examples demonstrate mechanics, not comparative product value. Six independent pilot projects and historical defects remain required for that claim. Remote endpoints and subscription runs require `--allow-external-send`. User authentication and automatic rule approval are outside this implementation.
