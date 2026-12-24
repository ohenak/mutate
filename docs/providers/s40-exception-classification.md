# S40 exception classification

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not change tests.
This record does not make a paid live call.
This record does not start a login.
This record claims no product benefit.

Checked commit: d4790e845ac1af3e0479cce38d9711decc476c31.
The writer read the code and the tests at that commit.
The writer read the approved S40 record at commit b84eb2a6a37482e086e41585de2259b0d46b887e.
The writer did not run the provider tests for this record.

Each fact in this record has a file:line citation.
A claim that starts with "Read in the code" comes from a file at the checked commit.
A claim that starts with "Quoted from the record" comes from the approved S40 record.
If the code does not show a stop, this record says that the record does not show a stop.

## S40 wording

Quoted from the record: docs/providers/specification.yaml S40 states: "Automated provider tests reach only loopback servers and vendor doubles, and they use sentinel keys." (docs/providers/s40-local-test-boundary.md:33-34)
Quoted from the record: the checks are: each API test gives a loopback --endpoint or expects the consent error; each subscription test puts vendor doubles first on PATH; no test needs an installed vendor CLI, a vendor login, or a real key. (docs/providers/s40-local-test-boundary.md:36-39)
Read in the code: S40 has the same statement and the same three checks. (docs/providers/specification.yaml:300-307)

Quoted from the record: the approved S40 record lists API cases that do not give a loopback --endpoint and do not expect the consent error. (docs/providers/s40-local-test-boundary.md:83-96)
Quoted from the record: the approved S40 record lists subscription cases that do not put a vendor double first. (docs/providers/s40-local-test-boundary.md:124-128)

This record classifies those listed exceptions.
For each exception, this record states whether the test still stops before an external send.
This record names the code or the guard that stops the send or the start.
This record states whether the exception is only a mismatch with the literal S40 wording, or whether the test can send a request or start a real vendor CLI.

## Shared code that the exceptions use

Read in the code: tests/agent_workflow.rs includes src/agent/mod.rs. (tests/agent_workflow.rs:1-2)
Read in the code: generate_rejects_non_loopback_without_allow_external_send calls agent::execute. (tests/agent_workflow.rs:913)
Read in the code: generate_rejects_missing_api_key_and_never_leaks_secret calls agent::execute. (tests/agent_workflow.rs:1011)
Read in the code: agent::execute sends the generate command to provider::generate. (src/agent/mod.rs:434-437)
Read in the code: generate calls validate_endpoint, then resolve_api_key, then run_http_provider. (src/agent/provider.rs:840-849)
Read in the code: validate_endpoint rejects a URL that does not start with http:// or https://. (src/agent/provider.rs:271-274)
Read in the code: validate_endpoint rejects an authority that is empty or that contains @. (src/agent/provider.rs:277-278)
Read in the code: a host is loopback only when it is localhost, 127.0.0.1, or [::1]. (src/agent/provider.rs:307-308)
Read in the code: validate_endpoint rejects a non-loopback endpoint when allow_external_send is false. (src/agent/provider.rs:309-310)
Read in the code: the key is read after validate_endpoint returns. (src/agent/provider.rs:840-841)
Read in the code: for a non-loopback endpoint, resolve_api_key requires the default key environment variable when the call gives no --api-key-env. (src/agent/provider.rs:349-356)
Read in the code: run_http_provider starts the program curl. (src/agent/provider.rs:487)
Read in the code: a subscription run requires --allow-external-send before run_subscription. (src/agent/provider.rs:818-831)
Read in the code: run_subscription starts the vendor executable by name. (src/agent/provider.rs:642, src/agent/provider.rs:658)
Read in the code: the vendor executable names are codex, claude, and grok. (src/agent/provider.rs:71, src/agent/provider.rs:77, src/agent/provider.rs:92)
Read in the code: if that start returns NotFound, Rulemut reports the install page. (src/agent/provider.rs:664-666)
Read in the code: the default API endpoints are vendor HTTPS URLs. (src/agent/provider.rs:46-53)

