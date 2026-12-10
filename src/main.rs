//! Command line entry point: parse a selection, run it, report it.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use aoc::input;
use aoc::registry::DaySpec;
use aoc::runner::{self, Options};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("try `aoc help`");
            ExitCode::FAILURE
        }
    }
}

/// Flags, separated from positional words so commands stay simple.
#[derive(Default)]
struct Flags {
    example: bool,
    jobs: Option<usize>,
    iters: Option<usize>,
    help: bool,
}

fn dispatch(args: &[String]) -> Result<(), String> {
    let (words, flags) = parse_args(args)?;
    let days = aoc::days();

    if flags.help {
        print_help();
        return Ok(());
    }

    match words.first().map(String::as_str) {
        None => today(days, flags),
        Some("help" | "h" | "-h" | "--help") => {
            print_help();
            Ok(())
        }
        Some("list" | "ls") => {
            list(days);
            Ok(())
        }
        Some("all") => {
            if days.is_empty() {
                println!("no puzzles registered yet: `aoc new 2024 1` creates one");
                return Ok(());
            }
            run_selection(days.to_vec(), flags)
        }
        Some("bench") => bench(days, &words[1..], flags),
        Some("new") => new_day(&words[1..]),
        Some(_) => run_selection(select(days, &words)?, flags),
    }
}

fn run_selection(selected: Vec<DaySpec>, flags: Flags) -> Result<(), String> {
    if selected.is_empty() {
        return Err("nothing selected".to_string());
    }
    let options = Options {
        example: flags.example,
        jobs: flags.jobs,
    };
    let results = runner::run(&selected, options);
    runner::report(&results, options);
    Ok(())
}

fn bench(days: &[DaySpec], words: &[String], flags: Flags) -> Result<(), String> {
    if days.is_empty() {
        println!("no puzzles registered yet: `aoc new 2024 1` creates one");
        return Ok(());
    }
    let selected = if words.is_empty() {
        days.to_vec()
    } else {
        select(days, words)?
    };
    if cfg!(debug_assertions) {
        eprintln!("note: debug build, timings are not representative of `cargo solve`");
    }
    let options = Options {
        example: flags.example,
        jobs: None,
    };
    let rows = runner::bench(&selected, options, flags.iters.unwrap_or(10));
    runner::report_bench(&rows, options);
    Ok(())
}

fn list(days: &[DaySpec]) {
    if days.is_empty() {
        return println!("no puzzles registered yet: `aoc new 2024 1` creates one");
    }

    println!(
        "{:<6} {:<4} {:<7} {:<7} {:<8} input",
        "year", "day", "part1", "part2", "example"
    );
    let mut parts = 0;
    for spec in days {
        let example = spec.example.is_some_and(|text| !text.is_empty());
        let has_input = input::input_path(spec.year, spec.day).exists();
        parts += usize::from(spec.part1.is_some()) + usize::from(spec.part2.is_some());
        println!(
            "{:<6} {:<4} {:<7} {:<7} {:<8} {}",
            spec.year,
            format!("{:02}", spec.day),
            yes_no(spec.part1.is_some()),
            yes_no(spec.part2.is_some()),
            yes_no(example),
            yes_no(has_input)
        );
    }
    println!();
    println!("{} · {} implemented", days.len(), parts);
}

fn today(days: &[DaySpec], flags: Flags) -> Result<(), String> {
    if days.is_empty() {
        println!("no puzzles registered yet: `aoc new 2024 1` creates one");
        return Ok(());
    }

    let (year, month, day) = aoc_today();
    if month != 12 || !(1..=25).contains(&day) {
        println!("today is not an Advent of Code day ({year}-{month:02}-{day:02})");
        println!("`aoc <year> <day>` runs a specific puzzle, `aoc list` shows what exists");
        return Ok(());
    }

    match days
        .iter()
        .find(|spec| i64::from(spec.year) == year && u32::from(spec.day) == day)
    {
        Some(spec) => run_selection(vec![*spec], flags),
        None => {
            println!("no puzzle registered for {year} day {day} yet");
            println!("`aoc new {year} {day}` scaffolds it, `aoc list` shows what exists");
            Ok(())
        }
    }
}

fn new_day(words: &[String]) -> Result<(), String> {
    let (year, selected_days) = selectors(words)?;
    let year = year.ok_or("`aoc new` needs a year, e.g. `aoc new 2024 5`")?;
    let day = match selected_days.as_slice() {
        [day] => *day,
        [] => return Err("`aoc new` needs a day, e.g. `aoc new 2024 5`".to_string()),
        _ => return Err("`aoc new` takes exactly one day".to_string()),
    };

    let root = input::crate_root();
    let directory = root.join("src").join(format!("y{year}"));
    let file = directory.join(format!("d{day:02}.rs"));
    if file.exists() {
        return Err(format!("{} already exists", relative(&file)));
    }

    fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", relative(&directory)))?;
    fs::write(&file, template(year, day))
        .map_err(|error| format!("cannot write {}: {error}", relative(&file)))?;

    declare(&directory.join("mod.rs"), &[format!("pub mod d{day:02};")])?;
    declare(
        &root.join("src").join("years.rs"),
        &[
            format!("#[path = \"y{year}/mod.rs\"]"),
            format!("pub mod y{year};"),
        ],
    )?;

    println!("created {}", relative(&file));
    println!("next: paste the example into `aoc::day!`, solve, then `cargo aoc {year} {day} -e`");
    Ok(())
}

