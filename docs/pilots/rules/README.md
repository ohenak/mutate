# Pilot rule file provenance

Document mode: Reference.

The scratch rule files are not on disk.
The repository and its branches do not contain those scratch files.
This folder keeps only the rule files that recorded text supports.

The full sd- skillset is not available in this repository.
This correction changes records only.

## Remaining files

`commons-compress.json` matches the recorded Python write to `/tmp/pilot-work/harness/compress39/rules.json`.
That recorded write sets `s255 = "a"*255`.
The recorded `COMP-01` object includes `"operator": "boundary"`.
That field was present in the recorded write.

`commons-lang.json` was rebuilt from a recorded earlier Lang rule file plus recorded edits.
Those edits include the `LANG-02` change to args `["1234E5l"]` and expected `false`.

`es-toolkit.json` was rebuilt from a recorded initial deburr rule file plus the recorded `DEBURR-01` replacement.

`zod.json` was rebuilt from a recorded initial Zod rule file, a recorded module path change to `src/floatSafeRemainder.ts`, and the recorded `ZOD-01` replacement.

`date-fns.json` matches the recorded print of `/tmp/pilot-work/rulemut-date/rules.json`.
The recorded write of `/tmp/pilot-work/harness/datefns-htm/rules.json` used id `DATEFNS-HTM-01`.
A later recorded edit renamed that id to `DATE-01`.
The recorded rule uses operator `swap_arithmetic`, replaces `*` with `/`, and expects `120` for input `2`.

## Removed file

`commons-math.json` was removed.
The Math rule file was not found as recorded file text.
Read results for the Math rule file do not include the committed file contents.
One note says `MATH-01` mutates `replace_return` on the zero branch to return `0` with arguments `[0, 5]` and expected `5`.
That note does not support the removed file.
The committed `MATH-02` fields are not present as a recorded rule file.

## Limits

These files are evaluation records.
This record claims no product benefit.
