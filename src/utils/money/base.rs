use std::fmt;

use super::Sum;

pub fn dollar(amount: i32) -> Money {
    Money::new(amount, "USD")
}

pub fn franc(amount: i32) -> Money {
    Money::new(amount, "CHF")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub(super) amount: i32,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }

    pub fn currency(&self) -> &'static str {
        self.currency
    }

    pub fn equals(&self, other: &Self) -> bool {
        self.amount == other.amount && self.currency == other.currency
    }

    pub fn times(&self, multiplier: i32) -> Self {
        Self::new(self.amount * multiplier, self.currency)
    }

    pub fn plus(&self, addend: &Self) -> Sum {
        Sum::new(*self, *addend)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}
