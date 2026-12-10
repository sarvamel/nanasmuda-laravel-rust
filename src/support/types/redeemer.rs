/// The record a coupon is redeemed for, used to enforce per-user limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redeemer {
    /// The kind of record, such as `user`.
    pub class: String,
    /// The record's key.
    pub id: i64,
}

impl Redeemer {
    /// Build a redeemer from a class name and a key.
    pub fn new(class: impl Into<String>, id: i64) -> Self {
        Self {
            class: class.into(),
            id,
        }
    }
}
