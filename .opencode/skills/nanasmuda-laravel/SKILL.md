---
name: nanasmuda-laravel
description: Use when adding coupons and discounts to a Laravel for Rust application with nanasmuda-laravel 0.1.3: create/validate/redeem/revoke coupons, handle fixed/percent rules, apply usage limits, store coupon/redemption references, or listen to coupon events.
---

# nanasmuda-laravel usage

`nanasmuda-laravel` is a coupon engine for `laravel-rust` 0.3.0. It owns coupon rules and the
redemption ledger (`nanasmuda_coupons`, `nanasmuda_redemptions`), not checkout UI.

Package `nanasmuda-laravel` `0.1.3` (library `nanasmuda_laravel`), commit `e4f9c7f`, Rust 1.99,
edition 2024. Source and docs are authoritative.

## Use it when

- You need percent or fixed discounts with code normalization, windows, min subtotal, max discount,
  and total/per-user limits.
- You need a safe redeem flow that records a redemption and can be revoked on refund.
- A consumer record needs to store a coupon/redemption ID and resolve it through traits.

## Do not use it when

- You need cart pricing, tax, shipping, or payment capture. Those belong in the calling app.
- You need multi-currency conversion. Money is minor units + currency code; fixed coupons require a
  matching currency.

## Fast path

1. Add `nanasmuda-laravel = "0.1"` and a `laravel-rust` driver feature.
2. Register `NanasmudaServiceProvider` and run migrations.
3. Build `NewCoupon::percent` or `NewCoupon::fixed` and call `CouponEngine::create`.
4. Preview with `validate(code, subtotal, redeemer)`; commit with `redeem(...)`.
5. Store `AppliedDiscount::redemption_id` for refunds; call `revoke(redemption_id)`.
6. For consumer references, implement `HasCoupon`/`HasRedemption` and use `coupon_column`/
   `redemption_column` migration fragments.

## Core rules

- Codes are trimmed and uppercased; empty/too-long codes are invalid.
- Percent values are basis points (`1000` = 10%); fixed values are minor units.
- Discount is clamped by subtotal and optional `max_discount`; min subtotal/currency/window/active
  checks apply.
- `redeem` locks the coupon row, checks usage, inserts redemption, increments counter, commits,
  then dispatches `CouponRedeemed`.
- `revoke` locks redemption, rejects double revoke, clears revoked timestamp, decrements counter,
  commits, then dispatches `CouponRevoked`.
- A per-user limit requires a `Redeemer`; revoked redemptions do not count.
- Events/listener failures after commit surface as `Database` after the write committed.

## Read next

- [README.md](../../../README.md)
- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)
- [References](references/api.md)
- [Recipes](references/recipes.md)
- [Pitfalls](references/errors-and-pitfalls.md)
- [Internals](references/internals.md)
- [Compatibility reference](references/compatibility.md)
- [Evidence](references/evidence.md)
