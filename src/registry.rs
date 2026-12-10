//! The day registry: linker-merged registrations, sorted for the runner.
//!
//! Each day file contributes a [`Registration`] to [`REGISTRATIONS`] through
//! `aoc::day!`. The linker concatenates them, so there is no central list and
//! no startup code. `module_path!()` is the only thing tying an entry to its
//! year and day, which means the directory layout is the single source of truth.

use std::sync::OnceLock;

/// What a day file registers about itself.
///
/// Constructed by `aoc::day!` in a `static`, hence the plain `fn` pointers.
pub struct Registration {
    /// `module_path!()` of the day file, e.g. `aoc::years::y2024::d05`.
    pub module: &'static str,
    pub example: Option<&'static str>,
    pub part1: Option<fn(&str) -> String>,
    pub part2: Option<fn(&str) -> String>,
}

/// Every registration in the binary, in unspecified order.
#[linkme::distributed_slice]
pub static REGISTRATIONS: [Registration];

/// A registered puzzle with its year and day resolved, sorted for stable output.
#[derive(Clone, Copy)]
pub struct DaySpec {
    pub year: u16,
    pub day: u8,
    pub example: Option<&'static str>,
    pub part1: Option<fn(&str) -> String>,
    pub part2: Option<fn(&str) -> String>,
}

impl DaySpec {
    /// `2024-05`
    pub fn label(&self) -> String {
        format!("{}-{:02}", self.year, self.day)
    }

    /// `Some(f)` when the part is registered.
    pub fn part(&self, part: u8) -> Option<fn(&str) -> String> {
        match part {
            1 => self.part1,
            2 => self.part2,
            _ => None,
        }
    }

    pub fn parts(&self) -> impl Iterator<Item = u8> {
        [1, 2].into_iter().filter(|&part| self.part(part).is_some())
    }
}

/// All registered days, sorted by `(year, day)`.
///
/// Parsing/sorting happens once, on first use.
pub fn days() -> &'static [DaySpec] {
    static DAYS: OnceLock<Vec<DaySpec>> = OnceLock::new();
    DAYS.get_or_init(build)
}

fn build() -> Vec<DaySpec> {
    let mut days: Vec<DaySpec> = REGISTRATIONS.iter().map(DaySpec::from).collect();
    days.sort_by_key(|spec| (spec.year, spec.day));

    for pair in days.windows(2) {
        if (pair[0].year, pair[0].day) == (pair[1].year, pair[1].day) {
            panic!(
                "two files registered as {}: check for a copied `aoc::day!` block",
                pair[0].label()
            );
        }
    }

    days
}

impl From<&Registration> for DaySpec {
    fn from(registration: &Registration) -> Self {
        let (year, day) = parse_module_path(registration.module).unwrap_or_else(|| {
            panic!(
                "cannot read a year/day out of `{}`: day files must live in \
                 `src/y<year>/d<day>.rs` and be declared as modules",
                registration.module
            )
        });
        DaySpec {
            year,
            day,
            example: registration.example,
            part1: registration.part1,
            part2: registration.part2,
        }
    }
}

/// `aoc::years::y2024::d05` -> `(2024, 5)`
fn parse_module_path(module: &str) -> Option<(u16, u8)> {
    let mut segments = module.rsplit("::");
    let day = segments.next()?.strip_prefix('d')?.parse().ok()?;
    let year = segments.next()?.strip_prefix('y')?.parse().ok()?;
    (1..=25).contains(&day).then_some((year, day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_year_and_day_from_module_path() {
        assert_eq!(parse_module_path("aoc::years::y2015::d01"), Some((2015, 1)));
        assert_eq!(parse_module_path("aoc::y2024::d25"), Some((2024, 25)));
        assert_eq!(parse_module_path("aoc::years::y2024::d26"), None);
        assert_eq!(parse_module_path("aoc::years::y2024"), None);
        assert_eq!(parse_module_path("aoc::years::nope::d01"), None);
    }

    #[test]
    fn registry_is_sorted_and_unique() {
        let days = days();
        assert!(
            days.windows(2)
                .all(|pair| (pair[0].year, pair[0].day) < (pair[1].year, pair[1].day)),
            "registry must be sorted and deduplicated"
        );
    }
}