Read in the code: Sandbox::new creates an empty bin directory and a guard directory. (tests/agent_providers.rs:48-50)
Read in the code: Sandbox::new writes guard scripts for codex, claude, and grok. Each script records the start and exits 97. (tests/agent_providers.rs:64-68)
Read in the code: Sandbox::new writes a curl guard. If the curl config URL is not a loopback URL on 127.0.0.1, the guard records "curl external" and exits 97. (tests/agent_providers.rs:74-84)
Read in the code: Sandbox::rulemut sets PATH to bin, then guard, then the process PATH. (tests/agent_providers.rs:111-118)
Read in the code: Sandbox::rulemut then applies each pair in self.env. (tests/agent_providers.rs:122)
Read in the code: Sandbox::set adds a pair to self.env. (tests/agent_providers.rs:306-308)
Read in the code: Sandbox::generate does not add --endpoint. (tests/agent_providers.rs:273-287)
Read in the code: Sandbox::subscribe adds --auth subscription and --allow-external-send. (tests/agent_providers.rs:290-299)
Read in the code: generate_rejects_non_loopback_without_allow_external_send calls agent::execute and does not set PATH. (tests/agent_workflow.rs:893-925)
Read in the code: generate_rejects_missing_api_key_and_never_leaks_secret calls agent::execute and does not set PATH. (tests/agent_workflow.rs:978-1022)
Quoted from the record: tests/agent_workflow.rs does not put curl guards on PATH. Those API tests call agent::execute in process. (docs/providers/s40-local-test-boundary.md:98-99)

## Exception 1. local_only_guards_stop_each_external_start

Quoted from the record: this test is an API case that does not give a loopback --endpoint and does not expect the consent error. (docs/providers/s40-local-test-boundary.md:84-88)
Quoted from the record: this test is a subscription case that does not put a vendor double first. (docs/providers/s40-local-test-boundary.md:126-128)

### API calls

Read in the code: the test sets each key in KEYS to sentinel-key. (tests/agent_providers.rs:1081-1083)
Read in the code: the test calls generate for gpt, claude, grok, and gemini with --allow-external-send and with no --endpoint. (tests/agent_providers.rs:1084-1085)
Read in the code: generate does not add --endpoint. (tests/agent_providers.rs:273-287)
Read in the code: when the call gives no --endpoint, generate uses the default vendor endpoint. (src/agent/provider.rs:837-839)
Read in the code: each default API endpoint is a vendor HTTPS URL. (src/agent/provider.rs:46-53)
Read in the code: --allow-external-send sets allow_external_send. (src/agent/provider.rs:167-171)
Read in the code: validate_endpoint accepts a non-loopback endpoint when allow_external_send is true. (src/agent/provider.rs:309-312)
Read in the code: resolve_api_key then reads the default key. (src/agent/provider.rs:841, src/agent/provider.rs:349-356)
Read in the code: run_http_provider then starts curl. (src/agent/provider.rs:842-849, src/agent/provider.rs:487)
Read in the code: this test does not call Sandbox::set for PATH. (tests/agent_providers.rs:1079-1101)
Read in the code: this test does not write a file into bin. (tests/agent_providers.rs:1079-1101)
Read in the code: PATH is therefore bin, then guard, then the process PATH. (tests/agent_providers.rs:111-118)
Read in the code: the curl guard is in the guard directory. (tests/agent_providers.rs:74-75)
Read in the code: the curl guard records "curl external" and exits 97 when the URL is not a loopback URL on 127.0.0.1. (tests/agent_providers.rs:77-80)
Read in the code: curl_config_value writes the endpoint as a quoted curl URL. (src/agent/provider.rs:371-384, src/agent/provider.rs:477)
Read in the code: a default vendor HTTPS URL does not match the loopback case in the curl guard. (src/agent/provider.rs:46-53, tests/agent_providers.rs:79)
Read in the code: the test expects exit 2 for each API call. (tests/agent_providers.rs:1086)
Read in the code: the test expects four "curl external" records. (tests/agent_providers.rs:1092-1093)

The API calls still stop before an external send.
The stop is the curl guard. (tests/agent_providers.rs:74-80)
The curl guard starts. The real curl program does not start for these four calls.
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request to a vendor endpoint while that guard is first for curl on PATH.

### Subscription calls

