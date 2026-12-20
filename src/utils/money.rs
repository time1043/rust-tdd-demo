#![allow(dead_code)]

mod any_money;
mod base;
mod dollar;
mod franc;

#[cfg(test)]
mod tests;

pub use any_money::AnyMoney;
pub use base::Money;
#[allow(unused_imports)]
pub use dollar::{Dollar, dollar};
#[allow(unused_imports)]
pub use franc::{Franc, franc};
