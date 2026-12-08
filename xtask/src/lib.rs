#![forbid(unsafe_code)]

mod api;
mod files;
mod graph;
pub mod guide;
pub mod layout;
pub mod manifest;
mod rule;
mod rules;
pub mod scaffold;
mod tree;
mod walk;
pub mod whole;

pub use rule::{Except, Rejection, Rule, Scope};
pub use rules::{MAX_HANDLER_STATEMENTS, MAX_LINES, all as rules, check_file};
pub use tree::{Named, check_files, check_tree};