Read in the code: the test calls subscribe for each vendor in VENDORS. (tests/agent_providers.rs:1088-1089)
Read in the code: VENDORS names gpt with codex, claude with claude, and grok with grok. (tests/agent_providers.rs:216)
Read in the code: subscribe adds --allow-external-send. (tests/agent_providers.rs:290-299)
Read in the code: the consent check therefore does not stop the subscription run. (src/agent/provider.rs:819-824)
Read in the code: this test does not call vendor or ready. (tests/agent_providers.rs:1079-1101)
Read in the code: bin stays empty. (tests/agent_providers.rs:48-50, tests/agent_providers.rs:1079-1101)
Read in the code: the vendor guard scripts are in the guard directory. (tests/agent_providers.rs:64-68)
Read in the code: PATH is bin, then guard, then the process PATH. (tests/agent_providers.rs:111-118)
Read in the code: each vendor guard records the start and exits 97. (tests/agent_providers.rs:67)
Read in the code: the test expects exit 2 for each subscription call. (tests/agent_providers.rs:1090)
Read in the code: the test expects the guard log to contain "codex login status", "claude auth status", and "grok --prompt-file". (tests/agent_providers.rs:1094-1099)
Read in the code: gpt starts with login status. (src/agent/provider.rs:674-675)
Read in the code: claude starts with auth status. (src/agent/provider.rs:681-682)
Read in the code: grok has no status command and starts with --prompt-file. (src/agent/provider.rs:687-688, src/agent/provider.rs:728-733)

The subscription calls still stop before a real vendor CLI start.
The stop is the vendor guard. (tests/agent_providers.rs:64-68)
The vendor guard starts. A vendor CLI on the process PATH is after the guard.
This exception is only a mismatch with the literal S40 wording.
The test cannot start a real vendor CLI while that guard is first for the vendor name on PATH.

## Exception 2. generate_rejects_missing_api_key_and_never_leaks_secret

Quoted from the record: the missing-key call unsets OPENAI_API_KEY, then gives https://api.openai.com/v1/chat/completions with --allow-external-send. (docs/providers/s40-local-test-boundary.md:89-93)
Quoted from the record: the test expects an error and does not assert that the error is a missing key. (docs/providers/s40-local-test-boundary.md:91-92)

This classification covers only the call to https://api.openai.com/v1/chat/completions.
Read in the code: the other calls in the same test give a loopback --endpoint. (tests/agent_workflow.rs:987-1006, tests/agent_workflow.rs:1028-1043)

Read in the code: the test locks ENV_LOCK. (tests/agent_workflow.rs:980)
Read in the code: the test unsets OPENAI_API_KEY. (tests/agent_workflow.rs:1010)
Read in the code: EnvGuard::unset removes the variable. (tests/agent_workflow.rs:467-470)
Read in the code: the call uses provider openai, endpoint https://api.openai.com/v1/chat/completions, and --allow-external-send. (tests/agent_workflow.rs:1011-1021)
Read in the code: the call gives no --api-key-env. (tests/agent_workflow.rs:1011-1021)
Read in the code: the call goes through agent::execute. (tests/agent_workflow.rs:1011, src/agent/mod.rs:436-437)
Read in the code: validate_endpoint accepts this HTTPS URL when allow_external_send is true, and it returns is_loopback false. (src/agent/provider.rs:271-274, src/agent/provider.rs:307-312)
Read in the code: resolve_api_key then reads OPENAI_API_KEY for a non-loopback OpenAI call with no --api-key-env. (src/agent/provider.rs:349-356, src/agent/provider.rs:58-61)
Read in the code: a missing or empty value returns an error. (src/agent/provider.rs:338-344)
Read in the code: generate returns that error before run_http_provider. (src/agent/provider.rs:840-849)
Read in the code: curl starts only in run_http_provider. (src/agent/provider.rs:487)
Read in the code: the test asserts only that the result is an error. (tests/agent_workflow.rs:1022)
Read in the code: this test calls agent::execute and does not set PATH. (tests/agent_workflow.rs:1011-1022)
Quoted from the record: tests/agent_workflow.rs does not put curl guards on PATH. (docs/providers/s40-local-test-boundary.md:98)

The call still stops before an external send.
The stop is resolve_api_key after the test unsets OPENAI_API_KEY. (src/agent/provider.rs:841, src/agent/provider.rs:338-344, tests/agent_workflow.rs:1010)
validate_endpoint does not stop this call, because the call gives --allow-external-send. (src/agent/provider.rs:309-312, tests/agent_workflow.rs:1018)
The record does not show a curl guard as the stop for this call.
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while OPENAI_API_KEY is unset.
The test does not need a real key.

## Exception 3. generate_rejects_non_loopback_without_allow_external_send

Quoted from the record: the test gives five endpoints and expects an error. The test does not assert the consent error text. (docs/providers/s40-local-test-boundary.md:66-79)

