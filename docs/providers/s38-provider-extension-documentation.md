# S38 provider extension documentation

Document mode: Investigation record.

This record inspects S38 at commit `d4790e845ac1af3e0479cce38d9711decc476c31`.
The parent of that commit is `b2070f8e6abade7c833383d17fa627b5581e694b`.
This record adds no code change.

Each claim has one label:

- `quoted from the record`: the text comes from a file at that commit.
- `read in the code`: the text comes from source or test code at that commit.
- `measured`: this investigation ran a local command and recorded the result.
- `inferred`: this investigation draws a conclusion from cited facts. The record does not state the conclusion in those words.

This record does not fill a gap with a guess.
If a file does not show a fact, this record says that the file does not show it.

## S38 text

`quoted from the record`: `docs/providers/specification.yaml:274-289` contains this text:

```
  - id: S38
    title: Provider extension documentation
    statement: The README file documents three methods to add a provider, with one local example for each runnable method.
    implements: [R24]
    methods:
      - name: OpenAI-compatible endpoint, with no code change
        command: --provider openai --endpoint <url> --api-key-env <VAR> --model <id>
      - name: Wrapper for another official CLI, with no code change
        command: --provider command --provider-cmd <command>
        contract: The command reads the request JSON on standard input and writes the response JSON on standard output.
        warning: Rulemut cannot control where a command sends data.
      - name: New named HTTP provider, with a source change
        steps:
          - Add the name, endpoint, key variable, and default model in src/agent/provider.rs.
          - Add the payload builder and the answer extraction.
          - Add a loopback test and an evidence entry.
```

`quoted from the record`: R24 says "A maintainer or user can add another provider by a documented method." (`docs/providers/requirements.yaml:149-152`)

`quoted from the record`: DOD-10 says "The README file gives the commands for API runs, subscription runs, assembly, testing, and new providers." (`docs/providers/requirements.yaml:186-191`)

## README file used in this record

`quoted from the record`: S38 says "The README file". (`docs/providers/specification.yaml:276`)

`quoted from the record`: `README.md:141-164` contains the section "Add another provider".

`quoted from the record`: `README.html:29` says "Read README.md for the full provider commands."

`read in the code`: a search of `README.html` finds no "Add another provider" section.

`inferred`: this record treats `README.md` as the README file that S38 names. `README.html` does not document the three methods.

## Method 1: OpenAI-compatible endpoint

### README documentation

`quoted from the record`: the README file documents this method. (`README.md:143-149`)

`quoted from the record`: `README.md:143` says "**OpenAI-compatible endpoint.** Give the endpoint, the name of the key variable, and the model:"

`quoted from the record`: `README.md:146` gives this command:

```
cargo run --locked -- agent generate /tmp/request.json --provider openai --endpoint http://127.0.0.1:8080/v1/chat/completions --api-key-env LOCAL_LLM_KEY --model local-model --out /tmp/proposals-endpoint.json
```

`quoted from the record`: `README.md:149` says "A loopback endpoint (`127.0.0.1`, `localhost`, or `[::1]`) does not need `--allow-external-send`. All other endpoints need it."

`quoted from the record`: the README file does not use the S38 words "with no code change" for this method. (`README.md:143`)

### Source support

`read in the code`: `ProviderKind::parse` accepts `"openai"` and `"gpt"`. (`src/agent/provider.rs:23-26`)

`read in the code`: the generate parser accepts `--endpoint`, `--api-key-env`, and `--model`. (`src/agent/provider.rs:182-192`)

`read in the code`: an HTTP run uses the user `--endpoint` when the user gives that option. (`src/agent/provider.rs:837-839`)

`read in the code`: `validate_endpoint` treats host `localhost`, `127.0.0.1`, or `[::1]` as loopback. A non-loopback endpoint without `--allow-external-send` fails. (`src/agent/provider.rs:307-312`)

`read in the code`: `resolve_api_key` reads the variable that `--api-key-env` names. (`src/agent/provider.rs:333-347`)

`read in the code`: the OpenAI payload builder writes `model` and `messages`. (`src/agent/provider.rs:387-396`)

