//! Jink's routing engine: pure logic, no Tauri and no OS calls.

pub mod catalog;
pub mod matcher;
pub mod model;
pub mod router;
pub mod store;

pub use model::*;
pub use router::{Explanation, Router, RuleTrace};
pub use store::{Store, StoreError};
