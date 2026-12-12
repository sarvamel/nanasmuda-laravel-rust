# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.1 - 2026-12-12

### Changed

- Publish the service-layer layout that already shipped in the repository. Public exports are unchanged.

## Unreleased

### Documentation

- Clarified that applications choose the database driver and that the crate's driver features are
  for standalone builds and docs.rs.

## 0.1.0 - 2026-12-10

### Added

- `CouponEngine` with `validate`, `redeem`, `revoke`, `create`, `find`, `set_active`, and
  `discount_for`.
- Percentage coupons stored in basis points and rounded half up, with an optional maximum discount.
- Fixed-amount coupons in minor units, with a currency and a subtotal clamp.
- Validity windows, minimum subtotals, total usage limits, and per-redeemer usage limits.
- Redemption ledger with `lock_for_update` and a transactional counter increment.
- Revocation that decrements the counter and rejects a second revoke.
- `Money` in minor units plus currency, and `CouponError` with HTTP statuses.
- `nanasmuda:coupon:create`, `nanasmuda:coupon:list`, `nanasmuda:coupon:show`,
  `nanasmuda:coupon:disable`, `nanasmuda:report`, and a scheduled `nanasmuda:prune`.
- `nanasmuda_coupons` and `nanasmuda_redemptions` migrations.
- `NANASMUDA_DEFAULT_CURRENCY` configuration.
- Wordmark, dark wordmark, mark, app icon, an HTTP review page, and `docs/brand.md` in the ecosystem
  DNA.
- SQLite, PostgreSQL, and MySQL test jobs, a playground smoke test, rustdoc with warnings denied,
  and a publish dry run in CI.
