# TASK-20 follow-up

Document mode: Reference.

This file records the TASK-20 follow-up.
This follow-up checks the two TASK-20 points that the approved record left unconfirmed.
Those two points are the Codex logged-in status text, and the Grok sandbox profile `strict`.
The approved record is `docs/providers/task20-vendor-cli.md`.
The date of the follow-up checks is 24 December 2026, about 09:16 PT.
No login started.
No model prompt was sent.
No paid live call ran.
The quarantine attribute on the Mac Codex cask was not removed.
This record stores no credential.
This record claims no product benefit.
This record does not change CLI code or CLI signatures.

Each result below is a measured or quoted finding from the attached TASK-20 follow-up.

## Codex logged-in status text

The installed Linux Codex CLI 0.180.0 binary contains the text `Logged in using ChatGPT`.
The same binary contains `Not logged in`.

The public source `codex-rs/cli/src/login.rs` prints `Logged in using ChatGPT` and exits 0 for ChatGPT authentication modes.
The source file is on the openai/codex main branch.
The source was fetched on 24 December 2026.
The source prints that text and exits 0 when the stored authentication mode is ChatGPT or ChatGPT auth tokens.
Source: https://raw.githubusercontent.com/openai/codex/main/codex-rs/cli/src/login.rs

This is not an observed `codex login status` output from a logged-in install.
The earlier status run exited 1 with `Not logged in`.
No login was started.
TASK-20 stays open for the observed logged-in status form.

## Grok sandbox profile strict

https://docs.grok.com/build/features/sandbox lists `strict` as a built-in profile.
The page lists `strict` in the profile table.
The page says child-network blocking for `strict` is enforced on Linux only and is a no-op on macOS.
The page also names `read-only` for that Linux-only child-network blocking.

`grok doctor` did not validate the profile name, because both `strict` and an unknown profile name exited 0.
`grok --sandbox strict doctor` exited 0 on Grok 1.0.116.
`grok --sandbox definitely-not-a-profile doctor` also exited 0.
The installed CLI still does not prove that it accepts `strict` as distinct from an unknown profile.
The public documentation does name `strict` as a built-in profile.

## TASK-20 status

TASK-20 stays open.

## Open conditions

DOD-11 stays open.
No paid live call ran.
OD-01 stays open for the Claude subscription path.

## What this record does not answer

This record does not show an observed `codex login status` output from a logged-in install.
This record does not show that the installed Grok CLI validates the profile name `strict`.
This record does not close DOD-11.
This record does not release the Claude subscription path.
