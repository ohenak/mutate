# Provider implementation evidence

Document mode: Reference.

The tests used loopback servers and vendor doubles only. No test and no manual check called a real provider or used a real key.

## Logs

- [red.log](red.log) contains each failing run before its implementation, and the broken variant results.
- [green.log](green.log) contains each passing run after its implementation.

## Trace

| Task | Properties | Test filter | Test file |
| --- | --- | --- | --- |
| `TASK-15` | `P19`, `P20`, `P21` | `source_only`, `citation`, `instructions` | `tests/agent_workflow.rs` |
| `TASK-16` | `P22` | `api_provider` | `tests/agent_workflow.rs` |
| `TASK-17` | `P30` | `source_check` | `tests/agent_workflow.rs` |
| `TASK-18` | `P32` | `assemble` | `tests/agent_workflow.rs` |
| `TASK-18` | `P33`, `DOD-09` | `agent_test` | `tests/agent_providers.rs` |
| `TASK-21` | `P23` to `P29`, `P31` | `auth_options`, `consent`, `isolation`, `billing`, `login`, `credential`, `unapproved`, `failure` | `tests/agent_providers.rs` |
| `TASK-19`, `TASK-22` | `P34` | `extension` | `tests/agent_providers.rs` |
| `TASK-21` | `P35` | `local_only` | `tests/agent_providers.rs` |

## Broken variants

Each variant changed one behavior in a temporary copy. The named test then failed.

| Property | Broken variant | Failed test |
| --- | --- | --- |
| `P19` | restore the "missing documents" rejection | `source_only_request_binds_the_inspected_source` |
| `P20` | accept a citation when only its path matches | `citation_binds_to_source_or_document_only`, `generate_enforces_import_validation_and_citations` |
| `P21` | remove the operator list from the instructions | `instructions_define_the_response_contract` |
| `P22` | map grok to OPENAI_API_KEY | `api_provider_names_send_the_specified_request` |
| `P23` | ignore --endpoint with --auth subscription | `auth_options_reject_incompatible_values_before_any_start` |
| `P24` | start the vendor without a consent check | `consent_is_required_before_any_start_or_send` |
| `P25` | pass the prompt as a command argument | `isolation_keeps_the_request_out_of_arguments_and_the_project` |
| `P25` | stop only the direct child after a timeout | `isolation_timeout_stops_the_process_group` |
| `P26` | start the vendor with the unchanged environment | `billing_variables_do_not_reach_the_vendor` |
| `P27` | accept each status command that exits 0 | `login_check_fails_closed` |
| `P28` | do not redact the vendor output | `credential_values_stay_out_of_each_channel` |
| `P29` | keep the approved value of the response | `unapproved_candidates_come_from_each_response_path` |
| `P30` | check only the standalone rule shape | `source_check_rejects_the_set_and_saves_the_response` |
| `P31` | accept an answer after a non-zero exit | `failure_of_a_vendor_gives_a_recovery_action` |
| `P32` | skip the source digest check | `assemble_rejects_records_that_do_not_match` |
| `P32` | copy the template rules into the plan | `assemble_rejects_records_that_do_not_match`, `assemble_writes_only_the_approved_rules` |
| `P33` | run an existing plan without the equality check | `agent_test_runs_only_the_approved_rule_in_both_languages` |
| `P34` | ignore --api-key-env | `extension_examples_in_the_readme_work` |
| `P35` | point one API test at the default endpoint with consent | `auth_options_accept_api_as_the_default_value` |

The first run did not detect the `P25` process group variant. The timeout test now also limits the elapsed time.
The first `P34` failure came from the location of the temporary copy. The table gives the result after the correction.

## Behavior that existed before this change

- `failure_of_an_api_reports_the_status_and_keeps_existing_files` passed on its first run. The API transport already had this behavior.
- `local_only_guards_stop_each_external_start` passed on its first run, because it checks the test guards.

## Vendor arguments

The vendor CLIs are not installed on the test machine. `TASK-20` stays open. These official pages, read on 2026-12-23, list the arguments:

| Vendor CLI | Source |
| --- | --- |
| `claude` | <https://code.claude.com/docs/en/cli-reference> |
| `claude` | <https://code.claude.com/docs/en/headless> |
| `codex` | <https://learn.chatgpt.com/docs/developer-commands?surface=cli> |
| `codex` | <https://learn.chatgpt.com/docs/non-interactive-mode> |
| `grok` | <https://docs.grok.com/build/cli/headless-scripting> |
| `grok` | <https://raw.githubusercontent.com/xai-org/grok-build/main/crates/codegen/xai-grok-pager/docs/user-guide/14-headless-mode.md> |

The last page lists `--prompt-file`. It also states: "Headless mode does not read piped stdin into the prompt."
Rulemut uses `--prompt-file` so that the request stays out of the process arguments.
Rulemut does not pass `--bare` to Claude, because bare mode skips the subscription login.

## Differences from the specification

| Item | Specification | Implementation | Reason |
| --- | --- | --- | --- |
| `S25` | New default models | `gpt-6-luna`, `claude-sonnet-5-6`, `grok-4.7`, and `gemini-3.5-flash-lite` | Independent review finding F1 |
| `S26` | Default timeout of 300 seconds | 300 seconds for API and subscription runs, and 60 seconds for command | Independent review finding F2 |
| `S28` | Extra isolation flags for Codex, Claude, and Grok | Rulemut passes only the documented flags from coordinator override 2 | Vendor CLIs are not installed, and extra flags are unverified |
| `S28` | `--ignore-user-config` and `--ignore-rules` for Codex | Both arguments are absent | Coordinator override 2, and a keyring login can fail with `--ignore-user-config` |
| `S29` | Empty working directory | The Grok prompt file sits beside that directory | The request must stay out of the process arguments |

## Open conditions

- `DOD-11`: no real provider path has a check.
- A live provider path still needs an account owner check under `DOD-11`.