`read in the code`: the OpenAI answer extraction reads `choices[0].message.content`. (`src/agent/provider.rs:421-424`)

`read in the code`: an OpenAI HTTP run sends `Authorization: Bearer` when a key is present. (`src/agent/provider.rs:456-461`)

`read in the code`: `run_http_provider` sends the payload with `curl`. (`src/agent/provider.rs:487-508`)

### Local example

`quoted from the record`: the README file gives one generate example for this method. (`README.md:145-147`)

`quoted from the record`: the example endpoint is `http://127.0.0.1:8080/v1/chat/completions`. (`README.md:146`)

`inferred`: the example is local because the host is `127.0.0.1`. The README file does not say the word "local" on that example.

`quoted from the record`: the README file does not give a command that starts a server on port 8080. (`README.md:141-149`)

`quoted from the record`: the README file does not show how to create `/tmp/request.json` in the "Add another provider" section. An earlier command writes `/tmp/request.json`. (`README.md:34-36`, `README.md:146`)

`quoted from the record`: P34 says "The documented endpoint method and command method each produce proposals with a local double." (`docs/providers/properties.yaml:186-192`)

`read in the code`: `extension_examples_in_the_readme_work` reads the README line that contains `--api-key-env LOCAL_LLM_KEY`. It replaces the README loopback URL with a test server URL. (`tests/agent_providers.rs:1032-1059`)

`read in the code`: the test server binds `127.0.0.1:0`. (`tests/agent_providers.rs:318-330`)

`read in the code`: the test sets `LOCAL_LLM_KEY` to `sentinel-local-key` and removes `OPENAI_API_KEY`. (`tests/agent_providers.rs:1049-1050`)

## Method 2: Wrapper for another official CLI

### README documentation

`quoted from the record`: the README file documents a command method. (`README.md:151-157`)

`quoted from the record`: `README.md:151` says "**Command.** Give a command that reads the request JSON on standard input and writes the response JSON on standard output. The `instructions` field of the request defines the response format. This example replays a saved response:"

`quoted from the record`: `README.md:154` gives this command:

```
cargo run --locked -- agent generate /tmp/request.json --provider command --provider-cmd 'cat > /dev/null; cat /tmp/response.json' --timeout-seconds 30 --out /tmp/proposals-command.json
```

`quoted from the record`: `README.md:157` says "Use a wrapper script to call another API or another vendor CLI. Rulemut cannot control where a command sends data."

`quoted from the record`: the README file does not use the S38 name "Wrapper for another official CLI, with no code change". (`README.md:151`)

`quoted from the record`: the README contract sentence matches the S38 contract sentence, except that the README sentence starts with "Give a command that". (`docs/providers/specification.yaml:283`, `README.md:151`)

`quoted from the record`: the README warning sentence matches the S38 warning. (`docs/providers/specification.yaml:284`, `README.md:157`)

### Source support

`read in the code`: `ProviderKind::parse` accepts `"command"`. (`src/agent/provider.rs:29`)

`read in the code`: the command provider requires `--provider-cmd`. (`src/agent/provider.rs:224-228`)

`read in the code`: the command provider rejects `--endpoint`, `--api-key-env`, `--model`, and `--allow-external-send`. (`src/agent/provider.rs:229-231`)

`read in the code`: `run_command_provider` starts `sh -c` with the user command. It writes the request JSON to standard input. It reads the answer from standard output. (`src/agent/provider.rs:610-632`)

`read in the code`: a command run does not use the HTTP path. (`src/agent/provider.rs:812-817`)

### Local example

`quoted from the record`: the README file gives one generate example for this method. (`README.md:153-155`)

`quoted from the record`: the example command is `cat > /dev/null; cat /tmp/response.json`. (`README.md:154`)

`inferred`: the example is local because that shell command reads a local file and writes that file to standard output. The command text contains no URL.

`quoted from the record`: the README file says "This example replays a saved response". (`README.md:151`)

`quoted from the record`: an earlier README section tells the user to save a JSON response. The import example reads `/tmp/response.json`. (`README.md:101-104`)

`quoted from the record`: the "Add another provider" section does not give a command that writes `/tmp/response.json`. (`README.md:151-157`)

