use std::fmt;

use super::AnyMoney;

// Dollar
// ::new()
// .times()
// .amount

pub struct Dollar {
    amount: i32,
    currency: &'static str,
}

impl Dollar {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl AnyMoney for Dollar {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &'static str {
        self.currency
    }
}

impl fmt::Display for Dollar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

pub fn dollar(amount: i32) -> impl AnyMoney {
    Dollar::new(amount, "USD")
}
