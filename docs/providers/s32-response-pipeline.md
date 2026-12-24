# S32 response pipeline record

Document mode: Investigation.

This record reads the code at commit `d4790e845ac1af3e0479cce38d9711decc476c31`.
This record changes no code and no test.
Each fact has a file and line citation.
Each claim is labeled as read in the code or quoted from the specification.
If the code does not show a step, this record says that the record does not show that step.

## S32 statement and listed steps

Quoted from the specification: the S32 title is "One response pipeline".
Citation: `docs/providers/specification.yaml:191-192`.

Quoted from the specification: "API, subscription, command, and import responses pass the same strict checks, and each candidate gets approved false."
Citation: `docs/providers/specification.yaml:193`.

Quoted from the specification: S32 implements `R21` and `R16`.
Citation: `docs/providers/specification.yaml:194`.

Quoted from the specification: the five listed steps are:

1. Extract the answer text from the transport envelope.
2. Remove one surrounding code fence.
3. Reject duplicate JSON keys, unknown fields, and unbound citations.
4. Set approved false in each rule.
5. Write proposals.json version 1.

Citation: `docs/providers/specification.yaml:195-200`.

## Shared entry to the checks

Read in the code: `execute` sends the `generate` command to `provider::generate`.
Citation: `src/agent/mod.rs:436-437`.

Read in the code: `generate` gets one `answer` string from the command path, the subscription path, or the API path.
Citation: `src/agent/provider.rs:812-850`.

Read in the code: after `generate` has the answer text, it calls `parse_response` and then `build_proposals`.
Citation: `src/agent/provider.rs:858-859`.

Read in the code: the `import` command reads the input file as text, then calls `parse_response` and then `build_proposals`.
Citation: `src/agent/mod.rs:477-480`.

Read in the code: `parse_response` calls `strip_code_fence` and then `parse_unique_bytes`.
Citation: `src/agent/mod.rs:282-284`.

Read in the code: `build_proposals` calls `check_request`, checks the response fields, checks `schema_version` 1, calls `candidates`, calls `check_source`, sets `approved` false in each rule, and returns a proposals object.
Citation: `src/agent/mod.rs:294-315`.

Read in the code: the API path, the subscription path, the command path, and the import path all reach `parse_response` and `build_proposals`.
Citation: `src/agent/provider.rs:858-859`, `src/agent/mod.rs:479-480`.

## Extract the answer text from the transport envelope

Quoted from the specification: step 1 is "Extract the answer text from the transport envelope."
Citation: `docs/providers/specification.yaml:196`.

### API responses

Read in the code: `run_http_provider` parses the HTTP body with `parse_unique_bytes` and then calls `extract_provider_text`.
Citation: `src/agent/provider.rs:546-548`.

Read in the code: for OpenAI and Grok, `extract_provider_text` reads `choices[0].message.content` as text.
Citation: `src/agent/provider.rs:422-424`.

Read in the code: for Anthropic, `extract_provider_text` reads the first `content` block with `type` equal to `text`, and it reads the `text` field of that block.
Citation: `src/agent/provider.rs:425-432`.

Read in the code: for Gemini, `extract_provider_text` reads `candidates[0].content.parts[0].text`.
Citation: `src/agent/provider.rs:434-436`.

Read in the code: `extract_provider_text` returns an error when `choices[0].finish_reason` equals `length` or when `stop_reason` equals `max_tokens`.
Citation: `src/agent/provider.rs:416-419`.

Read in the code: the API path shows extraction of the answer text from the HTTP JSON envelope.
Citation: `src/agent/provider.rs:546-548`, `src/agent/provider.rs:415-438`.

### Subscription responses

Read in the code: for OpenAI subscription, `run_subscription` returns the content of the answer file.
Citation: `src/agent/provider.rs:763-764`.

The record does not show that the OpenAI subscription path extracts the answer text from a JSON transport envelope.
Citation: `src/agent/provider.rs:763-764`.

Read in the code: for Anthropic and Grok subscription, `run_subscription` parses standard output with `parse_unique_bytes`.
Citation: `src/agent/provider.rs:766-767`.

Read in the code: for Anthropic subscription, the code uses the `result` field when `is_error` is false.
Citation: `src/agent/provider.rs:768-772`.

