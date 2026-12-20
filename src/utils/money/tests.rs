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
        five.times(2)  // Money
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
