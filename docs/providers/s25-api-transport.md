# S25 API transport

Document mode: Investigation record.

Basis commit: `d4790e845ac1af3e0479cce38d9711decc476c31`.

This record answers specification item S25. It changes no code.

Each claim has one label: measured, read in the code, quoted from the record, or inferred.

## Question

Does the code use the S25 API transport values?

The done check is a cited answer for each S25 field.

## S25 quote

Quoted from the record: `docs/providers/specification.yaml:71-107` holds S25.

Quoted from the record: line 71 is `  - id: S25`.

Quoted from the record: line 107 is `    endpoint_rule: The current loopback and non-loopback rules stay unchanged.`

Quoted from the record: line 108 is empty.

The exact quote follows.

```
  - id: S25
    title: API transport
    statement: Each named API provider uses the listed endpoint, key variable, key header, default model, and response field.
    implements: [R16, R17, R25]
    providers:
      openai:
        endpoint: https://api.openai.com/v1/chat/completions
        key_env: OPENAI_API_KEY
        header: "Authorization: Bearer <key>"
        default_model: gpt-6-luna
        text_field: choices[0].message.content
        truncation_field: choices[0].finish_reason equals length
      anthropic:
        endpoint: https://api.anthropic.com/v1/messages
        key_env: ANTHROPIC_API_KEY
        header: "x-api-key: <key> and anthropic-version: 2023-06-01"
        default_model: claude-sonnet-5-6
        max_tokens: 16000
        text_field: First content block with type text
        truncation_field: stop_reason equals max_tokens
      grok:
        endpoint: https://api.grok.com/v1/chat/completions
        key_env: XAI_API_KEY
        header: "Authorization: Bearer <key>"
        default_model: grok-4.7
        text_field: choices[0].message.content
        truncation_field: choices[0].finish_reason equals length
      gemini:
        endpoint: https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent
        key_env: GEMINI_API_KEY
        header: "x-goog-api-key: <key>"
        default_model: gemini-3.5-flash-lite
        text_field: candidates[0].content.parts[0].text
    payload_rules:
      - The openai and grok payloads use one builder and omit temperature.
    options: [--model, --endpoint, --api-key-env, --timeout-seconds, --allow-external-send]
    endpoint_rule: The current loopback and non-loopback rules stay unchanged.
```

## Overview

The code matches the listed S25 endpoints, key variables, default models, and text fields.

The code matches the listed truncation fields for openai, grok, and anthropic.

The anthropic payload sets `max_tokens` to 16000.

The openai and grok payloads use one builder and omit `temperature`.

`generate` accepts each listed option.

The loopback hosts match the earlier contract.

This record lists each difference after the six answers.

## Key concepts

Quoted from the record: S25 statement is "Each named API provider uses the listed endpoint, key variable, key header, default model, and response field." (`docs/providers/specification.yaml:73`)

Read in the code: `generate` sends an API request through `run_http_provider`. (`src/agent/provider.rs:832-849`)

Read in the code: `src/main.rs:10-14` routes `agent` to `agent::execute`.

Read in the code: `src/agent/mod.rs:436-437` routes `generate` to `provider::generate`.

## How it works

### 1. Named API providers

#### openai

Quoted from the record: S25 lists endpoint `https://api.openai.com/v1/chat/completions`. (`docs/providers/specification.yaml:77`)

Read in the code: `default_endpoint` returns that string. (`src/agent/provider.rs:48`)

Measured: a curl double captured `url = "https://api.openai.com/v1/chat/completions"`.

Quoted from the record: S25 lists key variable `OPENAI_API_KEY`. (`docs/providers/specification.yaml:78`)

Read in the code: `default_api_key_env` returns `OPENAI_API_KEY`. (`src/agent/provider.rs:60`)

Quoted from the record: S25 lists header `"Authorization: Bearer <key>"`. (`docs/providers/specification.yaml:79`)