`read in the code`: the P34 test writes a saved answer, then runs the README line that contains `--provider command`. (`tests/agent_providers.rs:1069-1072`)

`read in the code`: the same test file uses a command double with the same `cat > /dev/null; cat` form. (`tests/agent_providers.rs:173-185`)

## Method 3: New named HTTP provider

### README documentation

`quoted from the record`: the README file documents this method as a source change. (`README.md:159-164`)

`quoted from the record`: `README.md:159-164` says:

```
**New named provider.** Change the source:

1. Add the name, endpoint, key variable, and default model in `src/agent/provider.rs`.
2. Add the request payload and the answer extraction in the same file.
3. Add a loopback test in `tests/agent_providers.rs`.
4. Add the official sources to `docs/providers/provider-evidence.md`.
```

`quoted from the record`: the README file does not give a generate command for a new provider name. (`README.md:159-164`)

### Source support

`read in the code`: `ProviderKind` has five variants: `OpenAi`, `Anthropic`, `Grok`, `Gemini`, and `Command`. (`src/agent/provider.rs:14-20`)

`read in the code`: an unknown `--provider` value fails with `unsupported provider`. The error lists `openai (gpt)`, `anthropic (claude)`, `grok`, `gemini`, or `command`. (`src/agent/provider.rs:30-32`)

`read in the code`: each named HTTP provider has a default model, a default endpoint, and a default key variable in `src/agent/provider.rs`. (`src/agent/provider.rs:36-66`)

`read in the code`: `build_http_payload` selects the payload by `ProviderKind`. (`src/agent/provider.rs:387-412`)

`read in the code`: `extract_provider_text` selects the answer field by `ProviderKind`. (`src/agent/provider.rs:415-438`)

`read in the code`: `run_http_provider` selects the HTTP headers by `ProviderKind`. (`src/agent/provider.rs:456-474`)

`quoted from the record`: S38 step 1 names `src/agent/provider.rs`. (`docs/providers/specification.yaml:287`)

`quoted from the record`: the README step 1 names the same file. (`README.md:161`)

`quoted from the record`: S38 does not name `tests/agent_providers.rs` or `docs/providers/provider-evidence.md`. (`docs/providers/specification.yaml:286-289`)

`quoted from the record`: the README names those two files. (`README.md:163-164`)

### Runnable status and local example

`quoted from the record`: S38 names this method "New named HTTP provider, with a source change". (`docs/providers/specification.yaml:285`)

`quoted from the record`: S38 asks for "one local example for each runnable method". (`docs/providers/specification.yaml:276`)

`quoted from the record`: S38 does not say that method 3 is runnable. (`docs/providers/specification.yaml:285-289`)

`quoted from the record`: P34 names only "The documented endpoint method and command method". (`docs/providers/properties.yaml:188`)

`read in the code`: the current binary accepts only the names in `ProviderKind::parse`. (`src/agent/provider.rs:23-32`)

`inferred`: method 3 is not a generate command that a user can run on the current binary. The user must change the source first. After that change, a new name can become runnable. The README file and S38 do not show a generate example for a new name.

`quoted from the record`: the README file gives no local generate example for method 3. (`README.md:159-164`)

## Measured local runs

These runs used commit `d4790e845ac1af3e0479cce38d9711decc476c31`.
They made no live provider call.
They used no real API key and no login.
The key value was the sentinel `sentinel-local-key`.

`measured`: the default Cargo on this machine is `1.83.0`. `cargo test --locked --test agent_providers -- --test-threads=1 extension_examples_in_the_readme_work` failed. Cargo could not parse `indexmap` because that package needs `edition2024`.

`measured`: `cargo +stable` used `rustc 1.101.0`. The same test command then passed: `test extension_examples_in_the_readme_work ... ok`.

`measured`: `cargo +stable run --locked -- agent prepare examples/java/rules.json --out /tmp/request.json` wrote a version 2 request.

This investigation started a loopback server on `127.0.0.1:8080`. The server returned one OpenAI chat envelope. The envelope content was a local candidate JSON file.

`measured`: this command exited 0:

