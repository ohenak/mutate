# Rulemut JSON schemas

[Plan version 1](plan-v1.schema.json) describes the approved input for `validate`, `run` and `improve`.
[Report version 1](report-v1.schema.json) describes `report.json` from `run` and `improve`.

Both schemas use JSON Schema Draft 7. A plan identifies its version with `version`. A report identifies its version with `schema_version`. Each schema accepts only version 1. Consumers select the schema that matches the document version.

The engine uses typed checks to read plans. It rejects duplicate JSON keys and duplicate rule IDs. It resolves paths inside the project and checks the target function signature. It checks that each approved change matches one syntax node and follows the operator rules. These checks require the original JSON text or project source.

| Verdict | Exit code |
| --- | ---: |
| `PASS` | 0 |
| `FAIL` | 1 |
| `INVALID` | 2 |
| `INCOMPLETE` | 3 |
| `RULE_MISMATCH` | 4 |

A rejected plan has null counts and empty evaluation arrays. Its `errors` array contains a stable code such as `INVALID_PLAN` or `STALE_TARGET`. An evaluation that stops before scoring can retain baseline results and process records that it already collected.

The report schema requires the evidence containers and checks their top-level types. Adapter and stage records can have different fields. Rulemut calculates counts and checks the relationships between rules, mutants, process records and snapshot digests during evaluation.

[Validation evidence](evidence.md) identifies the checked files and results.
