# Usage

## The engine

`CouponEngine` is the entry point. Resolve it from the container in a handler or command:

```rust
use laravel::container::Inject;
use nanasmuda_laravel::CouponEngine;

async fn checkout(engine: Inject<CouponEngine>) -> laravel::Result<()> {
    // ...
    Ok(())
}
```

The singleton reads `NANASMUDA_DEFAULT_CURRENCY` when it is resolved. Build one directly in tests
with `CouponEngine::new("USD")`.

| Method | Records a redemption | Use it for |
| --- | --- | --- |
| `validate(code, subtotal, redeemer)` | no | Previewing a cart before checkout |
| `redeem(code, subtotal, redeemer)` | yes | Applying the code when the order is placed |
| `revoke(redemption_id)` | reverses one | Refunds and cancellations |
| `create(NewCoupon)` | no | Admin screens and seeding |
| `update_terms(code, CouponTerms)` | no | Correcting a stored value, window, or limit |
| `find(code)` | no | Lookups that skip the rules |
| `set_active(code, bool)` | no | Enabling and disabling a code |
| `discount_for(coupon, subtotal)` | no | Computing an amount for a coupon you already loaded |
| `find_coupon_by_id` / `coupon_for` | no | Resolving a coupon from a typed ID or consumer record |
| `find_redemption` / `redemption_for` / `active_redemption` | no | Resolving redemption rows for a consumer record |
| `coupons_by_ids` / `redemptions_by_ids` | no | Batch lookups by typed IDs |

`validate` and `redeem` take the same arguments and enforce the same rules. The only difference is
the ledger write.

## Applied discount

`validate` and `redeem` return `AppliedDiscount` with `coupon_id`, `code`, `subtotal`, `discount`,
`total`, `currency`, and `redemption_id` (`Some` only for `redeem`).

```rust
let applied = engine.redeem("SAVE10", &subtotal, Some(&redeemer)).await?;
let redemption_id = applied.redemption_id.expect("redeem records a redemption");
```

## Money

```rust
use nanasmuda_laravel::Money;

let subtotal = Money::new(10_000, "usd"); // 100.00 USD, currency normalized to USD
```

`Money` holds an `i64` amount in minor units and an uppercase currency. The engine rejects a
negative amount or an empty currency. Every API returns minor units, so `discount == 1_000` means
10.00 in a two-decimal currency.

## Creating a coupon

```rust
use nanasmuda_laravel::NewCoupon;

// 10% off, no other limits.
engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

// 5.00 off, only for USD carts.
engine.create(NewCoupon::fixed("FIVEOFF", 500, "USD")).await?;

// 25% off, capped at 50.00, for carts of 100.00 or more, for 30 days.
let coupon = NewCoupon::percent("VIP25", 2_500)
    .max_discount(5_000)
    .min_subtotal(10_000)
    .ends_at(laravel::now().plus(30.days()).timestamp())
    .usage_limit(1_000)
    .per_user_limit(1);

engine.create(coupon).await?;
```

`NewCoupon` validates before it hits the database:

- the code is trimmed, uppercased, non-empty, and at most 255 bytes;
- a percentage is 1 to 10,000 basis points;
- a fixed amount is positive and has a currency;
- the minimum subtotal and maximum discount are not negative;
- usage limits are positive;
- an end time is after a start time, when both are set.

`create` also rejects a duplicate code with `CouponError::AlreadyExists`. The unique index is the
final guard against a race; the check exists to return a clear error.

## Updating a coupon

`update_terms` replaces everything a coupon applies: its kind, value, currency, minimum subtotal,
maximum discount, window, and usage limits. The code, the `active` flag, and `times_redeemed` are
left alone, so `set_active` and the redemption ledger keep their meaning.

```rust
use nanasmuda_laravel::CouponTerms;

// Extend the window by 30 days and lower the cap.
engine
    .update_terms(
        "VIP25",
        CouponTerms::percent(2_500)
            .max_discount(2_500)
            .ends_at(laravel::now().plus(30.days()).timestamp()),
    )
    .await?;
```

`CouponTerms` validates with the same rules as `NewCoupon`, so an update cannot store a value,
window, or limit that `create` would reject. An unknown code returns `CouponError::NotFound`, and a
failed validation leaves the stored coupon untouched.

## Discount rules

For a valid coupon the discount is:

1. `Percent`: `(subtotal * value + 5_000) / 10_000`, rounded half up and computed in `i128`.
2. `Fixed`: `value`, clamped to the subtotal.
3. Apply `max_discount`, when set.
4. Clamp the result to `0..=subtotal`.

Before any of that, `validate`/`redeem` reject the coupon when:

- it is inactive;
- the current time is before `starts_at`;
- the current time is at or after `ends_at`;
- its currency does not match the subtotal (case-insensitive);
- the subtotal is below `min_subtotal`;
- the total usage limit is reached;
- a per-user limit is set and the redeemer is missing or already used the code enough times.

A per-user limit is enforced with `redeemer.class` and `redeemer.id`. Revoked redemptions do not
count.

## Redeeming and revoking

