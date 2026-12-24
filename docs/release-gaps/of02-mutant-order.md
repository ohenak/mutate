# OF-02 mutant order record

Date: 24 December 2026.
This is a private documentation record.
This record claims no product benefit.
No package was published.

## Question

Does the run path execute mutants in the order that the proposal requires?

Done check: this record quotes OF-02, quotes the proposal sentence, and states the run path and the improve path from the code. OF-02 stays open.

## Overview

`docs/release-gaps/requirements.yaml` records OF-02.
Title: "Existing mutant order differs from the proposal."
Statement: "The engine runs mutants in mutant ID order, but the proposal requires critical cases first."
`blocks_this_change` is false.

The proposal in `docs/_plan/business_rule_mutation_testing_proposal.html` says:
"Run critical cases first, then high cases, then normal cases. Sort ties by rule ID and mutant ID."

## Key concepts

A mutant ID is the `id` field of a `Change` in `src/plan.rs`.
A `BTreeMap` stores unique keys.
A `BTreeMap` iterates in key order.

## How it works

The run path is in `src/engine.rs`.
`run` at `src/engine.rs:66` calls `run_excluding` at `src/engine.rs:127`.
The run path collects unique mutants into a `BTreeMap` keyed by mutant ID.
The code is at `src/engine.rs:238`:
`let unique: BTreeMap<_, _> = v.changes.iter().map(|c| (&c.id, c)).collect();`
The run path iterates that map at `src/engine.rs:239`:
`for (id, change) in unique {`

A `BTreeMap` iterates in key order.
The key is the mutant ID.
The run path uses mutant ID order.

The improve path is `improve` at `src/engine.rs:437`.
The improve path sorts selected failed rules by severity, then by rule ID.
The sort is at `src/engine.rs:474` through `src/engine.rs:483`.
The sort uses critical before high before normal.

The improve sort chooses which failed rules to generate tests for.
The improve path later calls `run` at `src/engine.rs:569` and `src/engine.rs:590`.
Those calls use the same run path.
The improve sort does not change the order in which the run path executes mutants.

## Where things are

- OF-02: `docs/release-gaps/requirements.yaml`
- Proposal sentence: `docs/_plan/business_rule_mutation_testing_proposal.html`
- Run path map: `src/engine.rs:238`
- Run path loop: `src/engine.rs:239`
- Improve sort: `src/engine.rs:474`

## Risks

OF-02 stays open.
This record does not change the mutant execution order.
A change to mutant execution order needs a separate decision.

## Claim labels

- OF-02 title, OF-02 statement, and `blocks_this_change`: quoted from the record.
- Proposal sentence: quoted from the record.
- Run path `BTreeMap` and iteration: read in the code.
- Improve sort of selected failed rules: read in the code.
- Improve sort does not change run-path mutant order: read in the code.
- This record claims no product benefit: stated for this record.
- No package was published: stated for this record.