```
cargo +stable run --locked -- agent generate /tmp/request.json --provider openai --endpoint http://127.0.0.1:8080/v1/chat/completions --api-key-env LOCAL_LLM_KEY --model local-model --out /tmp/proposals-endpoint.json
```

`measured`: the loopback server recorded client `127.0.0.1`, path `/v1/chat/completions`, and header `Authorization: Bearer sentinel-local-key`.

`measured`: the loopback request body contained `"model": "local-model"` and a `messages` array.

`measured`: `/tmp/proposals-endpoint.json` had `schema_version` 1. The first candidate had `"approved": false` and id `RF-01`.

`measured`: this command exited 0:

```
cargo +stable run --locked -- agent generate /tmp/request.json --provider command --provider-cmd 'cat > /dev/null; cat /tmp/response.json' --timeout-seconds 30 --out /tmp/proposals-command.json
```

`measured`: `/tmp/proposals-command.json` had `schema_version` 1. The first candidate had `"approved": false` and id `RF-01`.

`measured`: this command exited 2 and printed `unsupported provider: other; use openai (gpt), anthropic (claude), grok, gemini, or command`:

```
cargo +stable run --locked -- agent generate /tmp/request.json --provider other --endpoint http://127.0.0.1:8080/v1/chat/completions --api-key-env LOCAL_LLM_KEY --model local-model --out /tmp/proposals-other.json
```

`measured`: a local command that read JSON from standard input recorded request `schema_version` 2. The generate command exited 0 and wrote proposals with `"approved": false`.

The README generate lines use `cargo run --locked`. The measured generate lines use `cargo +stable run --locked` because Cargo `1.83.0` cannot compile the locked packages on this machine.

## Mismatches

This section records each difference between S38, the README file, and the source.

### Method names

`quoted from the record`: S38 method 1 name is "OpenAI-compatible endpoint, with no code change". (`docs/providers/specification.yaml:279`)

`quoted from the record`: the README heading is "**OpenAI-compatible endpoint.**" (`README.md:143`)

`quoted from the record`: S38 method 2 name is "Wrapper for another official CLI, with no code change". (`docs/providers/specification.yaml:281`)

`quoted from the record`: the README heading is "**Command.**" (`README.md:151`)

`quoted from the record`: S38 method 3 name is "New named HTTP provider, with a source change". (`docs/providers/specification.yaml:285`)

`quoted from the record`: the README heading is "**New named provider.** Change the source:" (`README.md:159`)

These names are not the same strings. The README file does not use "with no code change". The README method 3 heading does not use "HTTP".

### Method 1 command form

`quoted from the record`: S38 method 1 command is `--provider openai --endpoint <url> --api-key-env <VAR> --model <id>`. (`docs/providers/specification.yaml:280`)

`quoted from the record`: the README example contains those four flags, with concrete values. (`README.md:146`)

The README command also contains the request path, `--out`, and `cargo run --locked -- agent generate`. S38 does not list those parts. This is a difference of form. The README flags include the S38 command flags.

### Method 2 name and extra README text

`quoted from the record`: S38 describes a wrapper for another official CLI. (`docs/providers/specification.yaml:281`)

`quoted from the record`: the README heading is "Command". The later sentence says "Use a wrapper script to call another API or another vendor CLI." (`README.md:151`, `README.md:157`)

`quoted from the record`: the README adds "The `instructions` field of the request defines the response format." S38 does not contain that sentence. (`README.md:151`, `docs/providers/specification.yaml:281-284`)

### Method 3 steps

`quoted from the record`: S38 lists three steps. (`docs/providers/specification.yaml:286-289`)

`quoted from the record`: the README lists four steps. (`README.md:161-164`)

`quoted from the record`: S38 step 2 says "Add the payload builder and the answer extraction." (`docs/providers/specification.yaml:288`)

`quoted from the record`: README step 2 says "Add the request payload and the answer extraction in the same file." (`README.md:162`)

`quoted from the record`: S38 step 3 says "Add a loopback test and an evidence entry." (`docs/providers/specification.yaml:289`)

`quoted from the record`: README step 3 says "Add a loopback test in `tests/agent_providers.rs`." README step 4 says "Add the official sources to `docs/providers/provider-evidence.md`." (`README.md:163-164`)

