use std::sync::LazyLock;

use regex::Regex;

mod loader;
mod render;
mod rules;
mod schema;
mod templates;

/// Matches `{placeholder}` in the output template.
static PLACEHOLDER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([^}]+)\}").unwrap());

pub use loader::{load, save};
pub use rules::evaluate_rules;
pub use schema::{Config, Field, FieldType};
pub use templates::Template;

#[cfg(test)]
mod tests;
