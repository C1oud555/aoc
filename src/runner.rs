//! Running puzzles: input loading, timing, parallelism and reporting.

use std::io::IsTerminal;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::input;
use crate::registry::DaySpec;

/// How to run the selected days.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub example: bool,
    /// Worker threads for multi-day runs; `None` means one per CPU.
    pub jobs: Option<usize>,
}

/// Outcome of one part.
#[derive(Debug)]
pub enum PartState {
    Answer(String),
    /// No function registered for this part.
    NotRegistered,
    /// The function panicked with `todo!()` / `unimplemented!()`.
    Unimplemented,
    Panicked(String),
}

pub struct PartResult {
    pub part: u8,
    pub state: PartState,
    pub elapsed: Duration,
}

pub struct DayResult {
    pub spec: DaySpec,
    pub parts: Vec<PartResult>,
    /// Set when no usable input was found; `parts` is then empty.
    pub skipped: Option<String>,
}

/// Runs one day, catching panics so a half-solved day cannot abort the batch.
pub fn run_day(spec: &DaySpec, options: Options) -> DayResult {
    let source = match input::load(spec, options.example) {
        Ok(source) => source,
        Err(reason) => {
            return DayResult {
                spec: *spec,
                parts: Vec::new(),
                skipped: Some(reason),
            };
        }
    };

    let mut parts = Vec::with_capacity(2);
    for part in [1u8, 2] {
        let Some(function) = spec.part(part) else {
            parts.push(PartResult {
                part,
                state: PartState::NotRegistered,
                elapsed: Duration::ZERO,
            });
            continue;
        };

        let start = Instant::now();
        let outcome = catch_unwind(AssertUnwindSafe(|| function(&source.text)));
        let elapsed = start.elapsed();

        let state = match outcome {
            Ok(answer) => PartState::Answer(answer),
            Err(payload) => {
                let message = panic_message(payload.as_ref());
                if message.starts_with("not yet implemented")
                    || message.starts_with("unimplemented")
                {
                    PartState::Unimplemented
                } else {
                    PartState::Panicked(message)
                }
            }
        };

        parts.push(PartResult {
            part,
            state,
            elapsed,
        });
    }

    DayResult {
        spec: *spec,
        parts,
        skipped: None,
    }
}

/// Runs every spec, in parallel when more than one day is selected.
///
/// Results come back in the same order as `specs`, so output is deterministic.
pub fn run(specs: &[DaySpec], options: Options) -> Vec<DayResult> {
    let jobs = options
        .jobs
        .unwrap_or_else(default_jobs)
        .clamp(1, specs.len().max(1));

    if jobs <= 1 || specs.len() <= 1 {
        return specs.iter().map(|spec| run_day(spec, options)).collect();
    }

    let next = AtomicUsize::new(0);
    let mut results: Vec<Option<DayResult>> = (0..specs.len()).map(|_| None).collect();

    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..jobs)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= specs.len() {
                            break;
                        }
                        local.push((index, run_day(&specs[index], options)));
                    }
                    local
                })
            })
            .collect();

        for handle in handles {
            match handle.join() {
                Ok(local) => {
                    for (index, result) in local {
                        results[index] = Some(result);
                    }
                }
                Err(_) => panic!("a worker thread panicked outside of a puzzle"),
            }
        }
    });

    results.into_iter().flatten().collect()
}

/// Prints one row per part plus a summary line.
pub fn report(results: &[DayResult], options: Options) {
    let mut total = Duration::ZERO;
    let mut days = 0usize;
    let mut solved = 0usize;
    let mut skipped = 0usize;

    for result in results {
        if let Some(reason) = &result.skipped {
            skipped += 1;
            println!("{:<8} {}", dim(&result.spec.label()), yellow(reason));
            continue;
        }

        days += 1;
        for (position, part) in result.parts.iter().enumerate() {
            let head = if position == 0 {
                result.spec.label()
            } else {
                String::new()
            };
            total += part.elapsed;

            let (text, style) = match &part.state {
                PartState::Answer(answer) => {
                    solved += 1;
                    (answer.clone(), Style::Plain)
                }
                PartState::NotRegistered => ("(not registered)".to_string(), Style::Muted),
                PartState::Unimplemented => ("(unimplemented)".to_string(), Style::Muted),
                PartState::Panicked(message) => (format!("panicked: {message}"), Style::Alert),
            };

            let cell = format!("{text:<24}");
            let cell = match style {
                Style::Plain => cell,
                Style::Muted => dim(&cell),
                Style::Alert => red(&cell),
            };
            println!(
                "{:<8} {:<6} {} {:>9}",
                head,
                format!("part{}", part.part),
                cell,
                format_duration(part.elapsed)
            );
        }
    }

    let mut summary = format!(
        "{} · {} · {}",
        plural(days, "day"),
        plural(solved, "part"),
        format_duration(total)
    );
    if options.example {
        summary.push_str(" · example inputs");
    }
    if skipped > 0 {
        summary.push_str(&format!(" · {} skipped", skipped));
    }
    println!();
    println!("{}", dim(&summary));
}

