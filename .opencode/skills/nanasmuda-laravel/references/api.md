# API

Public surface of `nanasmuda-laravel` `0.1.3` (`e4f9c7f`).

## Crate and provider

| Item | Value | Source |
| --- | --- | --- |
| Package | `nanasmuda-laravel` 0.1.3 | `Cargo.toml:1-3` |
| Library | `nanasmuda_laravel` | `Cargo.toml:23-24` |
| Provider | `NanasmudaServiceProvider` | `src/provider.rs:9-22` |
| Migrations | package `database/migrations` | `src/provider.rs:4-15` |
| Config | `NanasmudaConfig` / `NANASMUDA_*` (`default_currency`, default USD) | `src/config.rs:3-8` |
| Engine singleton | `CouponEngine` reads config default currency | `src/services/coupons/mod.rs:24-44` |

## Public exports

From [`src/lib.rs:55-62`](../../../../src/lib.rs#L55-L62): `NanasmudaConfig`, `CouponError`,
`CouponResult`, `CouponRedeemed`, `CouponRevoked`, integration IDs/traits/constants/helpers,
`Coupon`/`CouponKind`/`Redemption`, `NanasmudaServiceProvider`, `CouponEngine`,
`AppliedDiscount`/`CouponTerms`/`Money`/`NewCoupon`/`Redeemer`.

## CouponEngine methods

| Method | Signature | Notes |
| --- | --- | --- |
| `new` | `(default_currency: impl Into<String>) -> Self` | trims/uppercases default currency |
| `default_currency` | `(&self) -> &str` | |
| `create` | `(&self, input: NewCoupon) -> CouponResult<Coupon>` | validates; rejects duplicate code |
| `update_terms` | `(&self, code: &str, terms: CouponTerms) -> CouponResult<Coupon>` | replaces value/window/limits; keeps code/active/counter |
| `validate` | `(&self, code: &str, subtotal: &Money, redeemer: Option<&Redeemer>) -> CouponResult<AppliedDiscount>` | no redemption row |
| `redeem` | `(&self, code: &str, subtotal: &Money, redeemer: Option<&Redeemer>) -> CouponResult<AppliedDiscount>` | transaction + lock + redemption row + event after commit |
| `revoke` | `(&self, redemption_id: i64) -> CouponResult<()>` | transaction + lock + counter decrement + event after commit |
| `find` | `(&self, code: &str) -> CouponResult<Coupon>` | normalized lookup |
| `set_active` | `(&self, code: &str, active: bool) -> CouponResult<Coupon>` | no event |
| `discount_for` | `(&self, coupon: &Coupon, subtotal: &Money) -> CouponResult<i64>` | state/window/currency/min checks only; no usage-limit query |
| `find_coupon_by_id` | `(&self, id: CouponId) -> CouponResult<Option<Coupon>>` | |
| `coupon_for` | `(&self, owner: &impl HasCoupon) -> CouponResult<Option<Coupon>>` | |
| `find_redemption` | `(&self, id: RedemptionId) -> CouponResult<Option<Redemption>>` | |
| `redemption_for` | `(&self, owner: &impl HasRedemption) -> CouponResult<Option<Redemption>>` | |
| `active_redemption` | `(&self, coupon: CouponId) -> CouponResult<Option<Redemption>>` | newest non-revoked redemption |
| `coupons_by_ids` | `(&self, ids: &[CouponId]) -> CouponResult<Vec<Coupon>>` | ordered by id |
| `redemptions_by_ids` | `(&self, ids: &[RedemptionId]) -> CouponResult<Vec<Redemption>>` | ordered by id |

## Types

- `Money::new(amount, currency)`: amount in minor units (`i64`), currency trimmed/uppercased.
  `check()` rejects negative amount / empty currency.
- `NewCoupon::percent(code, basis_points)` / `::fixed(code, amount, currency)` with chainable
  `min_subtotal`, `max_discount`, `starts_at`, `ends_at`, `usage_limit`, `per_user_limit`,
  `active`.
- `CouponTerms::percent(...)` / `::fixed(...)` with same chainable term setters; used by
  `update_terms`.
- `Redeemer::new(class, id)`; class must be non-empty when checked.
- `AppliedDiscount { coupon_id, code, subtotal, discount, total, currency, redemption_id }`.

## Models

- `Coupon` table `nanasmuda_coupons`: `code` unique, `kind` (`percent`/`fixed`), `value`,
  `currency`, `min_subtotal`, `max_discount`, `starts_at`, `ends_at`, `usage_limit_total`,
  `usage_limit_per_user`, `times_redeemed`, `active`, timestamps.
- `Redemption` table `nanasmuda_redemptions`: `coupon_id`, `owner_type`, `owner_id`, `subtotal`,
  `discount`, `currency`, `redeemed_at`, `revoked_at`, timestamps.

## Integration

`CouponId`/`RedemptionId` wrap `i64`. Traits: `HasCoupon::coupon_id() -> Option<CouponId>`,
`HasRedemption::redemption_id() -> Option<RedemptionId>`. Helpers: `coupon_column`,
`redemption_column` add nullable indexed bigint columns. No foreign keys.

## Events

- `CouponRedeemed { coupon_id, redemption_id, discount }` dispatched after redeem commit.
- `CouponRevoked { coupon_id, redemption_id }` dispatched after revoke commit.

## Errors

`CouponError` is `Clone + Debug + Error + Status`. See [docs/errors.md](../../../../docs/errors.md).