Read in the code: for Grok subscription, the code uses the `text` field, and it returns an error when `stopReason` equals `max_tokens`.
Citation: `src/agent/provider.rs:773-777`.

Read in the code: Anthropic and Grok subscription paths read the answer text from a named field of the JSON envelope.
Citation: `src/agent/provider.rs:766-782`.

### Command responses

Read in the code: `run_command_provider` returns standard output as UTF-8 text.
Citation: `src/agent/provider.rs:631-632`.

The record does not show that the command path extracts the answer text from a transport envelope.
Citation: `src/agent/provider.rs:610-632`.

### Import responses

Read in the code: the `import` command reads the input file as text and passes that text to `parse_response`.
Citation: `src/agent/mod.rs:479`.

The record does not show that the import path extracts the answer text from a transport envelope.
Citation: `src/agent/mod.rs:477-480`.

## Remove one surrounding code fence

Quoted from the specification: step 2 is "Remove one surrounding code fence."
Citation: `docs/providers/specification.yaml:197`.

Read in the code: `parse_response` calls `strip_code_fence` one time.
Citation: `src/agent/mod.rs:282-284`.

Read in the code: `strip_code_fence` trims the text.
Citation: `src/agent/mod.rs:286-287`.

Read in the code: `strip_code_fence` then applies `strip_prefix("```")` one time, `split_once('\n')` one time, and `strip_suffix("```")` one time.
Citation: `src/agent/mod.rs:288-291`.

Read in the code: when those three operations succeed, `strip_code_fence` returns the trimmed inner text.
Citation: `src/agent/mod.rs:292`.

Read in the code: when any of those three operations fails, `strip_code_fence` returns the trimmed original text.
Citation: `src/agent/mod.rs:292`.

Read in the code: `strip_code_fence` has no loop and no second call to itself.
Citation: `src/agent/mod.rs:286-293`.

Read in the code: the four response paths reach this one `strip_code_fence` call through `parse_response`.
Citation: `src/agent/provider.rs:858`, `src/agent/mod.rs:479`, `src/agent/mod.rs:282-284`.

The record does not show a second fence removal.
Citation: `src/agent/mod.rs:286-293`.

