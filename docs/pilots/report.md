# Six pilot projects before the first CLI release

Document mode: Reference.

## Question

The question is whether six permitted pilot projects can run the comparison in the proposal.
The comparison measures reserved historical defects.
The refund examples are not part of this comparison.

## Done check

Each of the six project slots has a record.
Each record states the license, the source revision, and the reserved defect.
Each comparison step is completed, failed, or not run.
Each step has a command or a reason.
No score is invented.

## Terms

- Pilot project: a permitted external repository with documented rules and a historical defect.
- Reserved defect: a historical fault that stays outside the development input.
- Development input: the source snapshot and the original tests that a method may use.
- Conventional score: a PIT or StrykerJS mutation score.
- Coding-agent patch: tests that this agent wrote to raise the conventional score.
- Rulemut patch: tests that `rulemut improve` would write from approved rules.

## Selected projects

The evaluation selected three Java projects and three TypeScript projects.
Each project has a license that allows this use.
Each project has a documented rule and a cited historical defect.

| Slot | Project | License | Fixed revision | Reserved defect |
|---|---|---|---|---|
| Java 1 | Apache Commons Lang | Apache-2.0 | `d1a45e9738de5b3e299bb51e987565dcce55fee6` | Defects4J Lang-1, LANG-747 |
| Java 2 | Apache Commons Math | Apache-2.0 | `86545dab3ed57872ad98b23e46924d67ddad03fc` | Defects4J Math-1, MATH-996 |
| Java 3 | Apache Commons Codec | Apache-2.0 | `37ba197e62d6b60037d18afc33801e6221f1b8c6` | Defects4J Codec-13, CODEC-184 |
| TypeScript 1 | es-toolkit | MIT | `84ae12b596ffd2460eddc4f9691fa4cb44d886e2` | PR 2279, NaN handling in `percentile` |
| TypeScript 2 | date-fns | MIT | `29394724f78d2c0ff23b3c6a9c93965eb5b0ac66` | v3.3.1 rounding fix for `differenceInCalendarDays` |
| TypeScript 3 | Zod | MIT | `bd18314c6d0e29a7890ecea73e206f8bbca54ec9` | Issue 6027, JSON Pointer escapes in `toJSONSchema` |

No project is missing.
The refund examples were not substituted.

## Method

The development snapshot is the fixed revision.
The reserved tests stay outside the development input.
Each method uses the same snapshot and the same development tests.
Java harnesses copy the upstream main sources.
TypeScript harnesses copy the target module and the development tests.
These harnesses are scratch copies.
They are not product code.

Original Defects4J revisions target Java 5 or Java 6.
This host used OpenJDK 8 for the Java harnesses.
Commons Lang needed `ISO-8859-1` source encoding.
Commons Math needed JaCoCo disabled on the original tree.
Those setup facts are measured.

## Reserved defects

### Commons Lang LANG-747

Quoted from Defects4J: `NumberUtils.createNumber("0x80000000")` throws `NumberFormatException` on the buggy revision.
The reserved test is `NumberUtilsTest.TestLang747`.
The buggy revision is `396afc3e4693cfee182efe582455f2d97058c068`.
A scratch driver on the buggy class printed `THROW java.lang.NumberFormatException For input string: "80000000"`.
That observation is measured.

### Commons Math MATH-996

Quoted from Jira: `new Fraction(0.5000000001, 10)` throws an overflow exception.
The reserved tests are `FractionTest.testDigitLimitConstructor` and `BigFractionTest.testDigitLimitConstructor`.
The buggy revision is `d7fd760eb8c5ba8dc7bc30fd565575f2547e0c86`.

### Commons Codec CODEC-184

Quoted from Jira: `isDoubleMetaphoneEqual("", "", false)` throws `NullPointerException`.
The reserved tests are `testCodec184` and `testIsDoubleMetaphoneEqualBasic`.
The buggy revision is `8c145775da55fb33104751199a28809acb657c1f`.

