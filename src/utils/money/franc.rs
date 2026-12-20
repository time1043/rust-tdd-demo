use super::Money;

pub fn franc(amount: i32) -> Money {
    Money::new(amount, "CHF")
}