Read in the code: the prefix that the function removes is the three-character string ```` ``` ````.
Citation: `src/agent/mod.rs:289`.

The record does not show a check that the character after those three backticks is not a backtick.
Citation: `src/agent/mod.rs:288-291`.

Read in the code: `split_once('\n')` discards the remainder of the first line after the prefix.
Citation: `src/agent/mod.rs:290`.

## Reject duplicate JSON keys, unknown fields, and unbound citations

Quoted from the specification: step 3 is "Reject duplicate JSON keys, unknown fields, and unbound citations."
Citation: `docs/providers/specification.yaml:198`.

### Duplicate JSON keys

Read in the code: `parse_unique_bytes` deserializes with the `Unique` visitor.
Citation: `src/agent/mod.rs:91-94`.

Read in the code: `Unique` `visit_map` returns the error `duplicate key` when a key is already present.
Citation: `src/agent/mod.rs:12-17`.

Read in the code: `Unique` `visit_map` deserializes each value as `Unique`, and `visit_seq` deserializes each element as `Unique`.
Citation: `src/agent/mod.rs:14`, `src/agent/mod.rs:21-26`.

Read in the code: `parse_response` parses the text after fence removal with `parse_unique_bytes`.
Citation: `src/agent/mod.rs:282-284`.

Read in the code: the API path parses the HTTP envelope with `parse_unique_bytes` before text extraction.
Citation: `src/agent/provider.rs:546-548`.

Read in the code: the Anthropic and Grok subscription paths parse the JSON envelope with `parse_unique_bytes` before they read the answer field.
Citation: `src/agent/provider.rs:766-767`.

The record does not show a `parse_unique_bytes` call on the OpenAI subscription answer file before `parse_response`.
Citation: `src/agent/provider.rs:763-764`, `src/agent/provider.rs:858`.

The record does not show a `parse_unique_bytes` call on command standard output before `parse_response`.
Citation: `src/agent/provider.rs:631-632`, `src/agent/provider.rs:858`.

Read in the code: after the answer text exists, each of the four paths rejects duplicate JSON keys in that text through `parse_response`.
Citation: `src/agent/mod.rs:282-284`, `src/agent/provider.rs:858`, `src/agent/mod.rs:479`.

### Unknown fields

Read in the code: `fields` returns `missing or unknown fields` when the object length is not equal to the name list length, or when a required name is absent.
Citation: `src/agent/mod.rs:142-147`.

Read in the code: `build_proposals` requires the response object to have exactly `schema_version` and `candidates`.
Citation: `src/agent/mod.rs:296`.

Read in the code: `candidates` requires each candidate to have exactly `rule`, `rationale`, `uncertainty`, and `citations`.
Citation: `src/agent/mod.rs:161`.

Read in the code: `candidates` requires each citation to have exactly `path` and `digest`.
Citation: `src/agent/mod.rs:173`.

Read in the code: `candidates` calls `validate_rule` on each rule.
Citation: `src/agent/mod.rs:162`.

Read in the code: `validate_rule` calls `rulemut::validate_rule_json`.
Citation: `src/agent/mod.rs:813-814`.

Read in the code: `validate_rule_json` deserializes the rule as `Rule`.
Citation: `src/plan.rs:958-959`.

Read in the code: `Rule` has `deny_unknown_fields`.
Citation: `src/plan.rs:31-32`.

Read in the code: `Rule` fields are `id`, `severity`, `before`, `after`, `args`, `expected`, `approved`, and `operator`.
Citation: `src/plan.rs:33-42`.

Read in the code: the four response paths reach these unknown-field checks through `build_proposals`.
Citation: `src/agent/provider.rs:858-859`, `src/agent/mod.rs:480`, `src/agent/mod.rs:294-300`.

### Unbound citations

Read in the code: a citation is bound when `path` and `digest` equal the same fields of `source_ref`, or of one request document.
Citation: `src/agent/mod.rs:176-179`.

Read in the code: when a citation is not bound, `candidates` returns `citation not bound to the request source or documents`.
Citation: `src/agent/mod.rs:177-180`.

Read in the code: `candidates` requires a non-empty citations array.
Citation: `src/agent/mod.rs:168-171`.

Read in the code: the four response paths reach this citation check through `build_proposals`.
Citation: `src/agent/mod.rs:300`, `src/agent/provider.rs:859`, `src/agent/mod.rs:480`.

## Set approved false in each rule

Quoted from the specification: step 4 is "Set approved false in each rule."
Citation: `docs/providers/specification.yaml:199`.

Quoted from the specification: the S32 statement says that each candidate gets approved false.
Citation: `docs/providers/specification.yaml:193`.

Read in the code: after `check_source`, `build_proposals` copies the candidates array.
Citation: `src/agent/mod.rs:301-305`.

Read in the code: for each candidate, `build_proposals` sets `rule.approved` to false.
Citation: `src/agent/mod.rs:306-308`.

Read in the code: `validate_rule_json` requires `approved` to deserialize as a boolean.
Citation: `src/plan.rs:40`, `src/plan.rs:958-959`.

The record does not show that `validate_rule_json` rejects a rule when `approved` is true.
Citation: `src/plan.rs:958-1001`.

Read in the code: `build_proposals` sets `approved` false after the candidate checks.
Citation: `src/agent/mod.rs:300-308`.

Read in the code: the four response paths reach this assignment through `build_proposals`.
Citation: `src/agent/provider.rs:859`, `src/agent/mod.rs:480`, `src/agent/mod.rs:306-308`.

## Write proposals.json version 1

Quoted from the specification: step 5 is "Write proposals.json version 1."
Citation: `docs/providers/specification.yaml:200`.

Read in the code: `build_proposals` returns an object with `schema_version` 1.
Citation: `src/agent/mod.rs:309-315`.

Read in the code: that object also contains `request`, `request_digest`, `documents`, and `candidates`.
Citation: `src/agent/mod.rs:309-315`.

Read in the code: `generate` writes the proposals object to `parsed.out`.
Citation: `src/agent/provider.rs:861`.

Read in the code: `parsed.out` is the `--out` value.
Citation: `src/agent/provider.rs:211`, `src/agent/provider.rs:252`.

Read in the code: the `import` command writes the proposals object to `--out`.
Citation: `src/agent/mod.rs:440`, `src/agent/mod.rs:481`.

Read in the code: `save` writes pretty JSON to the given path and creates a new file.
Citation: `src/agent/mod.rs:99-101`, `src/agent/mod.rs:103-108`.

The record does not show that the code requires the output file name to be `proposals.json`.
Citation: `src/agent/provider.rs:861`, `src/agent/mod.rs:481`.

Read in the code: the written object has `schema_version` 1.
Citation: `src/agent/mod.rs:310`.

## Mismatch between the code and the S32 steps

Quoted from the specification: S32 lists five steps for API, subscription, command, and import responses.
Citation: `docs/providers/specification.yaml:193-200`.

### Step 1

Read in the code: the API path extracts the answer text from the HTTP JSON envelope.
Citation: `src/agent/provider.rs:546-548`.

Read in the code: the Anthropic subscription path extracts the `result` field from the JSON envelope.
Citation: `src/agent/provider.rs:766-772`.

Read in the code: the Grok subscription path extracts the `text` field from the JSON envelope.
Citation: `src/agent/provider.rs:766-777`.

The record does not show that the OpenAI subscription path extracts the answer text from a transport envelope.
Citation: `src/agent/provider.rs:763-764`.

The record does not show that the command path extracts the answer text from a transport envelope.
Citation: `src/agent/provider.rs:631-632`.

The record does not show that the import path extracts the answer text from a transport envelope.
Citation: `src/agent/mod.rs:479`.

This is a mismatch with S32 step 1 for the OpenAI subscription path, the command path, and the import path.
Citation: `docs/providers/specification.yaml:196`, `src/agent/provider.rs:763-764`, `src/agent/provider.rs:631-632`, `src/agent/mod.rs:479`.

### Step 2

Read in the code: `parse_response` removes one surrounding code fence when the trimmed text starts with ```` ``` ````, contains a newline after that prefix, and the inner text ends with ```` ``` ````.
Citation: `src/agent/mod.rs:282-292`.

Read in the code: the function does not remove a second fence.
Citation: `src/agent/mod.rs:286-293`.

Read in the code: when that fence pattern is absent, the function returns the trimmed text and the parse continues.
Citation: `src/agent/mod.rs:292`, `src/agent/mod.rs:282-284`.

The record does not show a mismatch with the "only one" removal, because the code shows one prefix removal and one suffix removal.
Citation: `src/agent/mod.rs:288-291`.

### Step 3

Read in the code: after the answer text exists, `parse_response` and `build_proposals` reject duplicate JSON keys, unknown fields, and unbound citations.
Citation: `src/agent/mod.rs:282-284`, `src/agent/mod.rs:12-17`, `src/agent/mod.rs:142-147`, `src/agent/mod.rs:177-180`, `src/plan.rs:31-32`.

The record does not show a mismatch with S32 step 3 on the shared path after the answer text exists.
Citation: `src/agent/provider.rs:858-859`, `src/agent/mod.rs:479-480`.

### Step 4

Read in the code: `build_proposals` sets `approved` false in each rule.
Citation: `src/agent/mod.rs:306-308`.

The record does not show a mismatch with S32 step 4.
Citation: `docs/providers/specification.yaml:199`, `src/agent/mod.rs:306-308`.

### Step 5

Read in the code: the written proposals object has `schema_version` 1.
Citation: `src/agent/mod.rs:309-315`.

The record does not show that the code writes a file with the name `proposals.json`.
Citation: `src/agent/provider.rs:861`, `src/agent/mod.rs:481`.

This is a mismatch with the S32 step 5 file name. The code writes the `--out` path.
Citation: `docs/providers/specification.yaml:200`, `src/agent/provider.rs:211`, `src/agent/mod.rs:440`.

### Shared checks after the answer text

Read in the code: the API path, the subscription path, the command path, and the import path call the same `parse_response` and `build_proposals` functions after the answer text exists.
Citation: `src/agent/provider.rs:858-859`, `src/agent/mod.rs:479-480`.

Read in the code: `build_proposals` also requires response `schema_version` 1 and runs `check_source`.
Citation: `src/agent/mod.rs:297-301`.

These two checks are not in the five S32 steps.
Citation: `docs/providers/specification.yaml:195-200`.

## Open items

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