Read in the code: the test locks ENV_LOCK. (tests/agent_workflow.rs:895)
Read in the code: the test sets RULEMUT_TEST_LOOPBACK_KEY to sk-dummy-loopback. (tests/agent_workflow.rs:900)
Read in the code: the loop gives each of the five endpoints. (tests/agent_workflow.rs:902-908)
Read in the code: each call uses provider openai, the listed --endpoint, and --api-key-env RULEMUT_TEST_LOOPBACK_KEY. (tests/agent_workflow.rs:913-923)
Read in the code: each call gives no --allow-external-send. (tests/agent_workflow.rs:913-923)
Read in the code: each call goes through agent::execute. (tests/agent_workflow.rs:913, src/agent/mod.rs:436-437)
Read in the code: the test asserts only that the result is an error. (tests/agent_workflow.rs:925)
Read in the code: generate calls validate_endpoint before it reads the key. (src/agent/provider.rs:840-841)
Read in the code: this test calls agent::execute and does not set PATH. (tests/agent_workflow.rs:913-925)

### Endpoint https://api.openai.com/v1/chat/completions

Read in the code: the loop includes this endpoint. (tests/agent_workflow.rs:903)
Read in the code: the URL starts with https://. (src/agent/provider.rs:271-274)
Read in the code: the authority is api.openai.com and does not contain @. (src/agent/provider.rs:275-278)
Read in the code: the host api.openai.com is not a loopback host. (src/agent/provider.rs:307-308)
Read in the code: the call gives no --allow-external-send, so allow_external_send is false. (tests/agent_workflow.rs:913-923, src/agent/provider.rs:161)
Read in the code: validate_endpoint returns "non-loopback endpoint requires --allow-external-send". (src/agent/provider.rs:309-310)
Read in the code: generate returns that error before resolve_api_key and before run_http_provider. (src/agent/provider.rs:840-849)

This call still stops before an external send.
The stop is validate_endpoint. (src/agent/provider.rs:309-310, src/agent/provider.rs:840)
The test does not assert the consent error text. (tests/agent_workflow.rs:925)
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while validate_endpoint rejects the endpoint.

### Endpoint http://example.com/v1

Read in the code: the loop includes this endpoint. (tests/agent_workflow.rs:904)
Read in the code: the URL starts with http://. (src/agent/provider.rs:271-274)
Read in the code: the authority is example.com and does not contain @. (src/agent/provider.rs:275-278)
Read in the code: the host example.com is not a loopback host. (src/agent/provider.rs:307-308)
Read in the code: the call gives no --allow-external-send. (tests/agent_workflow.rs:913-923)
Read in the code: validate_endpoint returns "non-loopback endpoint requires --allow-external-send". (src/agent/provider.rs:309-310)
Read in the code: generate returns that error before resolve_api_key and before run_http_provider. (src/agent/provider.rs:840-849)

This call still stops before an external send.
The stop is validate_endpoint. (src/agent/provider.rs:309-310, src/agent/provider.rs:840)
The test does not assert the consent error text. (tests/agent_workflow.rs:925)
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while validate_endpoint rejects the endpoint.

### Endpoint http://localhost.evil.com/v1

Read in the code: the loop includes this endpoint. (tests/agent_workflow.rs:905)
Read in the code: the URL starts with http://. (src/agent/provider.rs:271-274)
Read in the code: the authority is localhost.evil.com and does not contain @. (src/agent/provider.rs:275-278)
Read in the code: the host localhost.evil.com is not equal to localhost, 127.0.0.1, or [::1]. (src/agent/provider.rs:307-308)
Read in the code: the call gives no --allow-external-send. (tests/agent_workflow.rs:913-923)
Read in the code: validate_endpoint returns "non-loopback endpoint requires --allow-external-send". (src/agent/provider.rs:309-310)
Read in the code: generate returns that error before resolve_api_key and before run_http_provider. (src/agent/provider.rs:840-849)

This call still stops before an external send.
The stop is validate_endpoint. (src/agent/provider.rs:307-310, src/agent/provider.rs:840)
The test does not assert the consent error text. (tests/agent_workflow.rs:925)
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while validate_endpoint rejects the endpoint.

### Endpoint http://localhost@evil.com/v1

