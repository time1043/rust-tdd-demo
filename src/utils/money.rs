#![allow(dead_code)]

use std::any::TypeId;

// Dollar
// ::new()
// .times()
// .amount

pub trait Money: 'static {
    fn amount(&self) -> i32;

    fn equals<T: Money>(&self, other: &T) -> bool {
        self.amount() == other.amount() && TypeId::of::<Self>() == TypeId::of::<T>()
    }

    fn times(&self, multiplier: i32) -> impl Money;
}

impl Money for Dollar {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn times(&self, multiplier: i32) -> impl Money {
        Dollar::new(self.amount * multiplier)
    }
}

impl Money for Franc {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn times(&self, multiplier: i32) -> impl Money {
        Franc::new(self.amount * multiplier)
    }
}

pub struct Dollar {
    amount: i32,
}

impl Dollar {
    pub fn new(amount: i32) -> Self {
        Self { amount }
    }
}

pub struct Franc {
    amount: i32,
}

impl Franc {
    pub fn new(amount: i32) -> Self {
        Self { amount }
    }
}

pub fn dollar(amount: i32) -> impl Money {
    Dollar::new(amount)
}

pub fn franc(amount: i32) -> impl Money {
    Franc::new(amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dollar_multiplication() {
        let five = dollar(5);

        assert!(Dollar::new(10).equals(&five.times(2)));

        assert!(Dollar::new(15).equals(&five.times(3)));
    }

    #[test]
    fn test_franc_multiplication() {
        let five = franc(5);

        assert!(Franc::new(10).equals(&five.times(2)));

        assert!(Franc::new(15).equals(&five.times(3)));
    }

    #[test]
    fn test_equality() {
        assert!(Dollar::new(5).equals(&Dollar::new(5)));
        assert!(!Dollar::new(5).equals(&Dollar::new(6)));

        assert!(Franc::new(5).equals(&Franc::new(5)));
        assert!(!Franc::new(5).equals(&Franc::new(6)));

        assert!(!Dollar::new(5).equals(&Franc::new(5)));
        assert!(!Franc::new(5).equals(&Dollar::new(5)));
    }
}
