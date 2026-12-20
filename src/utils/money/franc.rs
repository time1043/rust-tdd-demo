use std::fmt;

use super::AnyMoney;

pub struct Franc {
    amount: i32,
    currency: &'static str,
}

impl Franc {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl AnyMoney for Franc {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &'static str {
        self.currency
    }
}

impl fmt::Display for Franc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

pub fn franc(amount: i32) -> impl AnyMoney {
    Franc::new(amount, "CHF")
}
