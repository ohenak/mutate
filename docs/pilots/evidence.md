# Pilot command evidence

Document mode: Reference.

This file records the commands and the observed results.
The interpretation is in `docs/pilots/report.md`.

## Host tools

- OpenJDK 1.8.0_514 for Java development tests and PIT
- OpenJDK 21.0.13 for Rulemut Java runs
- Maven 3.9.9
- Node v24.24.0
- PIT 1.17.4
- StrykerJS 10.1.1
- Rulemut build from `cargo build --locked`

## Supported-target conventional scores

| Harness | Tool | Killed or detected | Total | Score |
|---|---|---|---|---|
| Commons Lang development | PIT | 286 | 361 | 79.2 percent |
| Commons Lang after agent tests | PIT | 287 | 361 | 79.5 percent |
| Commons Math development | PIT | 241 | 304 | 79.3 percent |
| Commons Math after agent tests | PIT | 242 | 304 | 79.6 percent |
| Commons Compress development | PIT | 26 | 61 | 42.6 percent |
| Commons Compress after agent tests | PIT | 34 | 61 | 55.7 percent |
| es-toolkit `deburr` development | StrykerJS | 161 | 185 | 87.0 percent |
| es-toolkit `deburr` after agent tests | StrykerJS | 161 | 185 | 87.0 percent |
| date-fns development | StrykerJS | 2 | 2 | 100 percent |
| date-fns after agent tests | StrykerJS | 2 | 2 | 100 percent |
| Zod `floatSafeRemainder` development | StrykerJS | 3 | 10 | 30.0 percent |
| Zod `floatSafeRemainder` after agent tests | StrykerJS | 8 | 10 | 80.0 percent |

PIT counts a timeout as a kill.
StrykerJS detected counts include killed and timeout mutants.
Math PIT first reported no coverage while `MathUtilsTest.suite()` remained.
The later Math scores use the harness without that suite method.
Compress development PIT left all 12 `sanitize` mutants with no coverage.

## Rulemut results on supported targets

| Target | validate | run | improve | Rule score |
|---|---|---|---|---|
| `NumberUtils.isNumber` | exit 0 | exit 0, PASS | exit 0, no new tests | 100 percent |
| `MathUtils.gcd` | exit 0 | exit 0, PASS | exit 0, no new tests | 100 percent |
| `ArchiveUtils.sanitize` | exit 0 | exit 1, FAIL, 0 of 3 killed | exit 0, wrote `tests.patch` | 0 percent before improve |
| `deburr` | exit 0 | exit 0, PASS | exit 0, no new tests | 100 percent |
| `hoursToMinutes` | exit 0 | exit 0, PASS | exit 0, no new tests | 100 percent |
| `floatSafeRemainder` | exit 0 | exit 0, PASS | exit 0, no new tests | 100 percent |

Each Rulemut run used the original development tests.
Five improve reports state `No confirmed survivors eligible for improvement`.
The Compress improve report killed 3 of 3 rule mutants after the generated tests.
Those generated tests used a 255-character input and a control-character input.

## Rule file provenance

The scratch rule files are not on disk.
The repository and its branches do not contain those scratch files.
`docs/pilots/rules/README.md` states the source of each remaining file.

`commons-compress.json` matches the recorded Compress write, including `"operator": "boundary"` on `COMP-01`.
`commons-lang.json` was rebuilt from a recorded earlier Lang file and recorded edits.
`es-toolkit.json` was rebuilt from a recorded initial deburr file and the recorded `DEBURR-01` replacement.
`zod.json` was rebuilt from a recorded initial Zod file, a recorded module path change, and the recorded `ZOD-01` replacement.
`date-fns.json` is reconstructed from one recorded note.
The note says `hoursToMinutes` has a `swap_arithmetic` rule that replaces `*` with `/`.
The note says the rule is expected to return `120` for input `2`.

The Math rule file was not found as recorded file text.
`commons-math.json` was removed.
The partial `MATH-01` note does not support the removed file.

## Compress evaluation rerun after the boundary change

| Step | Result |
|---|---|
| `rulemut validate` | exit 0 |
| `rulemut run` | exit 1, 0 of 3 killed |
| `rulemut improve` | exit 0, wrote `tests.patch` |
| Generated tests | `COMP_01` and `COMP_01_PAST` |
| Generated inputs | length 255 and length 256 |
| Generated tests on the fixed snapshot | 2 passed |
| Generated tests on the buggy snapshot | `COMP_01` passed, `COMP_01_PAST` failed |
| Development tests on the buggy snapshot | passed |
| Reserved test on the buggy snapshot | failed |

The reserved test stayed outside the Rulemut copy.
This rerun claims no product benefit.

## Blocked validate results

| Target | Exit | Message |
|---|---|---|
| `DoubleMetaphone.isDoubleMetaphoneEqual` | 2 | `Target must name exactly one function` |
| `FieldUtils.safeMultiply` | 2 | `Target must name exactly one function` |
| `round` | 2 | `Unsupported TypeScript parameter` |
| `toJSONSchema` | 2 | `Unsupported TypeScript return type` |
| `NumberUtils.createNumber` | 2 | `Unsupported Java return type` |
| `percentile` | 2 | `Unsupported TypeScript parameter type` |
| `differenceInCalendarDays` | 2 | `Unsupported TypeScript signature` |

## Reserved-defect results on supported targets

| Project | Development tests on buggy source | Coding-agent tests on buggy source | Reserved test on buggy source | Rulemut patch |
|---|---|---|---|---|
| Commons Lang | 51 passed | passed | LANG-664 failure | no new tests |
| Commons Math | 42 passed | passed | expected 98304, observed 3440640 | no new tests |
| Commons Compress | 3 passed | passed | expected `...`, observed untruncated suffix | 2 generated tests passed |
| es-toolkit | 7 passed | passed | Hangul and Cyrillic failures | no new tests |
| date-fns | 3 passed | passed | `-1.11` observed `-67` | no new tests |
| Zod | 3 passed | passed | remainder observed `0` | no new tests |

Reserved tests passed on each fixed snapshot.
The Compress generated tests also passed on the fixed snapshot.

## Rule approval evidence

Each completed plan set `approved` to true.
This evaluation set that field.
No independent rule owner signed the plans.
The approval records do not name an external reviewer.

## Earlier first-round scores

The first round measured the original reserved targets.
Those targets failed `rulemut validate`.
The scores below stay separate from the supported-target scores.

| Harness | Tool | Killed or detected | Total | Score |
|---|---|---|---|---|
| Commons Lang `NumberUtils` | PIT | 309 | 386 | 80 percent |
| Commons Math `Fraction` | PIT | 115 | 143 | 80 percent |
| Commons Codec `DoubleMetaphone` | PIT | 332 | 565 | 59 percent |
| es-toolkit `percentile` | StrykerJS | 37 | 40 | 92.5 percent |
| date-fns `differenceInCalendarDays` | StrykerJS | 5 | 7 | 71.4 percent |
