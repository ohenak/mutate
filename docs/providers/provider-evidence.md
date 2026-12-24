# Provider evidence

Document mode: Reference.

The writer read the source pages or their search excerpts on 2026-12-23. The writer installed and ran no vendor CLI. The writer made no model API call.

For the first CLI release, the specified codebase is the one module and the one function that the plan names. Rulemut does not discover modules or functions automatically.

## Summary

| Provider | API path | Subscription path in Rulemut |
| --- | --- | --- |
| Claude (Anthropic) | `POST https://api.anthropic.com/v1/messages` | Not released while `OD-01` is open |
| GPT (OpenAI) | `POST https://api.openai.com/v1/chat/completions` | Codex CLI, `codex exec` |
| Grok (xAI) | `POST https://api.grok.com/v1/chat/completions` | Grok Build CLI, `grok --prompt-file` |
| Gemini (Google) | `POST https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent` | Absent |
| Other | `command`, or an OpenAI-compatible endpoint | Wrapper for another official CLI through `command` |

## Claude (Anthropic)

### API

- Key variable: `ANTHROPIC_API_KEY`. Source: <https://platform.claude.com/docs/en/api/overview>
- The source lists `x-api-key` as a "Legacy fallback for `Authorization`". The current Rulemut header stays valid.
- Retired model: `claude-sonnet-4-20250514`, the current Rulemut default, has retirement date June 15, 2026.
- Active model: `claude-sonnet-5-6`. Source: <https://platform.claude.com/docs/en/about-claude/model-deprecations>

### Subscription

- Login: `claude auth login`. Plans: Pro, Max, Ultra, Team, and Enterprise. Source: <https://code.claude.com/docs/en/authentication>
- Status: `claude auth status` returns JSON with `authMethod`. Source: <https://code.claude.com/docs/en/cli-reference>
- Non-interactive mode: `claude -p`. Source: <https://code.claude.com/docs/en/headless>
- Key precedence: "In non-interactive mode (`-p`), the key is always used when present." This quote refers to `ANTHROPIC_API_KEY`.
- Bare mode: "`--bare` is the recommended mode for scripted and SDK calls that don’t need hooks, and will become the default for `-p` in a future release."
- Bare mode limit: "bare mode doesn’t use your subscription login".
- Project settings: without `--bare`, `claude -p` runs project hooks, "even in a folder you’ve never trusted."
- Input limit: "Piped stdin is capped at 10MB."
- Error field: check `is_error` before `result`.

### Terms

Source: <https://code.claude.com/docs/en/legal-and-compliance>

- "Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users."
- "developers may not collect, store, or intermediate Claude.ai credentials or session tokens"
- "Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription"
- "preinstalling or running Claude Code in your products or services (e.g. in hosted sandboxes or other agent infrastructure) requires agreeing to our Commercial Terms of Service and complying with the conditions below"

The pages do not state whether a local open-source CLI that starts `claude -p` is such a product. Refer to `OD-01`.
The Claude API-key path can stay. Do not release the Claude subscription path while `OD-01` is open.

## GPT (OpenAI)

### API

- Key variable: `OPENAI_API_KEY`. Source: <https://developers.openai.com/api/reference/overview>
- Separate billing: "Not included: API usage is separate and billed independently." Source: <https://help.openai.com/en/articles/6950777-what-is-chatgpt-plus>
- Separate billing: <https://help.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform>
- Deprecated model: `gpt-4o-mini`, the current Rulemut default, has shutdown date January 14, 2027.
- Replacement: `gpt-6-luna`. Source: <https://developers.openai.com/api/docs/deprecations>
- `gpt-6-luna` supports Chat Completions, with default `reasoning.effort` `medium`. Source: <https://developers.openai.com/api/docs/models/gpt-6-luna>
- Third-party reports show HTTP 400 for `temperature` at this effort: <https://aivax.net/blog/temperature-not-supported-with-this-model-gpt-6-reasoning-effort/>. The writer did not run this request.

### Subscription

