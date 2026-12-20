use std::fmt;

use super::Money;

pub trait AnyMoney: fmt::Display {
    fn amount(&self) -> i32;
    fn currency(&self) -> &'static str;

    fn equals<T: AnyMoney>(&self, other: &T) -> bool {
        self.amount() == other.amount() && self.currency() == other.currency()
    }

    fn times(&self, multiplier: i32) -> impl AnyMoney {
        Money::new(self.amount() * multiplier, self.currency())
    }
}
