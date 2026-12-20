//! Rules of the personnel system that need no I/O.

mod permission;
mod thai_date;

pub use permission::Permission;
pub use thai_date::{format_thai_date, thai_time};
