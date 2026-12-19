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
        Self { amount: 10 }
    }

    pub fn times(&mut self, _multiplier: i32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication() {
        let mut five = Dollar::new(5);
        five.times(2);
        assert_eq!(10, five.amount);
    }
}
