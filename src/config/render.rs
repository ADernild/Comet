use std::{collections::HashMap, sync::LazyLock};

use anyhow::{Result, bail};
use regex::{Captures, Regex};

use super::schema::Config;

/// Matches `{placeholder}` in the output template.
static PLACEHOLDER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([^}]+)\}").unwrap());

impl Config {
    /// Render the commit message by substituting field values into the template.
    ///
    /// Optional fields that are emtpy are removed (along with empty parantheses, etc.).
    /// Required fields that are empty produce an error.
    pub fn render(&self, values: &HashMap<String, String>) -> Result<String> {
        let missing: Vec<&str> = self
            .fields
            .iter()
            .filter(|f| f.required && values.get(&f.id).is_none_or(|v| v.is_empty()))
            .map(|f| f.id.as_str())
            .collect();
        if !missing.is_empty() {
            bail!("Required fields cannot be empty: {}", missing.join(", "));
        }

        let output = PLACEHOLDER_RE.replace_all(&self.output.template, |caps: &Captures| {
            match values.get(&caps[1]) {
                Some(v) if !v.is_empty() => v.clone(),
                _ => String::new(),
            }
        });

        Ok(Self::clean_output(&output))
    }

    fn clean_output(text: &str) -> String {
        let mut result = text.to_string();

        result = result.replace("()", "");

        result = result
            .lines()
            .filter(|line| !line.trim().is_empty() || line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        while result.contains("\n\n\n") {
            result = result.replace("\n\n\n", "\n\n")
        }
        result = result.trim().to_string();
        result
    }
}