/// One benchmark row.
pub enum BenchRow {
    Timed {
        spec: DaySpec,
        part: u8,
        iters: usize,
        min: Duration,
        mean: Duration,
    },
    Skipped {
        spec: DaySpec,
        reason: String,
    },
}

/// Times each registered part `iters` times on the chosen input.
pub fn bench(specs: &[DaySpec], options: Options, iters: usize) -> Vec<BenchRow> {
    let iters = iters.max(1);
    let mut rows = Vec::new();

    for spec in specs {
        let source = match input::load(spec, options.example) {
            Ok(source) => source,
            Err(reason) => {
                rows.push(BenchRow::Skipped {
                    spec: *spec,
                    reason,
                });
                continue;
            }
        };

        for part in spec.parts() {
            let function = spec
                .part(part)
                .expect("parts() only yields registered parts");
            let mut min = Duration::MAX;
            let mut total = Duration::ZERO;
            let mut failure = None;

            for _ in 0..iters {
                let start = Instant::now();
                let outcome = catch_unwind(AssertUnwindSafe(|| {
                    function(std::hint::black_box(&source.text))
                }));
                let elapsed = start.elapsed();
                if let Err(payload) = outcome {
                    failure = Some(panic_message(payload.as_ref()));
                    break;
                }
                min = min.min(elapsed);
                total += elapsed;
            }

            match failure {
                Some(reason) => rows.push(BenchRow::Skipped {
                    spec: *spec,
                    reason: format!("part{part} panicked: {reason}"),
                }),
                None => rows.push(BenchRow::Timed {
                    spec: *spec,
                    part,
                    iters,
                    min,
                    mean: total / iters as u32,
                }),
            }
        }
    }

    rows
}

pub fn report_bench(rows: &[BenchRow], options: Options) {
    for row in rows {
        match row {
            BenchRow::Timed {
                spec,
                part,
                iters,
                min,
                mean,
            } => println!(
                "{:<8} {:<6} min {:>9}  mean {:>9}  ({iters} iters)",
                spec.label(),
                format!("part{part}"),
                format_duration(*min),
                format_duration(*mean)
            ),
            BenchRow::Skipped { spec, reason } => {
                println!("{:<8} {}", dim(&spec.label()), yellow(reason));
            }
        }
    }
    if options.example {
        println!("{}", dim("(example inputs)"));
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "panic without a string payload".to_string()
    }
}

fn default_jobs() -> usize {
    std::thread::available_parallelism().map_or(1, |threads| threads.get())
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{count} {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// Human-readable duration: `12.3µs`, `4.56ms`, `1.23s`.
pub fn format_duration(duration: Duration) -> String {
    let micros = duration.as_secs_f64() * 1e6;
    if micros < 1.0 {
        format!("{}ns", duration.as_nanos())
    } else if micros < 1_000.0 {
        format!("{micros:.1}µs")
    } else if micros < 1_000_000.0 {
        format!("{:.2}ms", micros / 1_000.0)
    } else {
        format!("{:.2}s", micros / 1_000_000.0)
    }
}

#[derive(Clone, Copy)]
enum Style {
    Plain,
    Muted,
    Alert,
}

const RESET: &str = "\x1b[0m";

fn colors_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED
        .get_or_init(|| std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal())
}

fn paint(text: &str, code: &str) -> String {
    if colors_enabled() {
        format!("\x1b[{code}m{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn dim(text: &str) -> String {
    paint(text, "2")
}

fn yellow(text: &str) -> String {
    paint(text, "33")
}

fn red(text: &str) -> String {
    paint(text, "31")
}
