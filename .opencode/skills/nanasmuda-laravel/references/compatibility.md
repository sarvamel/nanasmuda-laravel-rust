# Compatibility

Reference summary for `nanasmuda-laravel` `0.1.3` (`e4f9c7f`). Full detail:
[docs/compatibility.md](../../../../docs/compatibility.md).

## Versions

| Item | Value |
| --- | --- |
| Package/library | `nanasmuda-laravel` 0.1.3 / `nanasmuda_laravel` |
| MSRV / edition | Rust 1.99 / 2024 |
| Framework | `laravel-rust` 0.3.0 (database) |
| DB drivers | sqlite/postgres/mysql feature forwarding; no default |

## CI

fmt, clippy -D warnings, sqlite tests+doctests, all-features check, rustdoc -D warnings,
publish dry-run, postgres/mysql service tests, playground, MSRV 1.99 check, package list.

## Known drift

- D-001..D-003 fixed in this docs pass (integration/events/errors/compat docs added).
- D-004 changelog section order is non-chronological.
- D-005 redeem/revoke dispatch events after commit; listener failure can return Database after write committed.
- D-006 only redeem/revoke dispatch events.
- D-007 no AGENTS.md/AGENT.md in package.
- D-008 prune deletes expired coupons with cascade.
