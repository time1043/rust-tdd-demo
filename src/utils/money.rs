#![allow(dead_code)]

// Dollar
// ::new()
// .times()
// .amount

mod base;
mod dollar;
mod franc;

#[cfg(test)]
mod tests;

pub use base::Money;
#[allow(unused_imports)]
pub use dollar::dollar;
#[allow(unused_imports)]
pub use franc::franc;
