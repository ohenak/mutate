# S40 local test boundary

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not make a paid live call.
This record does not start a login.
This record claims no product benefit.

Checked commit: d4790e845ac1af3e0479cce38d9711decc476c31.
The writer read the test files and docs/providers/specification.yaml at that commit.
The writer then ran the provider tests on that commit.

## Test files checked

- tests/agent_providers.rs
- tests/agent_workflow.rs
- tests/engine_acceptance.rs
- tests/engine_execution.rs
- tests/engine_isolation.rs
- tests/engine_phase_regressions.rs
- tests/engine_review_regressions.rs
- tests/engine_validation.rs
- tests/release_gaps.rs

Only tests/agent_providers.rs and tests/agent_workflow.rs call agent generate.
The engine test files call the mutation engine.
tests/release_gaps.rs calls rulemut run.
tests/agent_workflow.rs has no subscription generate call.

## S40

docs/providers/specification.yaml S40 states:
"Automated provider tests reach only loopback servers and vendor doubles, and they use sentinel keys."

The checks are:
- Each API test gives a loopback --endpoint or expects the consent error.
- Each subscription test puts vendor doubles first on PATH.
- No test needs an installed vendor CLI, a vendor login, or a real key.

## API tests

Most API generate calls give a loopback --endpoint on 127.0.0.1, localhost, or [::1].
The loopback servers in these tests bind to a local address.

These API tests give a loopback --endpoint:
- auth_options_accept_api_as_the_default_value
- api_provider_uses_the_specified_default_timeout
- credential_values_stay_out_of_each_channel, for the API generate calls
- unapproved_candidates_come_from_each_response_path, for the API generate call
- failure_of_an_api_reports_the_status_and_keeps_existing_files
- credential_placeholder_does_not_change_the_answer
- extension_examples_in_the_readme_work, for the README endpoint example
- generate_openai_anthropic_gemini_via_loopback
- generate_enforces_import_validation_and_citations
- generate_and_approve_accepts_phase2_typed_rules_and_operators
- api_provider_names_send_the_specified_request
- api_provider_rejects_a_truncated_answer

auth_options_reject_incompatible_values_before_any_start gives a loopback --endpoint on the gpt call that uses --auth oauth.
That test rejects the options before a start.

consent_is_required_before_any_start_or_send calls API generate with no --endpoint and no --allow-external-send.
It expects the consent error that names --allow-external-send.

generate_rejects_non_loopback_without_allow_external_send has two kinds of API call.
The loopback calls give --endpoint on 127.0.0.1, localhost, or [::1].
The other calls give these endpoints and expect an error:
- https://api.openai.com/v1/chat/completions
- http://example.com/v1
- http://localhost.evil.com/v1
- http://localhost@evil.com/v1
- file:///tmp/x
The test asserts that each of those calls returns an error.
The test does not assert the consent error text.
file:///tmp/x fails because the endpoint must start with http:// or https://.
http://localhost@evil.com/v1 fails because the authority is invalid.
The other three endpoints are non-loopback.
src/agent/provider.rs rejects a non-loopback endpoint without --allow-external-send.

generate_rejects_missing_api_key_and_never_leaks_secret gives a loopback --endpoint on the missing --api-key-env call and on the HTTP error calls.

These API cases do not give a loopback --endpoint and do not expect the consent error:
- local_only_guards_stop_each_external_start calls API generate with --allow-external-send and no --endpoint.
  The default endpoint is the vendor endpoint.
  A curl guard is first for curl on PATH.
  The guard records "curl external" and exits 97.
  The test expects exit 2.
- generate_rejects_missing_api_key_and_never_leaks_secret unsets OPENAI_API_KEY.
  It then gives https://api.openai.com/v1/chat/completions with --allow-external-send.
  The test expects an error.
  The test does not assert that the error is a missing key.
  src/agent/provider.rs reads the key before it starts curl.
- generate_rejects_non_loopback_without_allow_external_send, for the five endpoints listed above.
  Those calls give a non-loopback or invalid --endpoint.
  The test expects an error and does not assert the consent error text.

tests/agent_workflow.rs does not put curl guards on PATH.
Those API tests call agent::execute in process.
Rulemut starts the curl program from PATH.

## Subscription tests

Sandbox sets PATH to bin, then guard, then the system PATH.
Vendor doubles are written to bin.
When a double is present, it is first on PATH.
The guard scripts for codex, claude, and grok record the start and exit 97.

These subscription tests install doubles in bin:
- auth_options_reject_incompatible_values_before_any_start
- consent_is_required_before_any_start_or_send
- isolation_keeps_the_request_out_of_arguments_and_the_project
- isolation_timeout_stops_the_process_group
- billing_variables_do_not_reach_the_vendor
- login_check_fails_closed
- login_check_accepts_a_claude_subscription_token
- credential_values_stay_out_of_each_channel
- unapproved_candidates_come_from_each_response_path
- failure_of_a_vendor_gives_a_recovery_action

consent_is_required_before_any_start_or_send installs doubles, then expects the consent error before a vendor start.
auth_options_reject_incompatible_values_before_any_start installs doubles, then rejects the options before a start.

These subscription cases do not put a vendor double first:
- failure_of_a_missing_vendor_names_the_install_page sets PATH to the empty bin directory.
- local_only_guards_stop_each_external_start does not install a double.
  The guard is first.
  The test expects the guard to stop the vendor start.

## Installed CLI, login, and real key

The tests use doubles, loopback servers, or an error before a start.
They do not need an installed vendor CLI or a vendor login.
Keys in the tests are sentinel or test values.
Examples are sentinel-key, sentinel-credential-7f3a, and sentinel-openai.
Other examples are sentinel-local-key, sk-test-openai-secret-123, sk-dummy-loopback, and sk-secret-do-not-leak-999.
credential_placeholder_does_not_change_the_answer sets OPENAI_API_KEY to limit.
billing_variables_do_not_reach_the_vendor sets CLAUDE_CODE_OAUTH_TOKEN to subscription-token.
HOME is a temporary directory in the provider sandbox.
tests/agent_workflow.rs does not set HOME.

On this check, codex, claude, and grok were absent from PATH.
The process had no OPENAI_API_KEY, ANTHROPIC_API_KEY, XAI_API_KEY, or GEMINI_API_KEY value.
cargo test --locked --test agent_providers --test agent_workflow -- --test-threads=1 passed.
agent_providers reported 19 passed.
agent_workflow reported 24 passed.

## Open items

TASK-20 stays open.
DOD-11 stays open.
OD-01 stays open for the Claude subscription path.
OF-01 stays open.
OF-02 stays open.

This record claims no product benefit.