Read in the code: the loop includes this endpoint. (tests/agent_workflow.rs:906)
Read in the code: the URL starts with http://. (src/agent/provider.rs:271-274)
Read in the code: the authority is localhost@evil.com. (src/agent/provider.rs:275-276)
Read in the code: an authority that contains @ returns "invalid endpoint authority". (src/agent/provider.rs:277-278)
Read in the code: this check occurs before the loopback check and before the --allow-external-send check. (src/agent/provider.rs:277-278, src/agent/provider.rs:307-310)
Read in the code: generate returns that error before resolve_api_key and before run_http_provider. (src/agent/provider.rs:840-849)
Quoted from the record: http://localhost@evil.com/v1 fails because the authority is invalid. (docs/providers/s40-local-test-boundary.md:77)

This call still stops before an external send.
The stop is validate_endpoint. (src/agent/provider.rs:277-278, src/agent/provider.rs:840)
The error is not the consent error. (src/agent/provider.rs:278, src/agent/provider.rs:310)
The test does not assert the consent error text. (tests/agent_workflow.rs:925)
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while validate_endpoint rejects the authority.

### Endpoint file:///tmp/x

Read in the code: the loop includes this endpoint. (tests/agent_workflow.rs:907)
Read in the code: the URL does not start with http:// or https://. (tests/agent_workflow.rs:907, src/agent/provider.rs:271-274)
Read in the code: validate_endpoint returns "endpoint must start with http:// or https://". (src/agent/provider.rs:271-274)
Read in the code: this check occurs before the authority check and before the loopback check. (src/agent/provider.rs:271-278, src/agent/provider.rs:307-310)
Read in the code: generate returns that error before resolve_api_key and before run_http_provider. (src/agent/provider.rs:840-849)
Quoted from the record: file:///tmp/x fails because the endpoint must start with http:// or https://. (docs/providers/s40-local-test-boundary.md:76)

This call still stops before an external send.
The stop is validate_endpoint. (src/agent/provider.rs:271-274, src/agent/provider.rs:840)
The error is not the consent error. (src/agent/provider.rs:274, src/agent/provider.rs:310)
The test does not assert the consent error text. (tests/agent_workflow.rs:925)
This exception is only a mismatch with the literal S40 wording.
The test cannot send a request on this call while validate_endpoint rejects the scheme.

## Exception 4. failure_of_a_missing_vendor_names_the_install_page

Quoted from the record: this subscription case does not put a vendor double first. The test sets PATH to the empty bin directory. (docs/providers/s40-local-test-boundary.md:124-125)

Read in the code: Sandbox::new creates the bin directory and writes no vendor file into it. (tests/agent_providers.rs:48-50, tests/agent_providers.rs:64-68)
Read in the code: the test stores the bin path in empty. (tests/agent_providers.rs:997)
Read in the code: the test calls set("PATH", empty). (tests/agent_providers.rs:998)
Read in the code: set adds PATH to self.env. (tests/agent_providers.rs:306-308)
Read in the code: rulemut sets PATH to bin, then guard, then the process PATH, and then applies self.env. (tests/agent_providers.rs:111-122)
Read in the code: the test does not call vendor or ready. (tests/agent_providers.rs:995-1002)
Read in the code: the test calls subscribe for each vendor. (tests/agent_providers.rs:999-1000)
Read in the code: subscribe adds --allow-external-send. (tests/agent_providers.rs:290-299)
Read in the code: the consent check therefore does not stop the subscription run. (src/agent/provider.rs:819-824)
Read in the code: run_subscription starts Command with the vendor executable name. (src/agent/provider.rs:642, src/agent/provider.rs:658)
Read in the code: the code does not give an absolute path for that executable. (src/agent/provider.rs:71, src/agent/provider.rs:77, src/agent/provider.rs:92, src/agent/provider.rs:658)
Read in the code: if the start returns NotFound, Rulemut reports "cannot find" and the install URL. (src/agent/provider.rs:664-666)
Read in the code: each install URL starts with https://. (src/agent/provider.rs:73, src/agent/provider.rs:79, src/agent/provider.rs:94)
Read in the code: the test expects the error text to contain "https://". (tests/agent_providers.rs:1001)
Read in the code: rejected also expects exit 2. (tests/agent_providers.rs:310-313)
Read in the code: a vendor guard writes the vendor name and the arguments, then exits 97. (tests/agent_providers.rs:67)
Read in the code: a failed vendor status after a start reports the status and the login command. That message does not use the install URL. (src/agent/provider.rs:749-760)

