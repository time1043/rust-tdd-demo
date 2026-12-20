use super::Money;

pub fn dollar(amount: i32) -> Money {
    Money::new(amount, "USD")
}
