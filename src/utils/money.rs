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

    pub fn times(&mut self, multiplier: i32) -> Dollar {
        self.amount *= multiplier;
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication() {
        let mut five = Dollar::new(5);

        let mut product = five.times(2);
        assert_eq!(10, product.amount); // five: 5 ✅

        product = five.times(3);
        assert_eq!(15, product.amount);
    }
}
