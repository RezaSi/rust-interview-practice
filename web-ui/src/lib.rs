//! The web UI: browse the challenges, edit a solution, run its tests, practice
//! interviews with optional AI feedback, and follow the scoreboards, all on
//! your own machine.

pub mod ai;
mod api;
pub mod catalog;
mod pages;
pub mod progress;
pub mod runner;
mod web;

pub use web::{AppState, CONTENT_SECURITY_POLICY, MAX_CODE_BYTES, app};