The test setup sets PATH to the empty bin directory. (tests/agent_providers.rs:997-998)
The test setup does not put the guard directory on that PATH value.
The test setup does not put the process PATH on that PATH value.
The empty bin directory has no vendor file from this test. (tests/agent_providers.rs:48-50, tests/agent_providers.rs:995-1002)

A vendor CLI that is installed only on the system PATH is not on the PATH value that this test sets.
The guard does not stop this start, because the test PATH value does not include the guard directory.
The empty PATH value stops the start.
The code shows that stop as NotFound and as the install-page error. (src/agent/provider.rs:664-666)
The test assertion for "https://" matches that install-page error. (tests/agent_providers.rs:1001, src/agent/provider.rs:73, src/agent/provider.rs:79, src/agent/provider.rs:94)

The subscription calls still stop before a real vendor CLI start.
The stop is the test PATH, which is only the empty bin directory, and the NotFound path in run_subscription. (tests/agent_providers.rs:997-998, src/agent/provider.rs:658-666)
This exception is only a mismatch with the literal S40 wording.
The test cannot start a real vendor CLI from the system PATH with this PATH value.
The test does not need an installed vendor CLI.
The test does not need a vendor login.

## Review notes checked against the code

Read in the code: validate_endpoint rejects a non-loopback endpoint without --allow-external-send. The key is read after that check. (src/agent/provider.rs:309-310, src/agent/provider.rs:840-841)
Read in the code: file:///tmp/x fails because the endpoint must start with http:// or https://. (src/agent/provider.rs:271-274, tests/agent_workflow.rs:907)
Read in the code: http://localhost@evil.com/v1 fails because the authority is invalid. (src/agent/provider.rs:277-278, tests/agent_workflow.rs:906)
Read in the code: local_only_guards_stop_each_external_start calls API generate with --allow-external-send and no --endpoint. (tests/agent_providers.rs:1085)
Read in the code: the curl guard records "curl external" and exits 97. (tests/agent_providers.rs:80)
Read in the code: the same test does not install a subscription double, so the vendor guard is first after the empty bin directory. (tests/agent_providers.rs:1079-1101, tests/agent_providers.rs:111-118)
Read in the code: failure_of_a_missing_vendor_names_the_install_page sets PATH to the empty bin directory. (tests/agent_providers.rs:997-998)
Read in the code: generate_rejects_missing_api_key_and_never_leaks_secret unsets OPENAI_API_KEY, then gives the OpenAI endpoint with --allow-external-send. (tests/agent_workflow.rs:1010-1018)

The review notes agree with the code at the checked commit.

## Classification summary

- Exception 1, API calls: the curl guard stops the send. The exception is only a mismatch with the literal S40 wording. (tests/agent_providers.rs:74-80, tests/agent_providers.rs:1084-1093)
- Exception 1, subscription calls: the vendor guard stops the start. The exception is only a mismatch with the literal S40 wording. (tests/agent_providers.rs:64-68, tests/agent_providers.rs:1088-1099)
- Exception 2: resolve_api_key stops the send after the test unsets OPENAI_API_KEY. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:338-344, src/agent/provider.rs:841, tests/agent_workflow.rs:1010-1022)
- Exception 3, https://api.openai.com/v1/chat/completions: validate_endpoint stops the send. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:309-310, tests/agent_workflow.rs:903)
- Exception 3, http://example.com/v1: validate_endpoint stops the send. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:309-310, tests/agent_workflow.rs:904)
- Exception 3, http://localhost.evil.com/v1: validate_endpoint stops the send. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:307-310, tests/agent_workflow.rs:905)
- Exception 3, http://localhost@evil.com/v1: validate_endpoint stops the send because the authority is invalid. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:277-278, tests/agent_workflow.rs:906)
- Exception 3, file:///tmp/x: validate_endpoint stops the send because the scheme is not http or https. The exception is only a mismatch with the literal S40 wording. (src/agent/provider.rs:271-274, tests/agent_workflow.rs:907)
- Exception 4: the PATH value is only the empty bin directory. That PATH and the NotFound path stop the start. A vendor CLI on the system PATH does not start. The exception is only a mismatch with the literal S40 wording. (tests/agent_providers.rs:997-998, src/agent/provider.rs:664-666)

None of these exceptions shows a test that can send a request or start a real vendor CLI under the setup and the code at the checked commit.

## Open items

TASK-20, DOD-11, OD-01, OF-01, and OF-02 stay open. This record claims no product benefit.