Read in the code: the openai arm writes `Authorization: Bearer {key}` when a key is present. (`src/agent/provider.rs:458-461`)

Measured: a loopback run with `OPENAI_API_KEY=sentinel-openai` sent `Authorization: Bearer sentinel-openai`.

Quoted from the record: S25 lists default model `gpt-6-luna`. (`docs/providers/specification.yaml:80`)

Read in the code: `default_model` returns `gpt-6-luna`. (`src/agent/provider.rs:38`)

Measured: the loopback openai body used `"model": "gpt-6-luna"`.

Quoted from the record: S25 lists text field `choices[0].message.content`. (`docs/providers/specification.yaml:81`)

Read in the code: openai reads `envelope["choices"][0]["message"]["content"]`. (`src/agent/provider.rs:422-424`)

Measured: a loopback reply with that field produced a proposals file.

Read in the code: alias `gpt` maps to `OpenAi`. (`src/agent/provider.rs:25`)

Measured: a loopback `gpt` run used the same header and model as `openai`.

#### anthropic

Quoted from the record: S25 lists endpoint `https://api.anthropic.com/v1/messages`. (`docs/providers/specification.yaml:84`)

Read in the code: `default_endpoint` returns that string. (`src/agent/provider.rs:49`)

Measured: a curl double captured `url = "https://api.anthropic.com/v1/messages"`.

Quoted from the record: S25 lists key variable `ANTHROPIC_API_KEY`. (`docs/providers/specification.yaml:85`)

Read in the code: `default_api_key_env` returns `ANTHROPIC_API_KEY`. (`src/agent/provider.rs:61`)

Quoted from the record: S25 lists header `"x-api-key: <key> and anthropic-version: 2023-06-01"`. (`docs/providers/specification.yaml:86`)

Read in the code: the anthropic arm always writes `anthropic-version: 2023-06-01`. (`src/agent/provider.rs:463-464`)

Read in the code: the same arm writes `x-api-key: {key}` when a key is present. (`src/agent/provider.rs:465-467`)

Measured: a loopback run sent `x-api-key: sentinel-anthropic` and `anthropic-version: 2023-06-01`.

Quoted from the record: S25 lists default model `claude-sonnet-5-6`. (`docs/providers/specification.yaml:87`)

Read in the code: `default_model` returns `claude-sonnet-5-6`. (`src/agent/provider.rs:39`)

Measured: the loopback anthropic body used `"model": "claude-sonnet-5-6"`.

Quoted from the record: S25 lists text field `First content block with type text`. (`docs/providers/specification.yaml:89`)

Read in the code: anthropic selects the first `content` block with `"type" == "text"`. (`src/agent/provider.rs:425-432`)

Measured: a loopback reply with that block produced a proposals file.

Read in the code: alias `claude` maps to `Anthropic`. (`src/agent/provider.rs:26`)

Measured: a loopback `claude` run used the same headers and model as `anthropic`.

#### grok

Quoted from the record: S25 lists endpoint `https://api.grok.com/v1/chat/completions`. (`docs/providers/specification.yaml:92`)

Read in the code: `default_endpoint` returns that string. (`src/agent/provider.rs:50`)

Measured: a curl double captured `url = "https://api.grok.com/v1/chat/completions"`.

Quoted from the record: S25 lists key variable `XAI_API_KEY`. (`docs/providers/specification.yaml:93`)

Read in the code: `default_api_key_env` returns `XAI_API_KEY`. (`src/agent/provider.rs:62`)

Quoted from the record: S25 lists header `"Authorization: Bearer <key>"`. (`docs/providers/specification.yaml:94`)

Read in the code: grok shares the openai header arm. (`src/agent/provider.rs:458-461`)

Measured: a loopback run with `XAI_API_KEY=sentinel-xai` sent `Authorization: Bearer sentinel-xai`.

Quoted from the record: S25 lists default model `grok-4.7`. (`docs/providers/specification.yaml:95`)

