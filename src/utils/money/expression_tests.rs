use super::*;

#[test]
fn test_simple_addition() {
    let five = dollar(5);
    let sum = five.plus(&five);

    let bank = Bank::new();
    let reduced = bank.reduce(&sum, "USD");
    assert_eq!(dollar(10), reduced);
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
    assert_eq!(dollar(7), reduced);
}

#[test]
fn test_reduce_money() {
    let bank = Bank::new();
    let reduced = bank.reduce(&dollar(1), "USD");
    assert_eq!(dollar(1), reduced);
}
