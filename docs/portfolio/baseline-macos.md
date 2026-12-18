# macOS baseline verification

Document mode: Reference.

Verified revision: `849650b` on `main`.

## Actions completed

- Removed merged worktrees `.worktrees/engine` and `.worktrees/agent-integration`.
- Deleted merged branches `feature/engine` and `feature/agent-integration`.
- Restored locked TypeScript dependencies under `examples/typescript/node_modules` from the validated package lock.

## Serial test result

Command:

```sh
cargo test --locked -- --test-threads=1
```

Environment: Rust 1.100.1, Maven 3.9.9, OpenJDK 17.0.19, and Node 24.20.0 on macOS.

Observed: all 39 tests passed in 25m18s with 0 failures and 0 ignored tests.

- `src/lib.rs`: 3 passed
- `tests/agent_workflow.rs`: 8 passed
- `tests/engine_acceptance.rs`: 9 passed (1360.52s)
- `tests/engine_execution.rs`: 4 passed (1.01s)
- `tests/engine_isolation.rs`: 2 passed (0.01s)
- `tests/engine_phase_regressions.rs`: 4 passed (18.52s)
- `tests/engine_review_regressions.rs`: 6 passed (133.59s)
- `tests/engine_validation.rs`: 3 passed (0.01s)