Read in the code: `default_model` returns `grok-4.7`. (`src/agent/provider.rs:40`)

Measured: the loopback grok body used `"model": "grok-4.7"`.

Quoted from the record: S25 lists text field `choices[0].message.content`. (`docs/providers/specification.yaml:96`)

Read in the code: grok shares the openai text path. (`src/agent/provider.rs:422-424`)

Measured: a loopback reply with that field produced a proposals file.

#### gemini

Quoted from the record: S25 lists endpoint `https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent`. (`docs/providers/specification.yaml:99`)

Read in the code: `default_endpoint` formats that URL with `model`. (`src/agent/provider.rs:51-53`)

Read in the code: `generate` uses `default_model` when `--model` is absent. (`src/agent/provider.rs:833-839`)

Measured: a curl double captured `url = "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.5-flash-lite:generateContent"`.

Quoted from the record: S25 lists key variable `GEMINI_API_KEY`. (`docs/providers/specification.yaml:100`)

Read in the code: `default_api_key_env` returns `GEMINI_API_KEY`. (`src/agent/provider.rs:63`)

Quoted from the record: S25 lists header `"x-goog-api-key: <key>"`. (`docs/providers/specification.yaml:101`)

Read in the code: the gemini arm writes `x-goog-api-key: {key}` when a key is present. (`src/agent/provider.rs:469-472`)

Measured: a loopback run sent `x-goog-api-key: sentinel-gemini`.

Quoted from the record: S25 lists default model `gemini-3.5-flash-lite`. (`docs/providers/specification.yaml:102`)

Read in the code: `default_model` returns `gemini-3.5-flash-lite`. (`src/agent/provider.rs:41`)

Measured: the curl double URL contained `gemini-3.5-flash-lite`.

Measured: the loopback gemini body had no `model` field.

Read in the code: the gemini payload has `system_instruction` and `contents`. (`src/agent/provider.rs:405-410`)

Quoted from the record: S25 lists text field `candidates[0].content.parts[0].text`. (`docs/providers/specification.yaml:103`)

Read in the code: gemini reads `envelope["candidates"][0]["content"]["parts"][0]["text"]`. (`src/agent/provider.rs:434-436`)

Measured: a loopback reply with that field produced a proposals file.

### 2. Truncation fields

Quoted from the record: S25 lists openai truncation `choices[0].finish_reason equals length`. (`docs/providers/specification.yaml:82`)

Quoted from the record: S25 lists grok truncation `choices[0].finish_reason equals length`. (`docs/providers/specification.yaml:97`)

Quoted from the record: S25 lists anthropic truncation `stop_reason equals max_tokens`. (`docs/providers/specification.yaml:90`)

Quoted from the record: S25 lists no gemini `truncation_field`. (`docs/providers/specification.yaml:98-103`)

Read in the code: `extract_provider_text` rejects `choices[0].finish_reason` equal to `length`. (`src/agent/provider.rs:416-419`)

Read in the code: the same check rejects `stop_reason` equal to `max_tokens`. (`src/agent/provider.rs:416-419`)

Read in the code: the check runs before the provider match. (`src/agent/provider.rs:416-421`)

Read in the code: the error text is `TRUNCATED`. (`src/agent/provider.rs:10-11`)

Measured: openai and grok loopback replies with `finish_reason` `length` exited 2.

Measured: an anthropic loopback reply with `stop_reason` `max_tokens` exited 2.

Measured: those three runs wrote no proposals file.

Measured: the error text was `the provider truncated the answer; use a smaller request or another --model`.

Read in the code: the code does not read `finishReason`. (`src/agent/provider.rs:415-438`)

Measured: a gemini loopback reply with `finishReason` `MAX_TOKENS` and valid text exited 0.

Measured: that gemini run wrote a proposals file.

Measured: a gemini loopback reply with top-level `stop_reason` `max_tokens` exited 2.

Measured: a gemini loopback reply with `choices[0].finish_reason` `length` exited 2.

