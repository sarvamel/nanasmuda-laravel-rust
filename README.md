# nanasmuda-laravel

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="nanasmuda" width="420">
  </picture>
</p>

Coupons and discounts for [Laravel for Rust](https://crates.io/crates/laravel-rust). It covers the
part of a store that every checkout needs and no crate provided: codes, percentage and fixed
discounts, spending minimums, discount caps, validity windows, total and per-customer usage limits,
and a redemption ledger that can be revoked on refund.

## Install

```toml
[dependencies]
nanasmuda-laravel = "0.1"
```

Register the provider in your app bootstrap (`src/app.rs`):

```rust
use laravel::Application;
use nanasmuda_laravel::NanasmudaServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(NanasmudaServiceProvider);
    });
```

Run `laravel migrate`. The package creates `nanasmuda_coupons` and `nanasmuda_redemptions`; both are
prefixed so they cannot clash with application tables.

The package does not pick a database driver. The application keeps choosing its own on its
`laravel-rust` dependency, such as `database-postgres` or `database-mysql`, and the package builds
against that driver. The crate's `sqlite`, `postgres`, and `mysql` features exist for standalone
builds and docs.rs.

## Use

Preview a code before charging the customer:

```rust
use laravel::container::Inject;
use nanasmuda_laravel::{CouponEngine, Money, Redeemer};

async fn checkout(engine: Inject<CouponEngine>) -> laravel::Result<String> {
    let subtotal = Money::new(10_000, "USD");
    let customer = Redeemer::new("user", 7);

    let applied = engine.validate("SAVE10", &subtotal, Some(&customer)).await?;

    Ok(format!("{} off, {} to pay", applied.discount, applied.total))
}
```

`validate` checks the coupon without recording anything. `redeem` runs the same checks and records
the redemption in one transaction, locking the coupon row so concurrent checkouts cannot overshoot
the usage limits. `revoke` marks a redemption as refunded, decrements the counter, and makes the
code available to that customer again.

An invalid coupon returns [`CouponError`], which carries the HTTP status Laravel needs, so a handler
can propagate it with `?`.

## Create coupons

From code:

```rust
use nanasmuda_laravel::{CouponEngine, NewCoupon};

engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;          // 10%
engine.create(NewCoupon::fixed("FIVEOFF", 500, "USD")).await?;      // 5.00 USD
engine.create(NewCoupon::percent("VIP", 2_500).max_discount(5_000)).await?;
```

Percentages are stored in basis points, so `1_000` is 10% and `125` is 1.25%. Money is an `i64`
count of minor units plus an ISO currency, and percentages round half up.

To correct a stored coupon, replace its terms with `update_terms`. The code, the `active` flag, and
the redemption counter stay as they are, and the new terms are validated like a new coupon:

```rust
use nanasmuda_laravel::{CouponEngine, CouponTerms};

engine
    .update_terms("SAVE10", CouponTerms::percent(1_500).usage_limit(500))
    .await?;
```

From the console:

```sh
laravel nanasmuda:coupon:create SAVE10 --percent 10 --usage-limit 100 --days 30
laravel nanasmuda:coupon:create FIVEOFF --amount 500 --currency USD --min-subtotal 2000
laravel nanasmuda:coupon:list --all
laravel nanasmuda:coupon:show SAVE10
laravel nanasmuda:coupon:disable SAVE10
laravel nanasmuda:report
```

`nanasmuda:prune` deletes coupons whose end time has passed and is scheduled daily at 03:00 by the
provider.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `NANASMUDA_DEFAULT_CURRENCY` | `USD` | Currency used when a fixed coupon is created without one |

Override it in tests or at runtime through the application's config section.

## Documentation

- [`docs/introduction.md`](docs/introduction.md): the domain and the design decisions.
- [`docs/installation.md`](docs/installation.md): install, migrate, and develop against a checkout.
- [`docs/usage.md`](docs/usage.md): engine API, discount rules, integration, events, commands, and testing.
- [`docs/architecture.md`](docs/architecture.md): the realised `src/` tree and the placement rules.
- [`docs/errors.md`](docs/errors.md): `CouponError` variants and HTTP status mapping.
- [`docs/compatibility.md`](docs/compatibility.md): versions, feature flags, CI coverage, and drift notes.
- [`docs/brand.md`](docs/brand.md): logo assets, DNA values, clear space, and usage rules.
- [`docs/releasing.md`](docs/releasing.md): versioning and publishing.

## Development

```sh
cargo test -p nanasmuda-laravel --all-targets --features sqlite
cargo test -p nanasmuda-laravel --doc --features sqlite
cargo clippy --workspace --all-targets -- -D warnings
just test-pg
just test-mysql
```

The tests use SQLite in memory by default. Set `TEST_DATABASE_URL` to run the same suite against
PostgreSQL or MySQL, as the CI jobs do.

## License

MIT. See [`LICENSE.md`](LICENSE.md).
