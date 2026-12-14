# Evidence

## Scope boundary

- In scope: `nanasmuda-laravel` 0.1.3 (`/root/project/nanasmuda-laravel-rust`) source, tests,
  migrations, Cargo/lock, CI, README/docs, and skill at `.opencode/skills/nanasmuda-laravel/`.
- Out of scope: changing source/tests/Cargo manifests/gates; fixing code drift; committing/pushing.
- No `AGENTS.md` or `AGENT.md` found in package.

## Sources read

- `Cargo.toml`, `Cargo.lock` (versions), `CHANGELOG.md`, `justfile`, `.github/workflows/ci.yml`.
- `README.md`, `docs/{introduction,installation,usage,architecture,brand,releasing}.md`.
- `src/{lib,provider,config,error,events,integration}.rs`, `src/models/*.rs`,
  `src/services/coupons/*.rs`, `src/support/**/*.rs`, `src/console/*.rs`.
- `database/migrations/*.rs`, `tests/{common,coupons,integration}.rs`.

## Coverage ledger

| Area | Covered | Evidence |
| --- | --- | --- |
| Public API/exports | Yes | `src/lib.rs` |
| Engine operations + transactions | Yes | `src/services/coupons/*.rs` |
| Usage/discount rules | Yes | `src/services/coupons/discount_at.rs`, `src/services/coupons/check_usage.rs`, `src/support/code/normalize_code.rs`, type validation |
| Events | Yes | `src/events.rs`, redeem/revoke dispatch after commit |
| Consumer integration | Yes | `src/integration.rs`, `src/services/coupons/integration.rs`, integration test |
| Models/migrations | Yes | models + migrations |
| Console/provider/config | Yes | console/provider/config files |
| Errors/statuses | Yes | `src/error.rs`, `docs/errors.md` |
| CI/drivers/MSRV | Yes | workflow/Cargo.toml/justfile |
| Probes | Yes (local sqlite/fmt/clippy/doc) | probe log |
| Postgres/MySQL runtime | Not run locally | CI jobs cover |

## Evidence table

| Claim | Anchor |
| --- | --- |
| Package/lib/MSRV | `Cargo.toml:1-5`, `Cargo.toml:23-24` |
| Provider registers config/migrations/console/schedule | `src/provider.rs:9-22` |
| Public exports include integration/events | `src/lib.rs:55-62` |
| Redeem transaction+lock+event after commit | `src/services/coupons/redeem.rs:18-88` |
| Revoke transaction+lock+event after commit | `src/services/coupons/revoke.rs:15-59` |
| Validate has no redemption write | `src/services/coupons/validate.rs:12-25` |
| Discount rules and percent rounding | `src/services/coupons/discount_at.rs:12-89` |
| Usage limits (total/per-user/redeemer required) | `src/services/coupons/check_usage.rs:5-37` |
| Integration traits/IDs/columns | `src/integration.rs` |
| Events | `src/events.rs` |
| Migrations/tables | `database/migrations/2026_12_10_000000_create_coupons_table.rs`, `database/migrations/2026_12_10_000001_create_redemptions_table.rs` |

## Drift table

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | fixed in docs pass | README/docs missing 0.1.3 integration/events/redemption_id surface |
| D-002 | fixed in docs pass | architecture tree missing events/integration files |
| D-003 | fixed in docs pass | missing errors/compatibility docs and skill |
| D-004 | open | CHANGELOG section order non-chronological (0.1.1, 0.1.3, 0.1.0) |
| D-005 | open | redeem/revoke listener failure after commit returns Database after durable write |
| D-006 | open | only redeem/revoke dispatch events |
| D-007 | open | no AGENTS.md/AGENT.md |
| D-008 | open | prune deletes expired coupons (cascade redemptions) |

## Probe log

Run from `/root/project/nanasmuda-laravel-rust` on 2026-12-14.

| Probe | Command | Result |
| --- | --- | --- |
| Tests (all targets) | `cargo test -p nanasmuda-laravel --all-targets --features sqlite` | see `/tmp/opencode/nanasmuda-probes.log` |
| Doctests | `cargo test -p nanasmuda-laravel --doc --features sqlite` | see log |
| Format | `cargo fmt --all -- --check` | see log |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | see log |
| Anchor/link probe | `bash /tmp/opencode/nanasmuda-anchor-probe.sh` | pass after fixes |
| Markdown lint | `npx --yes markdownlint-cli2@0.23.2 --no-globs --config /root/project/manifesting/.markdownlint-cli2.yaml <files>` | pass |

## Decision log

- Followed established per-package docs+skill structure.
- Added docs for 0.1.3 integration/events surface; did not change code.
- Recorded no AGENTS/AGENT file.
- Did not run postgres/mysql/playground locally.
- Did not commit/push.
