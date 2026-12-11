//! https://adventofcode.com/2026/day/7

use std::collections::HashMap;

use winnow::{
    ModalResult, Parser,
    ascii::{alpha1, dec_int, dec_uint},
    combinator::{alt, opt},
    token::one_of,
};

enum Relations<'i> {
    // x, y
    At(isize, isize),
    // from_id,  dx, dy
    From(&'i str, isize, isize),
    // from_id0,  from_id1
    Between(&'i str, &'i str),
}

// for +0 / -0
fn signed_dec(input: &mut &str) -> ModalResult<isize> {
    let sign = opt(one_of(('+', '-'))).parse_next(input)?;
    let num: u64 = dec_uint.parse_next(input)?;
    let num = num as isize;
    match sign {
        Some('-') => Ok(-num),
        _ => Ok(num),
    }
}

fn parse_command<'i>(s: &mut &'i str) -> ModalResult<(&'i str, Relations<'i>)> {
    alt((
        (alpha1, " is at ", dec_int, ',', dec_int)
            .map(|(id, _, x, _, y)| (id, Relations::At(x, y))),
        (alpha1, " is between ", alpha1, " and ", alpha1)
            .map(|(id, _, from_id0, _, from_id1)| (id, Relations::Between(from_id0, from_id1))),
        (
            alpha1, " is ", signed_dec, ',', signed_dec, " from ", alpha1,
        )
            .map(|(id, _, dx, _, dy, _, from_id)| (id, Relations::From(from_id, dx, dy))),
    ))
    .parse_next(s)
}

fn parse_input(input: &str) -> HashMap<&str, Relations<'_>> {
    input
        .lines()
        .map(|line| parse_command.parse(line))
        .collect::<Result<HashMap<_, _>, _>>()
        .expect("Not right input")
}

fn get_coord(id: &str, commands: &HashMap<&str, Relations>) -> (isize, isize) {
    let rel = commands.get(id);
    if let Some(rel) = rel {
        match rel {
            Relations::At(x, y) => (*x, *y),
            Relations::From(fid, dx, dy) => {
                let (fx, fy) = get_coord(fid, commands);
                (fx + dx, fy + dy)
            }
            Relations::Between(fid0, fid1) => {
                let (fx0, fy0) = get_coord(fid0, commands);
                let (fx1, fy1) = get_coord(fid1, commands);
                ((fx0 + fx1) / 2, (fy0 + fy1) / 2)
            }
        }
    } else {
        let (id_target, rel) = commands
            .iter()
            .find(|(_, v)| match v {
                Relations::From(id_from, dx, dy) if *id_from == id => true,
                Relations::Between(fid0, fid1) if *fid0 == id => true,
                Relations::Between(fid0, fid1) if *fid1 == id => true,
                _ => false,
            })
            .expect("Not inv from for");

        let (tx, ty) = get_coord(id_target, commands);
        match rel {
            Relations::From(_, dx, dy) => (tx - dx, ty - dy),
            Relations::Between(fid0, fid1) => {
                let (ox, oy) = if *fid0 == id {
                    get_coord(fid1, commands)
                } else {
                    get_coord(fid0, commands)
                };
                (2 * tx - ox, 2 * ty - oy)
            }
            _ => {
                panic!("No back trace");
            }
        }
    }
}

pub fn part1(input: &str) -> String {
    let target = "SHOVEL";
    let commands = parse_input(input);

    let (x, y) = get_coord(target, &commands);
    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    let target = "X";
    let commands = parse_input(input);

    let (x, y) = get_coord(target, &commands);
    format!("{x},{y}")
}

aoc::day! {
    example: indoc::indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "},
    part1 => "10185,13797",
    part2 => "",
}
