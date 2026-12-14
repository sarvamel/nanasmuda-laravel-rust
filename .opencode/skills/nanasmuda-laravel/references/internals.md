# Internals

## Module map

- `src/services/coupons/`: engine operations (`create`, `update_terms`, `validate`, `redeem`,
  `revoke`, `find`, `set_active`, `discount_for`, integration lookups) plus shared helpers
  (`check_usage`, `discount_at`).
- `src/models/`: `Coupon` (`nanasmuda_coupons`) and `Redemption` (`nanasmuda_redemptions`).
- `src/support/`: code normalization, kind label, input/value types (`Money`, `NewCoupon`,
  `CouponTerms`, `Redeemer`, `AppliedDiscount`).
- `src/integration.rs`: typed IDs, consumer traits, table/column constants, migration fragments.
- `src/events.rs`: `CouponRedeemed`, `CouponRevoked`.
- `src/console/`: coupon create/list/show/disable/report/prune commands.

## Core flows

### Redeem

`redeem` normalizes code, checks money/redeemer, then runs a DB transaction
(`src/services/coupons/redeem.rs`): lock coupon row (`lock_for_update`), compute discount at `now`
(`discount_at`), check usage limits (`check_usage`), insert redemption, increment
`times_redeemed`, return `AppliedDiscount` with redemption id. After commit it dispatches
`CouponRedeemed`; listener/framework errors map to `CouponError::Database`.

### Validate

`validate` loads coupon by code, computes discount at `now`, checks usage limits, returns
`AppliedDiscount` with `redemption_id = None` (`src/services/coupons/validate.rs`). No row lock.

### Revoke

`revoke` transaction locks redemption, rejects already-revoked, sets `revoked_at`, decrements coupon
`times_redeemed`, returns coupon id; then dispatches `CouponRevoked` after commit.

### Discount calculation

`discount_at` enforces active/window/currency/min subtotal, computes percent (basis points, rounded
half up) or fixed amount, applies max discount cap, clamps to subtotal.
`percent_of` uses i128 and saturates to `i64::MAX` on overflow.

### Usage checks

`check_usage` enforces total `times_redeemed` limit and optional per-user limit. Per-user limit
requires redeemer and counts non-revoked redemptions by `(coupon_id, owner_type, owner_id)`.

## Data model

- `nanasmuda_coupons`: unique `code`, kind/value/currency, min/max, window, usage limits,
  `times_redeemed`, active, timestamps. Index `(active, ends_at)`.
- `nanasmuda_redemptions`: coupon FK cascade delete, owner type/id, subtotal/discount/currency,
  redeemed/revoked timestamps. Index `(coupon_id, owner_type, owner_id)`.

## Integration

Consumers store opaque IDs in their own tables (`coupon_column`/`redemption_column` helpers). No
foreign keys to consumer tables. Engine lookups return `Option` for missing IDs.

## Invariants

- Codes normalized (trim + ASCII uppercase) before storage/lookup.
- Fixed coupons must carry currency; currency codes trimmed/uppercased.
- Percent basis points 1..=10000; value/limits positive where required.
- Window start must be before end.
- Redeem/revoke are transactional; redeem locks coupon, revoke locks redemption.
