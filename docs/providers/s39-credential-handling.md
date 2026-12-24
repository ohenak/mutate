# S39 credential handling

Date: 24 December 2026.
This is a private documentation record.
This record does not change code.
This record does not make a paid live call.
This record does not start a login.
This record claims no product benefit.

Checked branch: cursor/rulemut-cli-providers-1a1c.
Checked commit: d4790e845ac1af3e0479cce38d9711decc476c31.
Checked files: src/agent/provider.rs and docs/providers/specification.yaml.

## S39

docs/providers/specification.yaml S39 states:
"Rulemut keeps each credential out of process arguments, output files, and messages."

The checks are:
- API keys stay in environment variables and pass to curl on standard input.
- Rulemut opens no file under ~/.codex, ~/.claude, or ~/.grok.
- Rulemut redacts the API key from provider error text.

## API keys and curl

resolve_api_key reads the key from an environment variable.
It does not read a credential file.
The default names are OPENAI_API_KEY, ANTHROPIC_API_KEY, XAI_API_KEY, and GEMINI_API_KEY.
--api-key-env can name another variable.

run_http_provider puts the key in a header string:
- OpenAI and Grok: Authorization: Bearer
- Anthropic: x-api-key
- Gemini: x-goog-api-key

That header is written into the curl configuration text.
curl starts with --config -.
The configuration text, including the header, is written to curl standard input.
The curl argument list does not contain the key.
--data-binary names the request body file.
That body file holds the request payload, not the key.

## Vendor credential directories

src/agent/provider.rs has no path under ~/.codex, ~/.claude, or ~/.grok.
The code does not open a file under those directories.
This record checks the Rulemut source.
It does not observe a vendor CLI process.

## Redaction of provider error text

scrub_secret replaces a non-empty API key with [REDACTED].
curl start errors, curl configuration write errors, curl execution errors, failed HTTP requests, and non-UTF-8 responses pass through scrub_secret with the API key.
A non-success HTTP status body passes through scrub_secret before the error message uses it.

scrub_answer skips a secret shorter than 8 characters.
scrub_secret does not use that length limit.
The HTTP success body uses scrub_answer.
That body can be saved later if a check fails.

Subscription output uses the SECRET_ENV values for redaction.

## Process arguments, output files, and messages

The curl argument list does not contain the API key.
The request body file does not contain the API key.
The Grok prompt file contains the request prompt, not an API key.
The saved proposal file and the rejected response file come from the provider answer after redaction.
A missing key error names the environment variable.
It does not print the key value.

Limit: scrub_answer does not redact an API key that is shorter than 8 characters.
A saved answer can keep such a short value.
This record does not change that behavior.

## Open items

TASK-20 stays open.
DOD-11 stays open.
OD-01 stays open for the Claude subscription path.
OF-01 stays open.
OF-02 stays open.