- Login: `codex login` with ChatGPT. Source: <https://learn.chatgpt.com/docs/auth>
- Non-interactive mode: "`codex exec` reuses saved CLI authentication by default." Source: <https://learn.chatgpt.com/docs/non-interactive-mode>
- Arguments: <https://learn.chatgpt.com/docs/developer-commands?surface=cli>
- Status: `codex login status` will "Print the active authentication mode and exit with 0 when logged in."
- Status text "Logged in using ChatGPT" comes from vendor source code, not from the documentation: <https://github.com/openai/codex/blob/main/codex-rs/cli/src/login.rs>
- Vendor guidance: "Use API key authentication for programmatic Codex CLI workflows, such as CI/CD jobs." Source: <https://learn.chatgpt.com/docs/auth>

### Direct sign-in contract (not selected)

OpenAI publishes Sign in with ChatGPT for open-source local apps. The contract needs no client secret and no partner API key.

- Quickstart: <https://developers.openai.com/siwc/quickstart>
- Registration and sign-in: <https://developers.openai.com/siwc/token-sharing-open-source/sign-in>
- Inference: <https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference>
- Cookbook: <https://developers.openai.com/cookbook/articles/sign-in-with-chatgpt>
- Quote: "ChatGPT plan usage is available to all open-source partners and selected private clients."

The first registration uses `client_id=dynamic_agent_client`, PKCE, and a loopback callback. Rulemut would store OAuth tokens. Decision `D-07` keeps the Codex CLI path.

## Grok (xAI)

### API

- Key variable: `XAI_API_KEY`. Base URL: `https://api.grok.com/v1`. Source: <https://docs.grok.com/developers/quickstart>
- Endpoint: <https://docs.grok.com/developers/model-capabilities/legacy/chat-completions>
- Deprecation: "Chat Completions is deprecated and delivers strictly worse performance than the Responses API."
- Model: `grok-4.7`. Source: <https://docs.grok.com/developers/models>
- Other xAI pages also name `api.x.ai` as the API host. Source: <https://docs.grok.com/build/enterprise>

### Subscription

- Login: `grok login`, or `grok login --device-auth`. Source: <https://docs.grok.com/build/cli/reference>
- Headless mode: <https://docs.grok.com/build/cli/headless-scripting>
- `--prompt-file`, `--deny`, and the `text` output field: <https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/14-headless-mode.md>
- Subscription: "Grok Build is sold as part of The X Subscription". Source: <https://docs.grok.com/build/agents-window/models-and-pricing>
- Credential order: "`model.api_key` > `model.env_key` > active session token > `XAI_API_KEY`". Source: <https://docs.grok.com/build/enterprise>
- Sessions: "Headless runs are saved as sessions".
- Status command: the CLI reference lists none.
- `~/.grok/auth.json` is not a documented third-party contract. Rulemut does not read this file.

## Gemini (Google)

### API

- Key variable: `GEMINI_API_KEY`. Source: <https://ai.google.dev/gemini-api/docs/api-key>
- The source states: "The Gemini API rejects requests from unrestricted standard keys."
- Deprecated model: `gemini-2.5-flash`, the current Rulemut default, routes to `gemini-3.5-flash-lite` from December 1, 2026.
- Source: <https://ai.google.dev/gemini-api/docs/deprecations>

### Subscription

Rulemut has no Gemini subscription path.

- "Starting June 18, 2026, Gemini Code Assist IDE extensions stopped serving requests for the Gemini Code Assist for individuals, Google AI Pro, and Google AI Ultra tiers. This also applies to usage of Gemini CLI."
- Source: <https://developers.google.com/gemini-code-assist/docs/deprecations/code-assist-individuals>
- Announcement: <https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/>
- Conflict: <https://geminicli.com/docs/get-started/authentication/> still lists Google AI Pro and Ultra sign-in. The writer uses the newer retirement notice.
- Headless mode reference: <https://geminicli.com/docs/cli/headless/>
- Organization licenses for Gemini Code Assist follow a separate schedule. Rulemut does not support them.
- Google names Antigravity CLI as the replacement. The writer did not evaluate it.

## Other providers

| Method | API path | Subscription path | Source |
| --- | --- | --- | --- |
| OpenAI-compatible endpoint | `--provider openai --endpoint <url> --api-key-env <VAR> --model <id>` | Absent | `src/agent/provider.rs` |
| Command wrapper | The wrapper calls any API | The wrapper calls another official CLI | `README.md`, `src/agent/provider.rs` |
| New named provider | Source change that `S38` specifies | Source change and new vendor evidence | `docs/providers/specification.yaml` |

A wrapper controls its own network use and credentials. Rulemut cannot verify either one.