### es-toolkit PR 2279

Quoted from the pull request: `percentile([NaN, NaN, 1, 100], 75)` returned `1` and now returns `NaN`.
The reserved tests are the NaN cases added by that pull request.
The parent revision is `628fc0dae414cfe49792d02005988c470ba4b7a2`.
Issue 2259 is not a reserved defect.
A collaborator closed issue 2259 and kept the current rank formula.

### date-fns v3.3.1

Quoted from commit `29394724f78d2c0ff23b3c6a9c93965eb5b0ac66`: the function used `Math.trunc` instead of `Math.round`.
The parent revision is `ff60d482987214ac9171adc3ea42a66ebb04da05`.
The fix commit did not change `src/differenceInCalendarDays/test.ts`.
No project regression test was available to reserve.

### Zod issue 6027

Quoted from the issue: `z.toJSONSchema` emitted `$ref` `"#/$defs/Shared/User~"` instead of `"#/$defs/Shared~1User~0"`.
The reserved test is the pointer-escape test added by pull request 6144.
The parent revision is `2a5164f5e753650c0dca74801c6cde38ca7be7d8`.
A scratch call on the parent printed `"ref":"#/$defs/Shared/User~"`.
The same call on the fixed revision printed `"ref":"#/$defs/Shared~1User~0"`.
Those observations are measured.

## Completed steps

### Snapshot and license records

The six licenses and revisions in the table above were read from the repositories.
Commons Lang, Commons Math, and Commons Codec carry Apache-2.0 `LICENSE.txt` files.
es-toolkit, date-fns, and Zod carry MIT licenses.

### Original Java class tests on the fixed revisions

Command: `mvn -q -Dtest=NumberUtilsTest test` on Commons Lang with OpenJDK 8 after exclusion of `TypeUtilsTest`.
Result: 82 tests passed.
That run still contained the reserved test.
The development harness later removed that test.

Command: `mvn -q -Djacoco.skip=true -DargLine= -Dtest=FractionTest,BigFractionTest test` on Commons Math with OpenJDK 8.
Result: 52 tests passed.

Command: `mvn -q -Dtest=DoubleMetaphoneTest test` on Commons Codec with OpenJDK 8.
Result: 16 tests passed.

### Development baselines

Each Java harness ran `mvn -q test` twice.
Commons Lang development tests: 81 passed, 0 failed.
Commons Math development tests: 24 plus 26 passed, 0 failed.
Commons Codec development tests: 14 passed, 0 failed.
The two runs collected the same passing counts.

es-toolkit development tests ran `npx vitest run` twice.
Result: 11 tests passed on both runs.

date-fns development tests ran twice.
Result: 12 passed and 1 skipped on both runs.
The skipped test is the DST case.
Rulemut requires a suite with no skips.

Zod development tests ran `pnpm exec vitest run packages/zod/src/v4/classic/tests/to-json-schema.dev.test.ts`.
Result: 192 tests passed.

### Conventional scores on development tests

PIT 1.17.4 ran on each Java harness.
Commons Lang `NumberUtils`: 309 killed of 386 mutants, 80 percent.
Commons Math `Fraction`: 115 killed of 143 mutants, 80 percent.
Commons Codec `DoubleMetaphone`: 332 killed of 565 mutants, 59 percent.
PIT also reported 4 timed-out mutants on Commons Codec.

StrykerJS 10.1.1 ran on two TypeScript harnesses.
es-toolkit `percentile`: 36 killed, 1 timeout, 2 survived, 1 no coverage, 40 mutants, 92.5 percent.
date-fns `differenceInCalendarDays`: 5 killed of 7 mutants, 71.4 percent.

These conventional scores stay separate from rule results.
No Rulemut rule result exists for these projects.

### Coding-agent patches

This agent wrote extra tests.
No paid model API was called.
The model cost is 0.

