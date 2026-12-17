# Validation phase evidence

Document mode: Reference.

R01 partial implementation validates versioned plans and selects Tree-sitter nodes.
The missing-file test failed against the initial permissive validator, then passed with plan loading.
Both framework fixture plans produce three rules and three distinct changes.

Execution and improvement remain unimplemented. Their public entry points fail closed with exit code 3.
This phase does not satisfy F1 or the full T01–T15 matrix.
Target signature validation and return-name binding require additional checks before acceptance.
