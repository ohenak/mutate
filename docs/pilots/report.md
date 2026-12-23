# Six pilot projects before the first CLI release

Document mode: Reference.

## Question

The question is whether each selected project has a cited historical defect on a target that the current CLI accepts.
The comparison then runs on each accepted target.
The CLI signature limits stay unchanged.

## Done check

Each of the six projects has a signature check.
Each accepted target has a completed comparison or a recorded failure.
Each blocked project has a `rulemut validate` exit and message.
No score is invented.

## Terms

- Supported target: a function whose signature the current CLI accepts.
- Reserved defect: a historical fault that stays outside the development input.
- Development input: the source snapshot and the original tests that a method may use.
- Conventional score: a PIT or StrykerJS mutation score.
- Coding-agent patch: tests that this agent wrote without a paid model.
- Rulemut patch: tests that `rulemut improve` writes from approved rules.

## Signature limits

Quoted from the README: Java targets accept `public static` methods with `int`, `long`, `double`, `boolean`, or `String` types.
Quoted from the README: TypeScript targets accept top-level exported functions with `number`, `boolean`, or `string` types.
The code also rejects TypeScript default parameters, optional parameters, and type parameters.
Those limits were not changed.

## Selected projects and signature results

The first reserved defects stayed outside the CLI limits.
This continuation searched each same project for another cited historical defect on a supported target.

| Slot | Project | Supported target | Reserved defect | Result |
|---|---|---|---|---|
| Java 1 | Apache Commons Lang | `NumberUtils.isNumber(String)` | Defects4J Lang-24, LANG-664 | Comparison completed |
| Java 2 | Apache Commons Math | `MathUtils.gcd(int, int)` | Defects4J Math-94, MATH-238 | Comparison completed |
| Java 3 | Apache Commons Codec | none found | Defects4J Codec-13, CODEC-184 | Blocked by signature limits |
| TypeScript 1 | es-toolkit | `deburr(str: string)` | PR 2124, non-Latin letters | Comparison completed |
| TypeScript 2 | date-fns | `hoursToMinutes(hours: number)` | commit `c0aa54cc`, negative conversion | Comparison completed |
| TypeScript 3 | Zod | `floatSafeRemainder(val: number, step: number)` | issue 5792, PR 5793 | Comparison completed |

## Completed comparisons

### Commons Lang LANG-664

The fixed revision is `8e2f4ddb9a1ecd7a1bf7d752c2c891d630287036`.
The buggy revision is `7df70a8c6b14452767ac932a14640e32a1dc16da`.
Quoted from Jira: `NumberUtils.isNumber(String)` returns true for `"1.1L"`.
The reserved assertion is `assertFalse(NumberUtils.isNumber("1.1L"))`.
That assertion stayed outside the development tests.

Development tests ran twice on the fixed harness.
Both runs passed 51 tests.
PIT 1.17.4 killed 286 of 361 mutants, 79.2 percent.
The coding-agent patch added 13 lines.
After that patch, PIT killed 287 of 361 mutants, 79.5 percent.

On the buggy snapshot, 51 development tests passed.
The coding-agent tests also passed.
The reserved test failed with `isNumber(String) LANG-664 failed`.

`rulemut validate` exited 0.
`rulemut run` used the original 51 tests and exited 0.
The run killed 2 of 2 rule mutants.
`rulemut improve` exited 0.
The improve report states `No confirmed survivors eligible for improvement`.
Rulemut wrote no new test file.
The Rulemut patch therefore detected no reserved defect.

### Commons Math MATH-238

The fixed revision is `dabf3a5beb9ab697d570154b9961078a8586c787`.
The buggy revision is `4564adbf19ebc6da19befcc7dbef310a00b4de13`.
Quoted from Jira: `MathUtils.gcd(u, v)` fails when the product of the arguments overflows to zero.
The reserved assertion is `assertEquals(3 * (1<<15), MathUtils.gcd(3 * (1<<20), 9 * (1<<15)))`.
That assertion stayed outside the development tests.

PIT found 0 tests while `MathUtilsTest.suite()` remained.
The scratch harness then removed that suite method.
Development tests then passed 42 tests on two runs.
PIT killed 241 of 304 mutants, 79.3 percent.
The coding-agent patch added 12 lines.
After that patch, PIT killed 242 of 304 mutants, 79.6 percent.
PIT counts a timeout as a kill.

On the buggy snapshot, the development tests passed.
The coding-agent tests also passed.
The reserved test failed with `expected:<98304> but was:<3440640>`.

`rulemut validate` exited 0.
`rulemut run` used the original 42 tests and exited 0.
The run killed 2 of 2 rule mutants.
`rulemut improve` exited 0 and wrote no new test file.
The Rulemut patch detected no reserved defect.

### es-toolkit PR 2124