The tests do not cover gemini truncation. (`tests/agent_workflow.rs:1530`)

Read in the code: `api_provider_rejects_a_truncated_answer` names openai, grok, and anthropic. (`tests/agent_workflow.rs:1530`)

### 3. Anthropic max_tokens

Quoted from the record: S25 lists anthropic `max_tokens: 16000`. (`docs/providers/specification.yaml:88`)

Read in the code: the anthropic payload sets `"max_tokens": 16000`. (`src/agent/provider.rs:397-399`)

Measured: the loopback anthropic body contained `"max_tokens": 16000`.

Read in the code: the test asserts `body["max_tokens"] == 16000` for `x-api-key`. (`tests/agent_workflow.rs:1508-1510`)

Measured: `api_provider_names_send_the_specified_request` passed.

### 4. Payload rule

Quoted from the record: S25 says "The openai and grok payloads use one builder and omit temperature." (`docs/providers/specification.yaml:105`)

Read in the code: `build_http_payload` uses one arm for `OpenAi | Grok`. (`src/agent/provider.rs:387-396`)

Read in the code: that arm writes `model` and `messages` only. (`src/agent/provider.rs:390-395`)

Read in the code: `src/agent/provider.rs` contains no `temperature` identifier.

Measured: openai and grok loopback bodies had keys `messages` and `model`.

Measured: those bodies had no `temperature` field.

Measured: anthropic and gemini loopback bodies also had no `temperature` field.

Read in the code: the test asserts `body.get("temperature") == None` for each API name. (`tests/agent_workflow.rs:1507`)

The test does not name the shared builder.

### 5. Listed options

Quoted from the record: S25 lists `[--model, --endpoint, --api-key-env, --timeout-seconds, --allow-external-send]`. (`docs/providers/specification.yaml:106`)

Read in the code: `parse_generate_args` accepts `--allow-external-send`. (`src/agent/provider.rs:167-172`)

Read in the code: `parse_generate_args` accepts `--model`. (`src/agent/provider.rs:182-184`)

Read in the code: `parse_generate_args` accepts `--endpoint`. (`src/agent/provider.rs:186-188`)

Read in the code: `parse_generate_args` accepts `--api-key-env`. (`src/agent/provider.rs:190-192`)

Read in the code: `parse_generate_args` accepts `--timeout-seconds`. (`src/agent/provider.rs:202-204`)

Measured: `--model custom-model` sent body model `custom-model` and exited 0.

Measured: `--endpoint` with a loopback URL exited 0 for each named provider.

Measured: `--api-key-env LOCAL_LLM_KEY` sent `Authorization: Bearer sentinel-local-key` and exited 0.

Measured: `--timeout-seconds 30` exited 0 on a loopback openai run.

Measured: `--timeout-seconds 0` exited 2 with `--timeout-seconds must be greater than 0`.

Measured: `--allow-external-send` on a loopback openai run exited 0.

Measured: unknown option `--not-an-s25-option` exited 2.

Read in the code: the command provider rejects `--endpoint`, `--api-key-env`, `--model`, and `--allow-external-send`. (`src/agent/provider.rs:229-230`)

S25 names API transport. This record does not treat the command provider as a named API provider.

### 6. Endpoint rule

Quoted from the record: S25 says "The current loopback and non-loopback rules stay unchanged." (`docs/providers/specification.yaml:107`)

Quoted from the record: `docs/foundation/phase2-contract.md:50` says "Non-loopback remote endpoints require `--allow-external-send`. Loopback hosts (`127.0.0.1`, `localhost`, `[::1]`) and `command` run locally without `--allow-external-send`."

Quoted from the record: `README.md:149` says "A loopback endpoint (`127.0.0.1`, `localhost`, or `[::1]`) does not need `--allow-external-send`. All other endpoints need it."

Quoted from the record: `README.md:177` says "Remote endpoints and subscription runs require `--allow-external-send`."