```rust
use nanasmuda_laravel::Redeemer;

let customer = Redeemer::new("user", 7);
let applied = engine.redeem("SAVE10", &subtotal, Some(&customer)).await?;

// applied.coupon_id, applied.code, applied.subtotal,
// applied.discount, applied.total, applied.currency
```

`redeem` runs in one transaction. It locks the coupon row with `SELECT ... FOR UPDATE`, rechecks the
limits against the locked row, inserts the `Redemption`, and increments `times_redeemed` with an
atomic `UPDATE ... SET times_redeemed = times_redeemed + 1`. SQLite serializes writers instead of
locking rows, which gives the same guarantee for the single-writer case.

```rust
engine.revoke(applied_redemption_id).await?;
```

`revoke` locks the redemption, refuses a second revoke with `AlreadyRevoked`, sets `revoked_at`,
and decrements the coupon counter. The redemption row stays for reporting.

## Models

`Coupon` and `Redemption` are normal framework models, so they use the usual query API:

```rust
use nanasmuda_laravel::{Coupon, Redemption};

let coupons = Coupon::query().filter(Coupon::active.eq(true)).get().await?;
let uses = Redemption::query()
    .filter(Redemption::coupon_id.eq(7))
    .filter(Redemption::revoked_at.is_null())
    .count()
    .await?;
```

| Model | Table | Notes |
| --- | --- | --- |
| `Coupon` | `nanasmuda_coupons` | `code` is unique; `kind` is `percent` or `fixed` |
| `Redemption` | `nanasmuda_redemptions` | `coupon_id` cascades on delete |

The tables are prefixed, but the Rust types are not: `nanasmuda_laravel::Coupon` and an
application's own `Coupon` live in different modules and do not collide.

`Redemption::owner_type` and `owner_id` are generic. Use `user`, `order`, or any other label that
matches how the application identifies the party a per-user limit applies to.

## Commands

```sh
laravel nanasmuda:coupon:create SAVE10 --percent 10
laravel nanasmuda:coupon:create FIVEOFF --amount 500 --currency USD
laravel nanasmuda:coupon:create VIP25 --percent 25 --max-discount 5000 \
    --min-subtotal 10000 --usage-limit 1000 --per-user-limit 1 --days 30
laravel nanasmuda:coupon:list [--all]
laravel nanasmuda:coupon:show SAVE10
laravel nanasmuda:coupon:disable SAVE10
laravel nanasmuda:report
laravel nanasmuda:prune
```

`--percent` takes a human percentage (`12.5` becomes 1,250 basis points) and must be between 0 and
100. `--amount` is in minor units. Pass one or the other, not both. `--days` sets `ends_at` relative
to now, and `--inactive` creates the coupon switched off.

`nanasmuda:prune` deletes coupons whose `ends_at` has passed. The provider schedules it daily at
03:00. Deleting a coupon cascades to its redemptions, so keep the report if the history matters.

## Consumer integration

Consumers can store typed coupon/redemption IDs without foreign keys:

```rust
use nanasmuda_laravel::{CouponId, HasCoupon, HasRedemption, RedemptionId};

struct OrderDiscount {
    coupon_id: Option<i64>,
    redemption_id: Option<i64>,
}

impl HasCoupon for OrderDiscount {
    fn coupon_id(&self) -> Option<CouponId> { self.coupon_id.map(CouponId::new) }
}

impl HasRedemption for OrderDiscount {
    fn redemption_id(&self) -> Option<RedemptionId> { self.redemption_id.map(RedemptionId::new) }
}

let coupon = engine.coupon_for(&order_discount).await?;
let redemption = engine.redemption_for(&order_discount).await?;
```

Migration fragments: `coupon_column(&mut table)` adds nullable indexed `coupon_id`;
`redemption_column(&mut table)` adds nullable indexed `redemption_id`. Constants:
`COUPON_TABLE`/`COUPON_COLUMN`, `REDEMPTION_TABLE`/`REDEMPTION_COLUMN`.

## Events

`redeem` dispatches `CouponRedeemed { coupon_id, redemption_id, discount }` after commit.
`revoke` dispatches `CouponRevoked { coupon_id, redemption_id }` after commit. A listener error is
returned as `CouponError::Database` after the write committed, so retry handlers must be idempotent.

## Errors

`CouponError` implements `thiserror::Error` and `laravel::errors::Status`. See
[errors.md](errors.md) for the full matrix.

A handler can return it directly:

```rust
let applied = engine.redeem("SAVE10", &subtotal, Some(&customer)).await?;
```

## Testing

The integration tests build an application per test and refresh the database:

```rust
#[laravel::test(app = common::create)]
async fn a_percentage_comes_off_the_subtotal(app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;
    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let applied = engine.validate("SAVE10", &Money::new(10_000, "USD"), None).await?;

    assert_eq!(applied.discount, 1_000);
    Ok(())
}
```

Local runs use SQLite in memory. `TEST_DATABASE_URL` switches the same suite to PostgreSQL or MySQL:

```sh
TEST_DATABASE_URL=postgres://postgres:password@127.0.0.1:5433/package_test \
    cargo test -p nanasmuda-laravel --all-targets --features postgres
```

The user must be allowed to create databases, because each test borrows its own copy.
