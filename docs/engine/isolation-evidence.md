# Execution isolation evidence

Mode: reference.

The execution-copy helper retains prepared `target`, `build`, and `node_modules` contents. Each copy owns its files. Git metadata and `.rulemut` reports remain excluded. Initial source isolation still excludes `target`.

Internal file symlinks become independent files. External links and directory links return errors. The copy compares resolved links with a canonical project root, including filesystem aliases.

## Focused verification

Command: `CARGO_TARGET_DIR=/private/tmp/mutate-isolation-target RUSTUP_HOME=/private/tmp/mutate-tools/rustup CARGO_HOME=/private/tmp/mutate-tools/cargo PATH=/private/tmp/mutate-tools/cargo/bin:$PATH cargo test --test engine_isolation`.

Red: the initial helper delegated to `isolated(root)`. The compiled-artifact assertion failed with `NotFound` because `target/classes/A.class` was absent. The internal-link test also exposed the existing canonical-root alias issue.

Green: both tests passed after the copy retained prepared outputs and canonicalized the root. Tests check source, artifact, dependency and state independence between executions. They also check original-source preservation, initial target exclusion, internal-link materialization, external-link rejection and directory-cycle rejection.

This evidence covers the helper interface. Adapter suite and witness integration requires a separate check.

Terms: prepared project means the project after setup and compilation; execution copy means the disposable files for one observation.
