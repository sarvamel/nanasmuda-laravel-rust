# Architecture

`src/` is grouped by responsibility, and each file holds one implementation. A file that grows a
second type, command, or operation is a misplaced directory, not a longer file. The exception is
`models/`: only a model stands alone as a file there, and an enum that types a model column lives in
that model's file.

## Tree

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs                NanasmudaServiceProvider: config, migrations, schedule
├── config.rs                  NanasmudaConfig and NANASMUDA_*
├── error.rs                   CouponError and CouponResult
├── events.rs                  CouponRedeemed / CouponRevoked
├── integration.rs             consumer traits, typed IDs, column helpers
├── models/
│   ├── mod.rs
│   ├── coupon.rs              Coupon and CouponKind
│   └── redemption.rs          Redemption
├── services/
│   └── coupons/
│       ├── mod.rs                 CouponEngine, new(), singleton registration
│       ├── create.rs              one public operation per file
│       ├── default_currency.rs
│       ├── discount_at.rs         discount_at() and its percent_of() helper
│       ├── discount_for.rs
│       ├── find.rs
│       ├── integration.rs         coupon/redemption lookups for consumers
│       ├── redeem.rs
│       ├── revoke.rs
│       ├── set_active.rs
│       ├── update_terms.rs
│       ├── validate.rs
│       └── check_usage.rs         shared private helper
├── console/
│   ├── mod.rs
│   ├── create.rs              one #[command] per file
│   ├── disable.rs
│   ├── list.rs
│   ├── prune.rs
│   ├── report.rs
│   └── show.rs
└── support/
    ├── mod.rs
    ├── code/
    │   ├── mod.rs
    │   └── normalize_code.rs  pure: trim and upper-case a code
    ├── label/
    │   ├── mod.rs
    │   └── kind_label.rs      CouponKind display name
    └── types/
        ├── mod.rs
        ├── applied_discount.rs
        ├── coupon_terms.rs
        ├── money.rs
        ├── new_coupon.rs
        └── redeemer.rs
```

## Rules

- `models/`: one model per file, named after the model in snake_case, with its inherent `impl` in
  the same file. Only a model stands alone here. `CouponKind` types a column of `Coupon`, so it lives
  in `coupon.rs`. Input and value types live in `support/types/`.
- `services/coupons/`: one public operation per file, named after the operation. A private helper used by
  several operations gets its own file (`src/services/coupons/check_usage.rs`, `src/services/coupons/discount_at.rs`). A helper used by one
  operation stays in that operation's file (`percent_of` in `src/services/coupons/discount_at.rs`).
- `console/`: one `#[command]` function per file, named after the command verb.
- `support/`: one small pure function per file under a concern directory, plus the input and value
  types under `types/`. Anything that opens a transaction or locks a row belongs to `services/coupons/`.
- Module index files declare modules and re-exports. `src/services/coupons/mod.rs` also holds the type, its constructor,
  and the singleton registration.
- Every module is declared in `src/lib.rs` or its parent module index. An undeclared file is not compiled,
  and its command attributes never run.

## Where new code goes

| Addition | File |
| --- | --- |
| Model | `models/<model>.rs` and `src/models/mod.rs` |
| Enum for a model column | the model file, next to the field it types |
| Input or value type | `support/types/<type>.rs` and `src/support/types/mod.rs` |
| Engine operation | `src/services/coupons/<operation>.rs` and `src/services/coupons/mod.rs` |
| Engine helper used by more than one operation | `src/services/coupons/<helper>.rs` and `src/services/coupons/mod.rs` |
| Console command | `src/console/<verb>.rs` and `src/console/mod.rs` |
| Pure helper used by more than one layer | `src/support/<concern>/<function>.rs` and the concern module index |
| Migration | `database/migrations/` |

## Adding a feature

A new engine operation touches three places: the operation file, its `mod` declaration in
`services/coupons/mod.rs`, and a test. A new command adds the command file and its `mod` declaration. A new
command runs on a timer only after it is added to the provider's schedule in `src/provider.rs`.
