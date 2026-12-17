# Rulemut 0.1 · Rust prototype

Use Rust stable with Cargo, a JDK with javac and Node.js 24. Run from the extracted rulemut directory. Cargo downloads locked dependencies on the first build. Only use trusted plans and sources. Each process runs with your permissions. A temporary folder is not a sandbox.

```sh
cargo test --locked
cargo build --locked
./target/debug/rulemut validate examples/java/rules.json
./target/debug/rulemut run examples/java/rules.json
# Expected exit 1. Continue with the next command.
./target/debug/rulemut improve examples/java/rules.json java-candidate
./target/debug/rulemut validate examples/typescript/rules.json
./target/debug/rulemut run examples/typescript/rules.json
# Expected exit 1. Continue with the next command.
./target/debug/rulemut improve examples/typescript/rules.json ts-candidate
```

Use new output folders for each improvement. Run commands separately. The original tests miss RF-01 and RF-03. The proposed tests catch both faults. The CLI never edits the original files. It creates RuleTests.java or rules.test.mts separately. It does not load candidate files on subsequent runs.

Exit codes are 0 for success, 1 for surviving faults, 2 for bad arguments or invalid plans, 3 for execution errors or inconclusive results and 4 for a baseline rule failure. Diagnostics go to stderr.

This prototype supports only the standalone refund signature and files in examples. The rules define unique literal replacements and integer inputs. A witness checks expected behavior independently of the original tests. Each process has a 30 second timeout. The prototype treats every severity as required. It uses stderr patterns to classify failures. Those patterns can misclassify results. Node strips supported types without checking them. No general Java or TypeScript project discovery, JUnit, Vitest, Python or AI is included.

See the HTML proposal for the release contract. The release command syntax and plan schema differ from the prototype.
