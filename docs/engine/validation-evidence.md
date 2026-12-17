# Validation repair evidence

Document mode: Reference.

Independent review reproduced invalid scope, visibility, signature, nested targets, substring return names, and conditional locals passing validation.
The repaired validator checks the package and class, top-level export, exact three-input signature, and direct preceding declarations.
`cargo test --locked --test engine_validation` covers both valid framework plans and eighteen invalid variants.
The earlier review provides the failing observations. These repairs preserve the public plan structures.