/// Adds `block` to a module file, keeping `pub mod` entries sorted.
fn declare(path: &Path, block: &[String]) -> Result<(), String> {
    let existing = fs::read_to_string(path).unwrap_or_default();
    if block
        .iter()
        .all(|wanted| existing.lines().any(|line| line.trim() == wanted))
    {
        return Ok(());
    }

    let anchor = block
        .iter()
        .find(|line| line.starts_with("pub mod "))
        .cloned()
        .unwrap_or_default();

    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();

    // Insert before the first entry that sorts after ours. An entry starts at
    // its attribute line (`#[path = ...]`), not at the `pub mod` line itself.
    let mut position = lines
        .iter()
        .position(|line| line.starts_with("pub mod ") && line.as_str() > anchor.as_str())
        .unwrap_or(lines.len());
    while position > 0 && lines[position - 1].trim_start().starts_with("#[") {
        position -= 1;
    }

    let mut block: Vec<String> = block.to_vec();
    if position > 0 && lines[position - 1].trim().is_empty() {
        // The file separates entries with blank lines; keep doing that.
        block.push(String::new());
    }
    lines.splice(position..position, block);

    let mut text = lines.join("\n");
    text.push('\n');
    fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", relative(path)))
}

fn template(year: u16, day: u8) -> String {
    const TEMPLATE: &str = r#"//! https://adventofcode.com/{year}/day/{day}

// use crate::prelude::*; 

pub fn part1(input: &str) -> String {
    todo!("part 1")
}

pub fn part2(input: &str) -> String {
    todo!("part 2")
}

aoc::day! {
    example: "",
    part1 => "",
    part2 => "",
}
"#;
    TEMPLATE
        .replace("{year}", &year.to_string())
        .replace("{day}", &day.to_string())
}

/// Turns `["2024", "1", "2"]` into `(Some(2024), [1, 2])`.
fn selectors(words: &[String]) -> Result<(Option<u16>, Vec<u8>), String> {
    let mut year = None;
    let mut days = Vec::new();

    for word in words {
        let number: u32 = word
            .parse()
            .map_err(|_| format!("`{word}` is not a year or a day number"))?;
        if (2015..=9999).contains(&number) {
            if year.replace(number as u16).is_some() {
                return Err("only one year at a time".to_string());
            }
        } else if (1..=25).contains(&number) {
            days.push(number as u8);
        } else {
            return Err(format!(
                "`{number}` is neither a year (2015+) nor a day (1-25)"
            ));
        }
    }

    Ok((year, days))
}

fn select(days: &[DaySpec], words: &[String]) -> Result<Vec<DaySpec>, String> {
    let (year, wanted) = selectors(words)?;
    let selected: Vec<DaySpec> = days
        .iter()
        .copied()
        .filter(|spec| {
            year.is_none_or(|year| year == spec.year)
                && (wanted.is_empty() || wanted.contains(&spec.day))
        })
        .collect();

    if selected.is_empty() {
        Err(format!(
            "no registered puzzle matches `{}` - try `aoc list`",
            words.join(" ")
        ))
    } else {
        Ok(selected)
    }
}

fn parse_args(args: &[String]) -> Result<(Vec<String>, Flags), String> {
    let mut words = Vec::new();
    let mut flags = Flags::default();
    let mut index = 0;

    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "-e" | "--example" => flags.example = true,
            "-h" | "--help" => flags.help = true,
            "-j" | "--jobs" => {
                flags.jobs = Some(number_after(args, &mut index, argument)?);
            }
            "-n" | "--iters" => {
                flags.iters = Some(number_after(args, &mut index, argument)?);
            }
            _ if argument.starts_with("--jobs=") => {
                flags.jobs = Some(parse_number(&argument["--jobs=".len()..], "--jobs")?);
            }
            _ if argument.starts_with("--iters=") => {
                flags.iters = Some(parse_number(&argument["--iters=".len()..], "--iters")?);
            }
            _ if argument.starts_with('-') => {
                return Err(format!("unknown flag `{argument}`"));
            }
            _ => words.push(args[index].clone()),
        }
        index += 1;
    }

    Ok((words, flags))
}

fn number_after(args: &[String], index: &mut usize, flag: &str) -> Result<usize, String> {
    *index += 1;
    let value = args
        .get(*index)
        .ok_or_else(|| format!("`{flag}` needs a value"))?;
    parse_number(value, flag)
}

fn parse_number(value: &str, flag: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("`{flag}` expects a number, got `{value}`"))
}

fn relative(path: &Path) -> String {
    path.strip_prefix(input::crate_root())
        .unwrap_or(path)
        .display()
        .to_string()
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// `%Y-%m-%d` of *the puzzle calendar*: AoC unlocks at 00:00 EST (UTC-5).
fn aoc_today() -> (i64, u32, u32) {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64);
    civil_from_days((seconds - 5 * 3600).div_euclid(86_400))
}

/// Days since 1970-01-01 to `(year, month, day)`, after Howard Hinnant.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if month <= 2 { year + 1 } else { year },
        month as u32,
        day as u32,
    )
}

fn print_help() {
    println!(
        "\
Advent of Code runner

USAGE:
  aoc                       run today's puzzle (December, EST calendar)
  aoc <year>                run every registered day of <year>
  aoc <year> <day>...       run specific days of <year>
  aoc <day>...              run that day across all years
  aoc all                   run every registered day
  aoc list                  show what is registered
  aoc bench [year] [day]    time a day (or a year / everything)
  aoc new <year> <day>      scaffold src/y<year>/d<day>.rs
  aoc help                  this text

FLAGS:
  -e, --example             use the example input instead of input/<year>/<dd>.txt
  -j, --jobs <n>            worker threads for multi-day runs
  -n, --iters <n>           iterations for `bench` (default 10)

Inputs are personal: download them from the puzzle page into
input/<year>/<dd>.txt (git-ignored). Nothing here fetches them for you."
    );
}
