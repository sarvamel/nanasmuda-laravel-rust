# Introduction

`nanasmuda-laravel` is a coupon and discount engine for
[Laravel for Rust](https://crates.io/crates/laravel-rust). It answers one question for a checkout:
*given this code and this subtotal, how much comes off?* It also keeps the ledger needed to answer
the next question: *may this customer use the code again?*

The crate is backend-only. It has no routes, views, or assets, because a store already decides how
a coupon is entered and where the discount is shown. The package owns the rules and the persistence,
not the interface.

## Why it exists

Payment crates create charges but do not model promotions. Without a shared engine, every store
reimplements the same rules and gets the same edge cases wrong: percentages that round unpredictably,
a fixed discount larger than the cart, an expired code that still works for one more request, or two
concurrent checkouts that both pass a single-use limit.

This crate keeps those rules in one place:

- money is an integer amount in minor units plus a currency, never a float;
- percentages are basis points and round half up;
- a discount is clamped to the subtotal and to an optional cap;
- the validity window, currency, minimum subtotal, and usage limits are checked in one function;
- redemption records the discount and increments a counter atomically;
- revocation is idempotent at the domain level: a second revoke is an error, not a second refund.

## Domain

Two models carry the state:

- `Coupon`: the code, its kind (`Percent` or `Fixed`), its value, an optional currency, the minimum
  subtotal, an optional maximum discount, an optional start and end, total and per-user usage limits,
  a redemption counter, and an active flag.
- `Redemption`: one use of a coupon, with the coupon key, the owner (`owner_type` and `owner_id`),
  the subtotal, the granted discount, the currency, the redemption time, and an optional revocation
  time.

The owner is generic on purpose. A store can pass `Redeemer::new("user", 7)` for a customer,
`Redeemer::new("order", 42)` for an order, or `None` for a guest. A per-user limit needs an owner;
a coupon without one can still be redeemed by guests.

## Design decisions

**Minor units, not decimals.** The crate depends only on `laravel-rust`, so money is an `i64` and a
currency string in `Money`. Every API takes `Money`, and every result reports minor units. An
application that uses the framework's `Decimal` converts at its own boundary.

**Basis points.** A percentage value of `1_000` is 10%. Basis points avoid the representation errors
of `0.1` and make the rounding rule explicit: `(subtotal * basis_points + 5_000) / 10_000`, computed
in `i128` so a large subtotal cannot overflow.

**Table prefix.** The tables are `nanasmuda_coupons` and `nanasmuda_redemptions`. Rust module paths
already keep the model types apart from an application's own `Coupon`, but a database has one
namespace, so the tables are prefixed.

**A service, not free functions.** `CouponEngine` is registered as a singleton and reads
`NANASMUDA_DEFAULT_CURRENCY`. Handlers take `Inject<CouponEngine>`; tests can call
`CouponEngine::new` directly.

**Errors with statuses.** `CouponError` derives `thiserror::Error` and `laravel::errors::Status`, so
an invalid code becomes a `422` and a missing code a `404` without per-handler mapping.
