# OF-01 third-party license inventory

Document mode: Reference.

This file is a private documentation record of OF-01.
The date of this record is 24 December 2026.
This record is not legal advice.
This record claims no product benefit.
This record adds no third-party notice.
This record does not change LICENSE.
No package was published.
OF-01 stays open.

## Terms

- OF-01: the open finding for third-party license text in this repository.
- Time4J: the project that the date diff header names.
- LGPL header: the license header in that date diff.
- NOTICE: a third-party notice file at the repository root.
- Diff file: one unified diff under `docs/validation/*/diffs`.

## Overview

OF-01 records Time4J source with an LGPL header in one validation diff.
This inventory records the measured files on main.
This inventory keeps OF-01 open.
This inventory does not decide the notice.

## Key concepts

The MIT LICENSE covers this repository.
The MIT LICENSE cannot change the license of the Time4J text.
A later publication decision still needs a notice choice.
`docs/release-gaps/decisions.tsv` left that notice for later.
The result of that decision is open.

## How it works

`docs/release-gaps/requirements.yaml` names OF-01.
The quoted fields below come from that file.

Quoted from the record, `docs/release-gaps/requirements.yaml:140-146`:

- id: `OF-01`
- statement: "A file under docs/validation/date/diffs holds Time4J source with an LGPL-2.1-or-later header."
- file: `docs/validation/date/diffs/7637e9f737896adf1c801c454c653b450c6a06b3cc9b8033c15065a1c22f3476.diff`
- effect: "The MIT LICENSE cannot change the license of that text."
- decision_needed: "Decide on a third-party notice before publication or a change of repository visibility."

Quoted from the record, `docs/release-gaps/decisions.tsv:10`:
The decision is "Leave Time4J LGPL notice for a later publication decision".
The result of that row is `open`.

## Where things are

Four diff files are under `docs/validation` on main.

1. `docs/validation/bits/diffs/5049c33a7a8fc5115614a0111540fa0b9a37faf984e6f7fed6e7cf3e2c9ed894.diff`
   The source path in the diff is `src/main/java/com/thealgorithms/bitmanipulation/BitSwap.java`.
   This file has no license header.

2. `docs/validation/date/diffs/7637e9f737896adf1c801c454c653b450c6a06b3cc9b8033c15065a1c22f3476.diff`
   This file contains the Time4J LGPL header.
   The source path in the diff is `src/main/java/net/time4j/base/GregorianMath.java`.
   The size of this file is 37239 bytes.
   The header names Time4J and Meno Hochschild.
   The header gives the copyright years 2013-2018.
   The header says GNU Lesser General Public License version 2.1 or later.
   The phrase "Lesser General Public License" occurs 6 times.

3. `docs/validation/math/diffs/46507efb65ed580b278b1aabe653440fd1f2c89ba5175511f8436c1db786a13f.diff`
   The source path in the diff is `src/math/lerp.ts`.
   This file has no license header.

4. `docs/validation/math/diffs/6c42f9c615fcb77c35e761049f8a290fe38bbb98c9ad1fc3d17cb75673187def.diff`
   The source path in the diff is `src/math/lerp.ts`.
   This file has no license header.

The other three diff files have no license header.

LICENSE on main is the MIT License.
LICENSE on main contains "Copyright (c) 2026 Kane Ho".
No NOTICE file is on main.

`docs/validation/math/package-lock.json` records dependency license names.
Those names are dependency metadata, not OF-01 source files.

## Risks

The Time4J text keeps its own license header.
A notice decision is still open.
Publication, or a change of repository visibility, still needs that decision.
This record does not make that decision.

## Claim labels

- Quoted from the record: the OF-01 statement, file, effect, and decision_needed.
- Quoted from the record: the Time4J notice decision and the open result.
- Measured: the four diff paths, the date diff size, and the header facts.
- Measured: the phrase count of 6 for "Lesser General Public License".
- Measured: the other three diff files have no license header.
- Read in the code: LICENSE is the MIT License with "Copyright (c) 2026 Kane Ho".
- Measured: no NOTICE file is on main.
- Read in the code: package-lock license names are dependency metadata.

## What this record does not answer

This record does not decide whether to add a third-party notice.
This record does not remove the Time4J diff.
This record does not close OF-01.
This record does not give legal advice.
This record claims no product benefit.
No package was published.
