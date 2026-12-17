# Native report evidence

Document mode: Reference.

These reports come from disposable copies of the supplied refund fixture.
They do not establish comparative product value.

| Tool | Version | Result |
| --- | --- | --- |
| PIT | 1.17.4 with JUnit 5 plugin 1.2.2 | 4 mutants; 3 killed; 1 survived; 75% |
| StrykerJS | 10.1.1 with Vitest runner 10.1.1 | 7 mutants; 4 killed; 2 survived; 1 uncovered; 57.14% |

PIT command: `mvn -q test-compile org.pitest:pitest-maven:1.17.4:mutationCoverage`.
Its disposable POM selected `shop.Refund`, `shop.RefundTest`, and XML output.

Stryker command: `stryker run`. Its configuration selected `src/refund.ts`, Vitest, JSON output, one worker, and coverage analysis `off`.

The fixtures used Maven 3.9.9, Node 24.20.0, and Vitest 2.1.9.
The original fixture files were not changed.
Absolute temporary paths in the Stryker report are replaced with `<fixture>`.
