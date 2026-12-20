use std::fmt;

pub struct Money {
    amount: i32,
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
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}
