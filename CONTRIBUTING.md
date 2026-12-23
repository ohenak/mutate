# Contribute to Rulemut

This document tells you how to set up the repository, how to run the tests, and how to propose a change.

Rulemut is a Rust command-line tool. It mutates approved business rules in Java and TypeScript projects.

## Set up the repository

1. Install Git.
2. Install Rust stable.
3. Install Java 17 or a later version.
4. Install Maven 3.9 or a later version.
5. Install Node 24.
6. Clone the repository.
7. Change to the repository root.
8. Install the locked TypeScript packages.

```sh
git clone https://github.com/ohenak/mutate.git
cd mutate
npm ci --prefix examples/typescript
```

If the clone command fails, ask the repository owner for access.

## Run the tests

Run these commands from the repository root.

1. Run the Java example tests.

```sh
mvn -q -f examples/java/pom.xml test
```

2. Run the TypeScript example tests and the type check.

```sh
npm test --prefix examples/typescript
npm run typecheck --prefix examples/typescript
```

3. Run the Rust tests in serial order.

```sh
cargo test --locked -- --test-threads=1
```

The serial order limits machine load. The acceptance tests need the TypeScript packages from `npm ci`.

GitHub Actions runs the same checks on `ubuntu-latest` and `macos-latest`. The workflow file is `.github/workflows/check.yml`.

## Propose a change

1. Create a branch from `main`.
2. Make the change on that branch.
3. Run the tests in the previous section.
4. Commit the change.
5. Push the branch to GitHub.
6. Open a pull request against `main`.

Keep each pull request limited to one change. Describe the change and the test commands that you ran.

## License

This project uses the MIT License. The license text is in `LICENSE`.
