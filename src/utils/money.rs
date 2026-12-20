#![allow(dead_code)]

use std::{any::TypeId, fmt};

// Dollar
// ::new()
// .times()
// .amount

pub trait AnyMoney: fmt::Display + 'static {
    fn amount(&self) -> i32;

    fn currency(&self) -> &str;

    fn equals<T: AnyMoney>(&self, other: &T) -> bool {
        self.amount() == other.amount() && TypeId::of::<Self>() == TypeId::of::<T>()
    }

    fn times(&self, multiplier: i32) -> impl AnyMoney;
}

impl AnyMoney for Dollar {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &str {
        self.currency
    }

    fn times(&self, multiplier: i32) -> impl AnyMoney {
        Dollar::new(self.amount * multiplier, self.currency)
    }
}

impl AnyMoney for Franc {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &str {
        self.currency
    }

    fn times(&self, multiplier: i32) -> impl AnyMoney {
        Franc::new(self.amount * multiplier, self.currency)
    }
}

pub struct Dollar {
    amount: i32,
    currency: &'static str,
}

impl Dollar {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

pub struct Franc {
    amount: i32,
    currency: &'static str,
}

impl Franc {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

pub fn dollar(amount: i32) -> impl AnyMoney {
    Dollar::new(amount, "USD")
}

pub fn franc(amount: i32) -> impl AnyMoney {
    Franc::new(amount, "CHF")
}

impl fmt::Display for Dollar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl fmt::Display for Franc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

pub struct Money {
    amount: i32,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl AnyMoney for Money {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &str {
        self.currency
    }

    fn times(&self, multiplier: i32) -> impl AnyMoney {
        Money::new(self.amount * multiplier, self.currency)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dollar_multiplication() {
        let five = dollar(5);

        assert!(dollar(10).equals(&five.times(2)),);

        assert!(dollar(15).equals(&five.times(3)));
    }

    #[test]
    fn test_franc_multiplication() {
        let five = franc(5);

        assert!(
            franc(10).equals(&five.times(2)),
            "expected: <{}>, but was: <{}>",
            franc(10),     // Franc
            five.times(2)  // Franc
        );

        assert!(franc(15).equals(&five.times(3)));
    }

    #[test]
    fn test_equality() {
        assert!(dollar(5).equals(&dollar(5)));
        assert!(!dollar(5).equals(&dollar(6)));

        assert!(franc(5).equals(&franc(5)));
        assert!(!franc(5).equals(&franc(6)));

        assert!(!dollar(5).equals(&franc(5)));
        assert!(!franc(5).equals(&dollar(5)));
    }

    #[test]
    fn test_currency() {
        assert_eq!("USD", dollar(1).currency());
        assert_eq!("CHF", franc(1).currency());
    }

    #[test]
    fn test_different_class_equality() {
        assert!(Money::new(10, "CHF").equals(&Franc::new(10, "CHF")));
    }
}
