#![allow(dead_code)]

// Dollar
// ::new()
// .times()
// .amount

pub struct Dollar {
    amount: i32,
}

impl Dollar {
    pub fn new(amount: i32) -> Self {
        Self { amount }
    }

    pub fn times(&self, multiplier: i32) -> Dollar {
        Dollar::new(self.amount * multiplier)
    }

    pub fn equals(&self, other: &Dollar) -> bool {
        self.amount == other.amount
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication() {
        let five = Dollar::new(5);

        let mut product = five.times(2);
        assert!(Dollar::new(10).equals(&product));

        product = five.times(3);
        assert!(Dollar::new(15).equals(&product));
    }

    #[test]
    fn test_equality() {
        assert!(Dollar::new(5).equals(&Dollar::new(5)));
        assert!(!Dollar::new(5).equals(&Dollar::new(6)));
    }
}
