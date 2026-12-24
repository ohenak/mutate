# Boundary witness checks for generated tests

Document mode: Specification.

## Goal

When an approved rule states a boundary, `rulemut improve` must write a check at the limit and a check one step past the limit.
For a length limit of 255, the generated tests must use an input of length 255 and an input longer than 255.

## Done check

A test shows that a boundary rule produces a check at the limit and one step past the limit.
The pilot record states whether the six rule files were found.
The CLI signatures stay unchanged.

## Current behavior

`improve` copies `rule.args` into one generated test.
It does not add a second input.
The Compress comparison used a 255-character witness and a control-character witness.
Those generated tests passed on the buggy source.

## Required change

Keep the current CLI signatures.
Keep the current rule schema.
When `operator` is `boundary`, add the missing limit input and the missing past-limit input.
Obtain the expected result of a new input from the original function.
Do not use a reserved defect as development input.

## Limits

A full rule-mutant score is not detection of a reserved defect.
This change claims no product benefit.
