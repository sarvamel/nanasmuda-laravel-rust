# Contributing

Thanks for helping improve `nanasmuda-laravel`. The crate owns the coupon rules and the redemption
ledger, so changes should keep the domain small and the tests honest.

## Setup

```sh
just db-up       # PostgreSQL, MySQL, and Redis; optional for the SQLite suite
just setup       # creates playground/.env and a fresh APP_KEY
just migrate
```

If you do not use `just`, run the commands from the `justfile` directly.

## Checks

Run the pull-request checks before opening a pull request:

```sh
just lint
just test
just test-playground
just docs
just publish-dry-run
```

With Docker available, also run:

```sh
just test-pg
just test-mysql
```

## Guidelines

- Keep the package backend-only. Routes, views, and UI belong in applications.
- Money is an integer amount in minor units plus a currency. Do not introduce floats into the API.
- Percentages are basis points and round half up. Add a test for any change to the rounding rule.
- Any change to validation, redemption, or revocation needs an integration test that covers the
  success and the failure.
- Keep `missing_docs` and the workspace lints clean. Public items need documentation.
- Update `README.md`, `docs/`, and `CHANGELOG.md` when behavior, commands, or the public API change.
- Keep the table prefix. Rust modules separate the model types, but a database has one namespace.
- Do not commit `playground/.env`, database volumes, or `target/`.
- Do not add a `rust-toolchain.toml` that pins an older toolchain. The MSRV is declared in
  `Cargo.toml` and checked by CI.

## Pull requests

Describe the problem, the change, and how you verified it. Include the database engines you tested.
Small, focused pull requests are easiest to review.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
