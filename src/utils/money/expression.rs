use super::Money;

pub trait Expression {
    fn reduce(&self, to: &'static str) -> Money;
}

impl Expression for Money {
    fn reduce(&self, _to: &'static str) -> Money {
        *self
    }
}

impl Expression for Sum {
    fn reduce(&self, to: &'static str) -> Money {
        let amount = self.augend.amount + self.addend.amount;
        Money::new(amount, to)
    }
}

#[derive(Default)]
pub struct Bank;

impl Bank {
    pub fn new() -> Self {
        Self
    }

    pub fn reduce(&self, source: &dyn Expression, to: &'static str) -> Money {
        source.reduce(to)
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
