#[cfg(feature = "engine")]
pub mod catalog;
#[cfg(feature = "engine")]
pub mod documents;
mod failure;
#[cfg(feature = "pdf")]
pub mod graphic_representation;
#[cfg(any(feature = "engine", feature = "pdf"))]
mod issuer;
#[cfg(feature = "engine")]
mod json;
#[cfg(feature = "engine")]
pub mod parties;
#[cfg(feature = "engine")]
pub mod payroll;
#[cfg(feature = "engine")]
pub mod signature;
#[cfg(feature = "engine")]
pub mod transmission;
#[cfg(feature = "engine")]
pub mod unique_code;

pub use failure::Failure;
