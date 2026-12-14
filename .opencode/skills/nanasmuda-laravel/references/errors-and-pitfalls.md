# Errors and pitfalls

## Common errors

| Variant | Typical cause | Fix |
| --- | --- | --- |
| `InvalidCode` | empty/whitespace/too-long code | normalize input; keep <= 255 chars |
| `AlreadyExists` | duplicate code on create | choose new code or load existing |
| `NotFound` | unknown code | create/check code |
| `Inactive` / `NotStarted` / `Expired` | coupon state/window | enable or adjust terms/window |
| `MinSubtotal` | cart too small | lower min or reject |
| `UsageLimitReached` / `PerUserLimitReached` | limits exhausted | issue new code or raise limits |
| `RedeemerRequired` | per-user limit but redeemer missing | pass `Redeemer` |
| `CurrencyMismatch` / `MissingCurrency` / `EmptyCurrency` | money/currency mismatch | use matching currency code |
| `InvalidPercent` / `InvalidValue` / `InvalidWindow` / `NegativeAmount` | bad input | fix values before call |
| `InvalidRedeemer` | empty redeemer class | pass non-empty class like `user`/`order` |
| `RedemptionNotFound` / `AlreadyRevoked` | bad revoke target or double revoke | store redemption id; treat already-revoked as idempotent in caller if desired |
| `Database` | DB or post-commit listener failure | inspect inner error; reconcile committed writes |

## Pitfalls

- `validate` does not write a redemption. Use `redeem` when the order is placed.
- `redeem`/`revoke` dispatch events after commit. A listener error can return `Database` after the
  row/counter change committed; retry safely (same redemption may already exist/revocation may be done).
- `discount_for` ignores usage limits; use `validate`/`redeem` for enforceable checks.
- Per-user limit counts only non-revoked redemptions for same `owner_type` + `owner_id`.
- `update_terms` keeps `times_redeemed` and `active`; pass the intended full term set.
- `prune` deletes expired coupons (and cascades redemptions). Run only if history is not needed.
- Money has no decimal scale metadata. Keep minor units consistent in the caller.
