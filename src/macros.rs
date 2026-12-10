//! The `aoc::day!` macro, plus its (hidden) helpers.
//!
//! One invocation per day file does three things:
//!
//! 1. publishes `EXAMPLE`,
//! 2. registers `part1` / `part2` into `registry::REGISTRATIONS` at link time,
//! 3. generates `#[test]`s that check those functions against the example.
//!
//! Year and day are *not* written by hand: the registration records
//! `module_path!()`, so `src/y2024/d05.rs` becomes `(2024, 5)` automatically.

/// Registers the current file as a puzzle day.
///
/// ```ignore
/// aoc::day! {
///     example: "3   4\n4   3",
///     part1 => 11,
///     part2 => 31,
/// }
/// ```
///
/// * `example` is required: it is both the `-e` input and the input the
///   generated tests run on. Use `indoc!` for multi-line examples.
/// * `part1` / `part2` are optional; a missing part shows up as
///   "not implemented" in `aoc list` and the runner.
/// * An empty expected answer (`part1 => ""`) registers the part but skips the
///   assertion, which is what `aoc new` scaffolds.
#[macro_export]
macro_rules! day {
    {
        example: $example:expr,
        part1 => $answer1:expr,
        part2 => $answer2:expr
        $(,)?
    } => {
        pub const EXAMPLE: &str = $example;

        $crate::__aoc_register!(
            ::core::option::Option::Some(EXAMPLE),
            ::core::option::Option::Some(part1 as fn(&str) -> ::std::string::String),
            ::core::option::Option::Some(part2 as fn(&str) -> ::std::string::String),
        );

        $crate::__aoc_example_test!(example_part1, part1, $answer1);
        $crate::__aoc_example_test!(example_part2, part2, $answer2);
    };
    {
        example: $example:expr,
        part1 => $answer1:expr
        $(,)?
    } => {
        pub const EXAMPLE: &str = $example;

        $crate::__aoc_register!(
            ::core::option::Option::Some(EXAMPLE),
            ::core::option::Option::Some(part1 as fn(&str) -> ::std::string::String),
            ::core::option::Option::None,
        );

        $crate::__aoc_example_test!(example_part1, part1, $answer1);
    };
}

/// Emits the linker-registered entry. Hidden implementation detail.
#[doc(hidden)]
#[macro_export]
macro_rules! __aoc_register {
    ($example:expr, $part1:expr, $part2:expr $(,)?) => {
        #[linkme::distributed_slice($crate::registry::REGISTRATIONS)]
        static __AOC_REGISTRATION: $crate::registry::Registration =
            $crate::registry::Registration {
                module: module_path!(),
                example: $example,
                part1: $part1,
                part2: $part2,
            };
    };
}

/// Generates one example test. Hidden implementation detail.
#[doc(hidden)]
#[macro_export]
macro_rules! __aoc_example_test {
    ($name:ident, $part:ident, $answer:expr $(,)?) => {
        #[test]
        fn $name() {
            let expected = ::std::string::ToString::to_string(&$answer);
            if expected.is_empty() {
                // No expected answer yet (scaffolded day): nothing to assert.
                return;
            }
            ::core::assert_eq!(
                $part(EXAMPLE),
                expected,
                "answer disagrees with the example"
            );
        }
    };
}
