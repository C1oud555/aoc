//! Where puzzle inputs live and how they are loaded.
//!
//! Inputs are personal, so they are never fetched or committed: download them
//! from the puzzle page and drop them at `input/<year>/<dd>.txt`. The example
//! input lives in the day file itself (the `example:` field of `aoc::day!`),
//! so it is shared by `cargo test` and `aoc <year> <day> -e`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::registry::DaySpec;

/// Input text, verbatim (no newline fiddling: `str::lines` handles both).
pub struct Source {
    pub text: String,
}

/// Crate root, embedded at compile time so `cargo run` works from anywhere.
pub fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn input_path(year: u16, day: u8) -> PathBuf {
    crate_root()
        .join("input")
        .join(year.to_string())
        .join(format!("{day:02}.txt"))
}

/// Loads the real input, or the registered example when `want_example`.
pub fn load(spec: &DaySpec, want_example: bool) -> Result<Source, String> {
    if want_example {
        return match spec.example {
            Some(example) if !example.is_empty() => Ok(Source {
                text: example.to_string(),
            }),
            Some(_) => Err(format!(
                "{} has no example yet (paste one into the `example:` field of `aoc::day!`)",
                spec.label()
            )),
            None => Err(format!(
                "{} is not registered with an example",
                spec.label()
            )),
        };
    }

    let path = input_path(spec.year, spec.day);
    match fs::read_to_string(&path) {
        Ok(text) if !text.trim().is_empty() => Ok(Source { text }),
        Ok(_) => Err(format!("{} is empty", display_path(&path))),
        Err(_) => Err(format!(
            "no {} - download your input from the puzzle page",
            display_path(&path)
        )),
    }
}

/// Path relative to the crate root when possible, for shorter messages.
pub fn display_path(path: &Path) -> String {
    path.strip_prefix(crate_root())
        .unwrap_or(path)
        .display()
        .to_string()
}
