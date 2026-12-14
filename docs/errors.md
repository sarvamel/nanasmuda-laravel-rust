# Errors

`CouponError` lives in [`src/error.rs`](../src/error.rs). It derives `thiserror::Error` and
`laravel::errors::Status`, so a handler can return it with `?` and let the framework render the
mapped HTTP status.

## Result type

`CouponResult<T> = Result<T, CouponError>` ([`src/error.rs:5-6`](../src/error.rs#L5-L6)).

## Variants

| Variant | Meaning | Status |
| --- | --- | --- |
| `InvalidCode` | Code was empty after trim or longer than 255 bytes in normalized form | 422 |
| `AlreadyExists(String)` | A coupon with that normalized code already exists | 409 |
| `NotFound(String)` | No coupon has that code | 404 |
| `Inactive(String)` | Coupon exists but `active` is false | 422 |
| `NotStarted(String, Timestamp)` | `starts_at` is in the future | 422 |
| `Expired(String, Timestamp)` | `ends_at` has passed | 422 |
| `MinSubtotal(String, i64)` | Subtotal is below `min_subtotal` | 422 |
| `UsageLimitReached(String)` | Total redemption limit reached | 409 |
| `PerUserLimitReached(String, i64)` | Redeemer hit the per-user limit | 409 |
| `RedeemerRequired(String)` | A per-user limit exists but no redeemer was supplied | 422 |
| `CurrencyMismatch(String, String, String)` | Coupon currency does not match subtotal currency | 422 |
| `MissingCurrency(String)` | Fixed-amount coupon has no currency | 422 |
| `NegativeAmount(i64)` | Amount/min/max/limit value was negative where not allowed | 422 |
| `EmptyCurrency` | Currency was empty after trim | 422 |
| `InvalidPercent(i64)` | Percent basis points outside 1..=10000 | 422 |
| `InvalidValue(i64)` | Value that must be positive was <= 0 | 422 |
| `InvalidWindow` | `ends_at <= starts_at` | 422 |
| `InvalidRedeemer` | Redeemer class name was empty after trim | 422 |
| `RedemptionNotFound(i64)` | No redemption row for that ID | 404 |
| `AlreadyRevoked(i64)` | Redemption was already revoked | 409 |
| `Database(laravel::Error)` | Framework/database error | 500 |

Source: [`src/error.rs:8-122`](../src/error.rs#L8-L122).

## When they occur

- `create`: `InvalidCode`, `InvalidPercent`/`InvalidValue`, `MissingCurrency`, `EmptyCurrency`,
  `NegativeAmount`, `InvalidWindow`, `AlreadyExists`, `Database`.
- `update_terms`: same validation errors as create (minus code/active fields) plus `NotFound`,
  `Database`.
- `validate`: `NotFound` (lookup), `Inactive`/`NotStarted`/`Expired`/`CurrencyMismatch`/
  `MissingCurrency`/`MinSubtotal`/`NegativeAmount`/`EmptyCurrency` (discount checks),
  `UsageLimitReached`/`RedeemerRequired`/`InvalidRedeemer`/`PerUserLimitReached` (usage checks),
  `Database`.
- `redeem`: all validate-side errors plus `InvalidRedeemer` (early check), `AlreadyExists` not
  possible, `Database`; on concurrent duplicate code races create returns `AlreadyExists`.
- `revoke`: `RedemptionNotFound`, `AlreadyRevoked`, `Database`.
- `set_active`/`find`: `InvalidCode`, `NotFound`, `Database`.
- `integration` lookups: `Database` (missing IDs return `Ok(None)`).

## Notes

- `redeem` and `revoke` run in a transaction. `redeem` dispatches `CouponRedeemed` after commit;
  `revoke` dispatches `CouponRevoked` after commit. A listener error is propagated as
  `laravel::Error` and mapped to `CouponError::Database` after the write has committed.
- `validate` does not record a redemption; it still checks usage limits with live queries.
- `discount_for` checks coupon state/window/currency/minimum but not usage limits.
- `normalize_code` trims and uppercases; codes longer than 255 characters are rejected.