S38 and the README do not use the same step count, the same step words, or the same file names for the test and the evidence.

### HTTP headers

`read in the code`: a named HTTP provider uses headers that `run_http_provider` selects by `ProviderKind`. (`src/agent/provider.rs:456-474`)

`quoted from the record`: S38 method 3 steps do not mention headers. (`docs/providers/specification.yaml:286-289`)

`quoted from the record`: the README method 3 steps do not mention headers. (`README.md:161-164`)

This is a mismatch between the source and the two texts. The source has a header match. The two texts do not tell the reader to change that match.

### Closed provider names

`read in the code`: the source rejects a new name until `ProviderKind::parse` changes. (`src/agent/provider.rs:23-32`)

`measured`: `--provider other` exited 2.

`quoted from the record`: S38 and the README both say that a new named provider needs a source change. (`docs/providers/specification.yaml:285-287`, `README.md:159-161`)

There is no mismatch on that point.

### Local examples for runnable methods

`quoted from the record`: S38 asks for one local example for each runnable method. (`docs/providers/specification.yaml:276`)

`quoted from the record`: the README gives one loopback generate example for method 1. (`README.md:146`)

`quoted from the record`: the README gives one saved-response generate example for method 2. (`README.md:154`)

`quoted from the record`: the README gives no generate example for method 3. (`README.md:159-164`)

`measured`: the method 1 README generate flags, with `cargo +stable`, wrote proposals against `127.0.0.1:8080`.

`measured`: the method 2 README generate flags, with `cargo +stable`, wrote proposals from `/tmp/response.json`.

There is no mismatch on the presence of one local generate example for method 1 and for method 2. Method 3 has no generate example. S38 does not call method 3 runnable.

### Items with no mismatch

`quoted from the record`: the README warning "Rulemut cannot control where a command sends data." matches S38. (`README.md:157`, `docs/providers/specification.yaml:284`)

`read in the code`: `--provider openai`, `--endpoint`, `--api-key-env`, and `--model` exist in the generate parser. (`src/agent/provider.rs:174-192`)

`read in the code`: `--provider command` and `--provider-cmd` exist in the generate parser. (`src/agent/provider.rs:174-196`, `src/agent/provider.rs:224-228`)

`read in the code`: the command provider writes request JSON to standard input and reads standard output. (`src/agent/provider.rs:615-632`)

## What the records do not show

`quoted from the record`: the README file does not show a command that starts a loopback server for the method 1 example. (`README.md:141-149`)

`quoted from the record`: the README file does not show a command that writes `/tmp/response.json` in the method 2 section. (`README.md:151-157`)

`quoted from the record`: S38 does not define the word "runnable". (`docs/providers/specification.yaml:274-289`)

`quoted from the record`: S38 does not say whether method 3 needs a local generate example. (`docs/providers/specification.yaml:276`, `docs/providers/specification.yaml:285-289`)

`quoted from the record`: S38 and the README do not show the HTTP header step. (`docs/providers/specification.yaml:286-289`, `README.md:161-164`)

`quoted from the record`: `docs/providers/evidence.md:5` says "The tests used loopback servers and vendor doubles only. No test and no manual check called a real provider or used a real key."

`quoted from the record`: `docs/providers/green.log:146` records `test extension_examples_in_the_readme_work ... ok`.

This investigation did not repeat the full green.log run.
This investigation did not change `src/agent/provider.rs` to add a new name.
This investigation does not show that a future named provider works after a source change.
This investigation does not show a live OpenAI-compatible service.
This investigation does not show a wrapper that starts another official CLI.

## Related records that this investigation read

`quoted from the record`: `docs/providers/provider-evidence.md:131-133` lists the same three methods.

`quoted from the record`: `docs/providers/plan.yaml:71-78` says TASK-19 implements S38 and changes `README.md` and `tests/agent_providers.rs`.

`quoted from the record`: `docs/providers/plan.yaml:101-107` says TASK-22 implements S38 and S30.

`quoted from the record`: `docs/providers/evidence.md:22` maps TASK-19 and TASK-22 to P34 and filter `extension`.
