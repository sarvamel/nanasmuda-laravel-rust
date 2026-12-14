# Recipes

## Create and redeem a percent coupon

```rust
use laravel::container::Inject;
use nanasmuda_laravel::{CouponEngine, Money, NewCoupon, Redeemer};

async fn checkout(engine: Inject<CouponEngine>) -> nanasmuda_laravel::CouponResult<i64> {
    engine.create(NewCoupon::percent("SAVE10", 1_000).per_user_limit(1)).await?;

    let subtotal = Money::new(10_000, "USD");
    let customer = Redeemer::new("user", 42);
    let applied = engine.redeem("SAVE10", &subtotal, Some(&customer)).await?;
    // applied.discount == 1000, applied.total == 9000
    Ok(applied.redemption_id.expect("redeem records redemption"))
}
```

## Fixed amount coupon

```rust
let coupon = NewCoupon::fixed("FIVEOFF", 500, "USD")
    .min_subtotal(2_000)
    .max_discount(500)
    .usage_limit(100);
engine.create(coupon).await?;
```

## Preview without recording

```rust
let applied = engine.validate("SAVE10", &Money::new(10_000, "USD"), None).await?;
assert!(applied.redemption_id.is_none());
```

## Update terms

```rust
use nanasmuda_laravel::CouponTerms;

engine
    .update_terms("SAVE10", CouponTerms::percent(1_500).usage_limit(500))
    .await?;
```

`update_terms` replaces terms but keeps code, active flag, and redemption counter.

## Revoke on refund

```rust
engine.revoke(redemption_id).await?;
```

Revoking twice returns `AlreadyRevoked`.

## Consumer integration

```rust
use nanasmuda_laravel::{CouponId, HasCoupon, HasRedemption, RedemptionId, coupon_column, redemption_column};

struct OrderDiscount { coupon_id: Option<i64>, redemption_id: Option<i64> }
impl HasCoupon for OrderDiscount {
    fn coupon_id(&self) -> Option<CouponId> { self.coupon_id.map(CouponId::new) }
}
impl HasRedemption for OrderDiscount {
    fn redemption_id(&self) -> Option<RedemptionId> { self.redemption_id.map(RedemptionId::new) }
}

let coupon = engine.coupon_for(&order_discount).await?;
let redemption = engine.redemption_for(&order_discount).await?;
```

Migration:

```rust
coupon_column(&mut table);
redemption_column(&mut table);
```

## Commands

```sh
laravel nanasmuda:coupon:create SAVE10 --percent 10 --usage-limit 100 --days 30
laravel nanasmuda:coupon:create FIVEOFF --amount 500 --currency USD --min-subtotal 2000
laravel nanasmuda:coupon:list --all
laravel nanasmuda:coupon:show SAVE10
laravel nanasmuda:coupon:disable SAVE10
laravel nanasmuda:report
laravel nanasmuda:prune
```