The fixed revision is `43e1118884e07cebdf1e767038f6e7f697fa27ec`.
The buggy revision is `4504e985a433fe1e348d803a233b2c02d41e4b3c`.
Quoted from the pull request: `deburr('한국어')` returned decomposed Hangul jamo.
The reserved tests are the Hangul and Cyrillic cases added by that pull request.
Those tests stayed outside the development tests.

Development tests ran twice.
Both runs passed 7 tests.
StrykerJS 10.1.1 detected 161 of 185 mutants, 87.0 percent.
The coding-agent patch added 10 lines.
After that patch, StrykerJS still detected 161 of 185 mutants.

On the buggy snapshot, the development tests passed.
The coding-agent tests also passed.
The reserved Hangul test failed.
The reserved Cyrillic test failed with received `"Мои краи"`.

`rulemut validate` exited 0.
`rulemut run` used the original 7 tests and exited 0.
The run killed 2 of 2 rule mutants.
`rulemut improve` exited 0 and wrote no new test file.
The Rulemut patch detected no reserved defect.

### date-fns hoursToMinutes

The fixed revision is `c0aa54cc317b4f0525ac84aa4f7be63bd3bcbdba`.
The buggy revision is `19ed9102da86c9c9537e769f6b3b0e0d01aa6045`.
Quoted from the commit: conversion functions used `Math.floor` instead of `Math.trunc` for negative fractional input.
The reserved test is the negative-number case added by that commit.
That test stayed outside the development tests.

Development tests ran twice.
Both runs passed 3 tests.
StrykerJS 10.1.1 detected 2 of 2 mutants, 100 percent.
The coding-agent patch added 10 lines.
After that patch, StrykerJS still detected 2 of 2 mutants.

On the buggy snapshot, the development tests passed.
The coding-agent tests also passed.
The reserved test failed on `hoursToMinutes(-1.11)`.
The observed value was `-67`.
The expected value was `-66`.

`rulemut validate` exited 0.
`rulemut run` used the original 3 tests and exited 0.
The run killed 1 of 1 rule mutant.
`rulemut improve` exited 0 and wrote no new test file.
The Rulemut patch detected no reserved defect.

### Zod issue 5792

The fixed revision is `5b7ed214526cb5a7cc508aec236603ff79ae9579`.
The buggy revision is `2564caa440e690fd3ad58ce55fdff0fe073d6cc0`.
Quoted from the issue: `z.number().multipleOf(1e-7).safeParse(2.5e-7)` returned success.
The reserved test checks that `floatSafeRemainder(2.5e-7, 1e-7)` is not 0.
That test stayed outside the development tests.

The harness copied the `floatSafeRemainder` function from the snapshot.
Development tests ran twice.
Both runs passed 3 tests.
StrykerJS 10.1.1 detected 3 of 10 mutants, 30.0 percent.
The coding-agent patch added 9 lines.
After that patch, StrykerJS detected 8 of 10 mutants, 80.0 percent.

On the buggy snapshot, the development tests passed.
The coding-agent tests also passed.
The reserved test failed because the remainder was `0`.

`rulemut validate` exited 0.
`rulemut run` used the original 3 tests and exited 0.
The run killed 1 of 1 rule mutant.
`rulemut improve` exited 0 and wrote no new test file.
The Rulemut patch detected no reserved defect.

## Blocked project

### Commons Codec

All 18 Defects4J Codec patches were read.
No patched method is a `public static` method with only `int`, `long`, `double`, `boolean`, or `String` types.
Codec-18 changes `StringUtils.equals(CharSequence, CharSequence)`.
`CharSequence` is outside the Java type limits.
The reserved target remains `DoubleMetaphone.isDoubleMetaphoneEqual`.
Command: `rulemut validate` on that target.
Result: exit 2, `Target must name exactly one function`.

The first es-toolkit and Zod targets stayed outside the limits.
Those projects later supplied other cited defects on supported targets.

## Setup facts

Java development tests ran on OpenJDK 8.
Rulemut Java runs used OpenJDK 21 because the generated witness uses `var`.
The Rulemut Java copies used JUnit Jupiter annotations.
JUnit 3 failure stacks on this host lack `invokeTestMethod`.
The date-fns harness added `src/constants/index.js` so Node can resolve the `.js` import.
The TypeScript Rulemut copies used `skipLibCheck` and `@types/node`.
These harness changes are scratch setup.
They are not product code.

## Comparative result

Five projects completed the Rulemut comparison.
Commons Codec stayed blocked by the current signature limits.
Development tests missed each reserved defect in the completed projects.
Coding-agent patches also missed each reserved defect.
`rulemut improve` wrote no new tests because every approved rule mutant was already killed.
This record claims no product benefit.

## Limits

The harnesses are not the original project layouts.
PIT and StrykerJS ran on those harnesses.
No independent rule owner approved the rules.
This evaluation did not contact project owners.
The model cost is 0.
The writing review checked sentence length and term consistency.
No formal ASD-STE100 dictionary audit was performed.
