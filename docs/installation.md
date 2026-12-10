# Installation

## In an application

Add the crate and register the provider:

```toml
[dependencies]
nanasmuda-laravel = "0.1"
```

```rust
use laravel::Application;
use nanasmuda_laravel::NanasmudaServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(NanasmudaServiceProvider);
    })
    .create();
```

Run the application's migrations:

```sh
laravel migrate
```

The provider registers the package's migration directory, the `CouponEngine` singleton, the console
commands, and the daily prune task. The package creates two prefixed tables, `nanasmuda_coupons` and
`nanasmuda_redemptions`, so it does not collide with application tables.

The package does not select a database driver. The application enables the driver it uses on its own
`laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `NANASMUDA_DEFAULT_CURRENCY` | `USD` | Currency used when a fixed coupon is created without one |

Set it in the application environment, or override the section:

```rust
config.section_mut::<NanasmudaConfig>().default_currency = "IDR".into();
```

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
nanasmuda-laravel = { path = "../nanasmuda-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use a
temporary patch:

```toml
[patch.crates-io]
nanasmuda-laravel = { path = "../nanasmuda-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory; the playground and the PostgreSQL/MySQL
  recipes need Docker.
- A `laravel-rust` version that provides `db::Transaction`, `lock_for_update`, `#[singleton]`, and
  `#[command]` discovery. The crate targets `laravel-rust = "0.3"`.
