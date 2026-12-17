# Schema validation evidence

AJV 8.20.0 compiled both Draft 7 schemas with `strict: true` and `allErrors: true`. The Java and TypeScript reports came from native framework runs. The early invalid report and the rejected documents were test samples.

The check used the AJV installation in `/private/tmp/mutate-native-stryker/node_modules/ajv`. The command ran from the engine worktree as `node /private/tmp/mutate-schema-check.cjs` and exited 0.

```text
docs/engine/fixtures/java/rules.json: valid
/private/tmp/mutate-native-business-java/report.json: valid
docs/engine/fixtures/typescript/rules.json: valid
/private/tmp/mutate-native-business-typescript/report.json: valid
Unknown plan field: rejected (additionalProperties)
String timeout: rejected (type)
Wrong runner: rejected (const)
Wrong plan version: rejected (const)
Missing count: rejected (required)
String count: rejected (type)
Negative count: rejected (minimum)
Wrong report version: rejected (const)
Early invalid report: valid
Early report with missing diagnostic: rejected (minItems)
Early report with process record: rejected (maxItems)
```
