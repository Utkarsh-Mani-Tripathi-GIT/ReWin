//! ReWin: an open-source Windows customization orchestrator.
//!
//! `catalog` describes, `planner` proposes, the user confirms in `app`, and `executor` acts
//! through `winget`. See `AGENTS.md` for the safety rules behind this split.

#[cfg(not(windows))]
compile_error!("ReWin runs on Windows only.");

pub mod app;
pub mod catalog;
pub mod executor;
pub mod history;
pub mod planner;
pub mod platform;
pub mod profile;
pub mod winget;
