//! AvgD core: fetching, parsing, source definitions and extraction engines.
//! No UI or server dependencies live here.

pub mod engine;
pub mod error;
pub mod fetch;
pub mod jsonptr;
pub mod model;
pub mod parse;
pub mod robots;
pub mod sources;
pub mod transforms;
pub mod util;

pub use error::AppError;
pub use model::*;
