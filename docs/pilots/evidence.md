# Pilot command evidence

Document mode: Reference.

This file records the commands and the observed results.
The interpretation is in `docs/pilots/report.md`.

## Host tools

- OpenJDK 21.0.13 for the first Java attempts
- OpenJDK 1.8.0_514 for the Java harnesses
- Maven 3.9.9
- Node v24.24.0
- PIT 1.17.4
- StrykerJS 10.1.1
- Rulemut build from `cargo build --locked`

## Observed conventional scores

| Harness | Tool | Killed or detected | Total | Score |
|---|---|---|---|---|
| Commons Lang development | PIT | 309 | 386 | 80 percent |
| Commons Math development | PIT | 115 | 143 | 80 percent |
| Commons Codec development | PIT | 332 | 565 | 59 percent |
| es-toolkit development | StrykerJS | 37 | 40 | 92.5 percent |
| date-fns development | StrykerJS | 5 | 7 | 71.4 percent |
| Commons Lang after agent tests | PIT | 309 | 386 | 80 percent |
| Commons Math after agent tests | PIT | 116 | 143 | 81 percent |
| Commons Codec after agent tests | PIT | 332 | 565 | 59 percent |
| es-toolkit after agent tests | StrykerJS | 37 | 40 | 92.5 percent |
| date-fns after agent tests | StrykerJS | 5 | 7 | 71.4 percent |

StrykerJS detected counts include killed and timeout mutants.
Zod has no StrykerJS score.

## Observed Rulemut validate results

| Target | Exit | Message |
|---|---|---|
| `NumberUtils.createNumber` | 2 | `Unsupported Java return type` |
| `Fraction` constructor | 2 | `Target must name exactly one function` |
| `DoubleMetaphone.isDoubleMetaphoneEqual` | 2 | `Target must name exactly one function` |
| `percentile` | 2 | `Unsupported TypeScript parameter type` |
| `differenceInCalendarDays` | 2 | `Unsupported TypeScript signature` |

## Observed reserved-defect results

| Project | Development tests on buggy source | Reserved tests on buggy source | Coding-agent tests on buggy source |
|---|---|---|---|
| Commons Lang | 81 passed | `TestLang747` error | 3 passed |
| Commons Math | 50 passed | both digit-limit tests error | 2 passed |
| Commons Codec | 14 passed | both reserved tests error | 2 passed |
| es-toolkit | 11 passed | reserved NaN test failed | 12 passed |
| date-fns | 13 passed in `America/New_York` | no project reserved test | 15 passed |
| Zod | 192 passed on parent | parent emits unescaped `$ref` | not written |