The patches added 20 lines for Commons Lang, 21 lines for Commons Math, and 17 lines for Commons Codec.
The date-fns patch added one `describe` block with two tests.
The es-toolkit patch added one `describe` block with one test.
Zod received no coding-agent patch.

After the patches, PIT scores were 80 percent, 81 percent, and 59 percent.
Stryker scores were 92.5 percent and 71.4 percent.
Only es-toolkit reached 90 percent.
The other four measured projects stayed below 90 percent.

### Reserved-defect checks on development tests

Development tests ran on each buggy snapshot.
Commons Lang: 81 development tests passed.
Commons Math: 50 development tests passed.
Commons Codec: 14 development tests passed.
es-toolkit: 11 development tests passed.
date-fns: 13 tests passed in `America/New_York`.
Zod: 192 development tests passed on the parent revision.

The reserved tests failed on the buggy Java and es-toolkit snapshots.
The reserved tests passed on the fixed Java and es-toolkit snapshots.
Those observations are measured.

The coding-agent patches also ran on the buggy snapshots.
All measured coding-agent patches passed on the buggy snapshots.
The coding-agent patches detected no reserved defect.

## Failed steps

### Original Java 21 builds of Defects4J trees

Command: `mvn -q -Dtest=NumberUtilsTest test` on OpenJDK 21.
Result: compilation failed because source option 6 is unsupported.
The same failure occurred for Commons Math source option 5 and Commons Codec source option 6.

### Original Commons Lang test compile on OpenJDK 8

Command: `mvn -q -Dtest=NumberUtilsTest test`.
Result: `TypeUtilsTest` failed to compile.
The later class run excluded that file in a scratch copy.

### Original Commons Math tests with JaCoCo

Command: `mvn -q -Dtest=FractionTest,BigFractionTest test` on OpenJDK 8.
Result: the JaCoCo agent aborted the forked VM.

### Rulemut validate on each defect target

Command: `rulemut validate rules.json` on each harness plan.
Commons Lang: exit 2, `Unsupported Java return type`.
Commons Math: exit 2, `Target must name exactly one function`.
Commons Codec: exit 2, `Target must name exactly one function`.
es-toolkit: exit 2, `Unsupported TypeScript parameter type`.
date-fns: exit 2, `Unsupported TypeScript signature`.
Zod was not given a plan.
`toJSONSchema` is not a top-level exported function with the supported types.

### date-fns reserved reproduction

A scratch search in `America/New_York` found 0 inputs where `Math.trunc` and `Math.round` differed.
The original tests also passed after `Math.trunc` was restored.
The reserved defect was not reproduced by that search.

### First coding-agent Codec test

The first Codec agent test expected `PN` for `phone`.
The observed value was `FN`.
That test failed.
The later Codec agent patch removed that assertion.

## Not-run steps

### Rulemut run and improve

`rulemut run` and `rulemut improve` did not run.
Validate rejected each attempted plan.
No Rulemut patch exists.
No approved rule result exists.

### Independent rule approval

No independent rule owner approved rules.
This evaluation did not contact project owners.
Human rule-writing time was not measured.

### Zod StrykerJS

StrykerJS did not run on Zod.
The Zod suite needs the monorepo Vitest projects and extra validators.
A bounded harness for that suite was not completed.

### Paid model generation

`rulemut agent generate` did not call a paid provider.
Kane has not approved a paid model step.
That step stays blocked.

### Person-written rules

A person did not write rules for these pilots.
The time for that work is missing evidence.

## Comparative result

The reserved-defect checks do not support a comparative benefit.
Development tests missed each reproduced reserved defect.
Coding-agent patches also missed each reproduced reserved defect.
Rulemut produced no patch.
This record claims no product benefit.

## Limits

The harnesses are not the original project layouts.
PIT and StrykerJS ran on those harnesses.
The conventional scores do not bind to a full upstream revision.
date-fns skipped one test outside `America/New_York`.
The writing review checked sentence length and term consistency.
No formal ASD-STE100 dictionary audit was performed.
