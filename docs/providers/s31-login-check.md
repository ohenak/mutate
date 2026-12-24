# S31 login check

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not start a login.
This record claims no product benefit.

Checked branch: cursor/rulemut-cli-providers-1a1c.
Checked commit: d4790e845ac1af3e0479cce38d9711decc476c31.
Checked files: src/agent/provider.rs and docs/providers/specification.yaml.

## S31

docs/providers/specification.yaml S31 states:
"Before a Claude or GPT subscription run, Rulemut stops unless the vendor status command shows a subscription login."

The checks are:
- anthropic command: claude auth status. Accept: Exit 0, and JSON authMethod equals claude.ai or oauth_token.
- openai command: codex login status. Accept: Exit 0, and standard output or standard error contains "Logged in using ChatGPT".
- grok command: None, because the documentation lists no status command. Accept: The run fails when the vendor CLI reports no login.
- output_rule: Rulemut never prints or stores the status output.

## Claude status check

At provider.rs lines 681 to 686, the code runs claude auth status.
It accepts the check when the exit status is success and the JSON field authMethod is claude.ai or oauth_token.
The JSON parse uses standard output only.

## Codex status check

At provider.rs lines 674 to 679, the code runs codex login status.
It accepts the check when the exit status is success and standard output or standard error contains "Logged in using ChatGPT".

## Grok

At provider.rs lines 688 and 689, Grok has no status command.
The code sets signed_in to true for Grok.
The comment says: Grok documents no status command. The run itself fails without a login.
If the later Grok run fails, the error can include a tail of that run output and the login command. That failure is the vendor run.

## Failed login check

At lines 691 to 695, if signed_in is false, run_subscription returns an error before it builds the vendor run arguments.
The error says that the vendor shows no subscription login, and it names the login command.
The error does not include the status output.
The vendor run command starts only after this check.

## Status output

The comment at line 672 says that the status output can hold account data, so no message includes it.
The failed-check error does not print the status output.
The status output stays in the local status value. The code does not write that value to a file.
The prompt file write at line 728 writes the request prompt.

## Open items

TASK-20 stays open. The Codex logged-in status form is not observed in this record.
DOD-11 stays open.
OD-01 stays open for the Claude subscription path.
OF-01 stays open.
OF-02 stays open.
