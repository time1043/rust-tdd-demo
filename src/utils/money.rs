#![allow(dead_code)]

use std::collections::HashMap;
use std::fmt;

// Dollar
// ::new()
// .times()
// .amount

pub fn dollar(amount: i32) -> Money {
    Money::new(amount, "USD")
}

pub fn franc(amount: i32) -> Money {
    Money::new(amount, "CHF")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    pub fn plus(&self, addend: &Self) -> Sum {
        Sum::new(*self, *addend)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

// Expression
// Bank

pub trait Expression {
    fn reduce(&self, bank: &Bank, to: &'static str) -> Option<Money>;
}

impl Expression for Money {
    fn reduce(&self, bank: &Bank, to: &'static str) -> Option<Money> {
        let rate = bank.rate(self.currency, to)?;
        Some(Money::new(self.amount / rate, to))
    }
}

impl Expression for Sum {
    fn reduce(&self, _bank: &Bank, to: &'static str) -> Option<Money> {
        let amount = self.augend.amount + self.addend.amount;
        Some(Money::new(amount, to))
    }
}

#[derive(Default)]
pub struct Bank {
    rates: HashMap<Pair, i32>,
}

impl Bank {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reduce(&self, source: &dyn Expression, to: &'static str) -> Option<Money> {
        source.reduce(self, to)
    }

    pub fn add_rate(&mut self, from: &'static str, to: &'static str, rate: i32) {
        self.rates.insert(Pair::new(from, to), rate);
    }

    pub fn rate(&self, from: &'static str, to: &'static str) -> Option<i32> {
        if from == to {
            return Some(1);
        }
        self.rates.get(&Pair::new(from, to)).copied()
    }
}

pub struct Sum {
    pub augend: Money,
    pub addend: Money,
}

impl Sum {
    pub fn new(augend: Money, addend: Money) -> Self {
        Self { augend, addend }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Pair {
    from: &'static str,
    to: &'static str,
}

impl Pair {
    fn new(from: &'static str, to: &'static str) -> Self {
        Self { from, to }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication() {
        let five = dollar(5);

        assert!(dollar(10).equals(&five.times(2)),);

        assert!(dollar(15).equals(&five.times(3)));
    }

    #[test]
    fn test_equality() {
        assert!(dollar(5).equals(&dollar(5)));
        assert!(!dollar(5).equals(&dollar(6)));

        assert!(!dollar(5).equals(&franc(5)));
        assert!(!franc(5).equals(&dollar(5)));
    }

    #[test]
    fn test_currency() {
        assert_eq!("USD", dollar(1).currency());
        assert_eq!("CHF", franc(1).currency());
    }

    #[test]
    fn test_simple_addition() {
        let five = dollar(5);
        let sum = five.plus(&five);

        let bank = Bank::new();
        let reduced = bank.reduce(&sum, "USD");
        assert_eq!(Some(dollar(10)), reduced);
    }

    #[test]
    fn test_plus_returns_sum() {
        let five = dollar(5);
        let sum = five.plus(&five);

        assert_eq!(five, sum.augend);
        assert_eq!(five, sum.addend);
    }

    #[test]
    fn test_reduce_sum() {
        let sum = Sum::new(dollar(3), dollar(4));

        let bank = Bank::new();
        let reduced = bank.reduce(&sum, "USD");
        assert_eq!(Some(dollar(7)), reduced);
    }

    #[test]
    fn test_reduce_money() {
        let bank = Bank::new();
        let reduced = bank.reduce(&dollar(1), "USD");
        assert_eq!(Some(dollar(1)), reduced);
    }

    #[test]
    fn test_reduce_money_different_currency() {
        let mut bank = Bank::new();
        bank.add_rate("CHF", "USD", 2);

        let reduced = bank.reduce(&franc(2), "USD");
        assert_eq!(Some(dollar(1)), reduced);
    }

    #[test]
    fn test_identity_rate() {
        assert_eq!(Some(1), Bank::new().rate("USD", "USD"));
    }

    #[test]
    fn test_missing_rate() {
        let bank = Bank::new();
        assert_eq!(None, bank.rate("CHF", "USD"));
        assert_eq!(None, bank.reduce(&franc(2), "USD"));
    }
}
