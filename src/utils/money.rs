#![allow(dead_code)]

// Dollar
// ::new()
// .times()
// .amount

mod base;

// Expression
// Bank

mod expression;

#[cfg(test)]
mod base_tests;
#[cfg(test)]
mod expression_tests;

#[allow(unused_imports)]
pub use base::{Money, dollar, franc};
#[allow(unused_imports)]
pub use expression::{Bank, Expression, Sum};
