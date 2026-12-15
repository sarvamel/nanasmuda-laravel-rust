# Compatibility

Version evidence for `nanasmuda-laravel` `0.1.3` at commit `e4f9c7f` (2026-12-14 audit).

## Versions

| Item | Value | Source |
| --- | --- | --- |
| Package | `nanasmuda-laravel` 0.1.8 | `Cargo.toml:1-3` |
| Library | `nanasmuda_laravel` | `Cargo.toml:23-24` |
| MSRV / edition | Rust 1.99 / 2024 | `Cargo.toml:4-5` |
| Framework dep | `laravel-rust` 0.3.0 (feature `database`) | `Cargo.toml:41-45` |
| Workspace deps | `serde 1.0.230`, `thiserror 2.0.21` | `Cargo.toml:53-56`, `Cargo.lock` |
| License | MIT | `Cargo.toml:6`, `LICENSE.md` |

## Features and drivers

| Feature | Effect | Source |
| --- | --- | --- |
| `sqlite` | forwards to `laravel-rust/database-sqlite` | `Cargo.toml:58-61` |
| `postgres` | forwards to `laravel-rust/database-postgres` | `Cargo.toml:58-61` |
| `mysql` | forwards to `laravel-rust/database-mysql` | `Cargo.toml:58-61` |

No default driver feature. The application selects its driver; package features are for standalone
builds/tests/docs.rs (`Cargo.toml:35-39` docs.rs metadata uses `sqlite`).

## CI coverage

From [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

- `test`: fmt, clippy `-D warnings`, `cargo test --all-targets --features sqlite`,
  `cargo test --doc --features sqlite`, `--all-features` check, rustdoc `-D warnings`,
  `cargo publish --dry-run --features sqlite`.
- `postgres`: PostgreSQL 18 service, tests + doctests with `--features postgres`.
- `mysql`: MySQL 8.4 service, tests + doctests with `--features mysql`.
- `playground`: smoke test.
- `msrv`: Rust 1.99.0 check, including postgres feature.
- `package`: `cargo package --list`.

## Public surface (0.1.3)

- Engine: `CouponEngine` (`create`, `update_terms`, `validate`, `redeem`, `revoke`, `find`,
  `set_active`, `discount_for`, `default_currency`) plus integration lookups
  (`find_coupon_by_id`, `coupon_for`, `find_redemption`, `redemption_for`, `active_redemption`,
  `coupons_by_ids`, `redemptions_by_ids`).
- Types: `NewCoupon`, `CouponTerms`, `Money`, `Redeemer`, `AppliedDiscount`.
- Models: `Coupon`, `CouponKind`, `Redemption`.
- Errors/events: `CouponError`, `CouponResult`, `CouponRedeemed`, `CouponRevoked`.
- Integration: `CouponId`, `RedemptionId`, `HasCoupon`, `HasRedemption`, `COUPON_TABLE`,
  `COUPON_COLUMN`, `REDEMPTION_TABLE`, `REDEMPTION_COLUMN`, `coupon_column`, `redemption_column`.
- Config/provider: `NanasmudaConfig`, `NanasmudaServiceProvider`.

Source: [`src/lib.rs:55-62`](../src/lib.rs#L55-L62).

## Known drift / notes

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | fixed in this docs pass | README and docs did not mention the 0.1.3 integration surface, typed IDs, redemption lookup helpers, events, or `applied.redemption_id`; updated. |
| D-002 | fixed in this docs pass | `docs/architecture.md` tree omitted `src/events.rs`, `src/integration.rs`, and `src/services/coupons/integration.rs`; updated. |
| D-003 | fixed in this docs pass | No `docs/errors.md` or `docs/compatibility.md` existed; added. |
| D-004 | open | `CHANGELOG.md` section order is 0.1.1, 0.1.3, 0.1.0 (non-chronological). |
| D-005 | open | `CouponRedeemed`/`CouponRevoked` are dispatched after the DB transaction commits; a listener error returns `CouponError::Database` after the write committed (same class as jambubiji apply event). |
| D-006 | open | `update_terms`/`set_active` do not dispatch events; only redeem/revoke dispatch. |
| D-007 | open | No `AGENTS.md`/`AGENT.md` in package. |
| D-008 | open | `prune` deletes expired coupons by `ends_at < now` and relies on DB cascade for redemptions; no retention window. |
