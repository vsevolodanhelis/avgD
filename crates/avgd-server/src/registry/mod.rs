//! PEP registry module: SQLite persistence (`db`), sync engine + scheduler (`sync`),
//! offline NACP XML snapshot importer (`snapshot`).

pub mod db;
pub mod snapshot;
pub mod sync;
pub mod titles;

#[cfg(test)]
mod tests;
