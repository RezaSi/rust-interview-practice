//! The web UI: browse the challenges, edit a solution, run its tests, and
//! get optional AI feedback, all on your own machine.

pub mod ai;
pub mod catalog;
pub mod runner;
mod web;

pub use web::{AppState, MAX_CODE_BYTES, app};
