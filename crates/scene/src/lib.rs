// SPDX-License-Identifier: MIT
//! Fettle scene model, command system with undo/redo, `.fettle` project
//! format, and the `fettle run` script runner. Core crate: no UI deps.

pub mod command;
pub mod engine;
pub mod model;
pub mod project;
pub mod script;