Read in the code: loopback hosts are `localhost`, `127.0.0.1`, and `[::1]`. (`src/agent/provider.rs:307-308`)

Read in the code: `localhost` comparison ignores ASCII case. (`src/agent/provider.rs:308`)

Read in the code: a non-loopback endpoint without consent returns `non-loopback endpoint requires --allow-external-send`. (`src/agent/provider.rs:309-310`)

Read in the code: the command provider does not call `validate_endpoint`. (`src/agent/provider.rs:812-817`)

Read in the code: a subscription run requires `--allow-external-send` before start. (`src/agent/provider.rs:818-823`)

Measured: loopback hosts `127.0.0.1`, `localhost`, `LOCALHOST`, and `[::1]` succeeded without `--allow-external-send`.

Measured: default vendor URLs without `--allow-external-send` exited 2.

Measured: those default-URL runs wrote no proposals file.

Measured: `https://api.openai.com/v1/chat/completions` without consent exited 2.

Measured: `http://example.com/v1` without consent exited 2.

Measured: `http://localhost.evil.com/v1` without consent exited 2.

The earlier contract and the code use the same loopback host list.

The earlier contract and the code both require consent for a non-loopback endpoint.

Quoted from the record: `docs/foundation/phase2-contract.md:48` lists `openai`, `anthropic`, `gemini`, and `command`.

Read in the code: `ProviderKind::parse` also accepts `grok`. (`src/agent/provider.rs:27`)

S25 includes grok. The loopback sentence in the earlier contract does not name grok.

## Where things are

| Item | Location |
| --- | --- |
| S25 text | `docs/providers/specification.yaml:71-107` |
| Defaults and parse | `src/agent/provider.rs:36-66` and `src/agent/provider.rs:147-262` |
| Loopback check | `src/agent/provider.rs:264-312` |
| Payload and extract | `src/agent/provider.rs:387-438` |
| HTTP send | `src/agent/provider.rs:441-548` |
| API request tests | `tests/agent_workflow.rs:1432-1547` |
| Loopback consent tests | `tests/agent_workflow.rs:894-975` |
| Default consent tests | `tests/agent_providers.rs:582-596` |
| Earlier endpoint rule | `docs/foundation/phase2-contract.md:49-50` |

## Differences between S25 and the code

1. S25 states that each named API provider uses the listed key header. Read in the code: the code adds the key header only when a key is present. (`src/agent/provider.rs:458-472`) Measured: a loopback openai run with `OPENAI_API_KEY` unset sent no `Authorization` header and exited 0. Read in the code: a loopback run can omit the default key. (`src/agent/provider.rs:350-353`)

2. S25 lists no gemini truncation field. Read in the code: gemini still uses the shared `finish_reason` and `stop_reason` checks. (`src/agent/provider.rs:416-419`) Measured: gemini `finishReason` `MAX_TOKENS` did not cause truncation. Measured: gemini replies with the shared fields did cause truncation.

3. S25 lists five generate options. Read in the code: the command provider rejects four of those options. (`src/agent/provider.rs:229-230`) This difference applies to `command`, which S25 does not name as an API provider.

The listed endpoints match the API path.
The listed key variables match the API path.
The listed default models match the API path.
The listed text fields match the API path.
The openai, grok, and anthropic truncation fields match the API path.
The anthropic `max_tokens` value matches the API path.
The payload rule matches the API path.
The listed option names match the API path.

## Commands and results

The default `cargo` on this machine was 1.83.0. That `cargo` failed to parse `tree-sitter-language` 0.1.9.

The build used `rustup run stable cargo build --locked`.

`rustc 1.101.0` and `cargo 1.101.0` built `target/debug/rulemut`.

Prepare command:

```
./target/debug/rulemut agent prepare /tmp/s25-api-transport/project/rules.json --document examples/refund-business.md --out /tmp/s25-api-transport/request.json
```

Measured: prepare exited 0 and wrote a version 2 request.

Measurement command:

```
python3 /tmp/s25-api-transport/measure.py
```

The script used a loopback server, a curl double, and sentinel keys.

The curl double wrote the curl config and exited 97. It opened no vendor connection.

Measured output, shortened to the transport fields:

```
CASE openai exit=0
  header authorization='Bearer sentinel-openai'
  body keys messages, model; model gpt-6-luna; temperature absent
CASE anthropic exit=0
  header x-api-key='sentinel-anthropic'
  anthropic-version='2023-06-01'
  body model claude-sonnet-5-6; max_tokens 16000; temperature absent
CASE grok exit=0
  header authorization='Bearer sentinel-xai'
  body model grok-4.7; temperature absent
CASE gemini exit=0
  header x-goog-api-key='sentinel-gemini'
  body keys contents, system_instruction; model absent; temperature absent
TRUNC openai exit=2
TRUNC grok exit=2
TRUNC anthropic exit=2
TRUNC gemini-finishReason-MAX_TOKENS exit=0
TRUNC gemini-stop_reason-max_tokens exit=2
TRUNC gemini-finish_reason-length exit=2
LOOPBACK_HOST 127.0.0.1 exit=0
LOOPBACK_HOST localhost exit=0
DEFAULT_NO_CONSENT openai/anthropic/grok/gemini exit=2
CURL_DOUBLE openai url = "https://api.openai.com/v1/chat/completions"
CURL_DOUBLE anthropic url = "https://api.anthropic.com/v1/messages"
CURL_DOUBLE grok url = "https://api.grok.com/v1/chat/completions"
CURL_DOUBLE gemini url = "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.5-flash-lite:generateContent"
OPTION model exit=0 model=custom-model
OPTION timeout exit=0
OPTION api-key-env exit=0
OPTION allow-external-send exit=0
LOOPBACK_NO_DEFAULT_KEY exit=0 authorization=None
```

The first IPv6 bind in that script failed. A later script bound `[::1]` and measured exit 0.

Later commands:

```
LOOPBACK_HOST [::1] exit 0
LOOPBACK_HOST LOCALHOST exit 0
TIMEOUT_ZERO exit 2 stderr '--timeout-seconds must be greater than 0'
CUSTOM_API_KEY_ENV exit 0 auth Bearer sentinel-local-key model local-model
```

Test commands:

```
rustup run stable cargo test --locked --test agent_workflow api_provider -- --test-threads=1
rustup run stable cargo test --locked --test agent_workflow generate_rejects_non_loopback -- --test-threads=1
rustup run stable cargo test --locked --test agent_providers consent_is_required -- --test-threads=1
rustup run stable cargo test --locked --test agent_providers api_provider_uses_the_specified_default_timeout -- --test-threads=1
```

Measured: `api_provider_names_send_the_specified_request` passed.

Measured: `api_provider_rejects_a_truncated_answer` passed.

Measured: `generate_rejects_non_loopback_without_allow_external_send` passed.

Measured: `consent_is_required_before_any_start_or_send` passed.

Measured: `api_provider_uses_the_specified_default_timeout` passed.

No command started a login.

No command made a paid live call.

No command contacted a real provider endpoint.

## Points that the record does not show

The record does not show a live vendor response.

The record does not show that a vendor accepts each default model.

The record does not show gemini truncation for any gemini-native field other than the measured `finishReason` `MAX_TOKENS` case.

The record does not show whether an unbracketed `::1` host counts as loopback.

The record does not show subscription transport, except the consent check in `src/agent/provider.rs:818-823`.

The record does not show a formal STE dictionary audit.

## Risks

A loopback run can omit the key header. A reader of S25 can miss that path.

A gemini reply can contain `finishReason` `MAX_TOKENS` and still pass. The shared truncation checks still apply to gemini.

`docs/providers/provider-evidence.md:93` states that other xAI pages name `api.x.ai`. The code uses `https://api.grok.com/v1/chat/completions`. (`src/agent/provider.rs:50`)
