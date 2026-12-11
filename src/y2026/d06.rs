//! https://adventofcode.com/2026/day/6
use std::collections::{HashMap, HashSet, VecDeque};

use winnow::{ModalResult, Parser, ascii::dec_uint, combinator::separated};

struct Line {
    from: usize,
    to: Vec<usize>,
}

fn parse_line(s: &mut &str) -> ModalResult<Line> {
    (dec_uint, '-', separated(1.., dec_uint::<_, usize, _>, ','))
        .map(|(from, _, to)| Line { from, to })
        .parse_next(s)
}

struct Graph(HashMap<usize, HashSet<usize>>);

impl Graph {
    fn new() -> Self {
        Self(HashMap::new())
    }

    fn insert(&mut self, from: usize, to: usize) {
        self.0.entry(from).or_insert(HashSet::new()).insert(to);
        self.0.entry(to).or_insert(HashSet::new()).insert(from);
    }

    fn distances_from(&self, start: usize) -> HashMap<usize, usize> {
        let mut dist = HashMap::new();
        let mut q = VecDeque::new();

        dist.insert(start, 0);
        q.push_back(start);

        while let Some(x) = q.pop_front() {
            let d = dist[&x];

            if let Some(neighbors) = self.0.get(&x) {
                for &ne in neighbors {
                    if !dist.contains_key(&ne) {
                        dist.insert(ne, d + 1);
                        q.push_back(ne);
                    }
                }
            }
        }

        dist
    }
}

fn build_graph(lines: &[Line]) -> Graph {
    let mut graph = Graph::new();

    for line in lines {
        for t in &line.to {
            graph.insert(line.from, *t);
        }
    }

    graph
}

fn build_grid(input: &str) -> Vec<Vec<usize>> {
    let lines = input
        .lines()
        .map(|line| parse_line.parse(line))
        .collect::<Result<Vec<_>, _>>()
        .expect("Not valid input");
    let graph = build_graph(&lines);

    let k = graph.0.len().isqrt();

    let corners: Vec<usize> = graph
        .0
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect();
    let corner_a = corners[0];
    let from_corner_a = graph.distances_from(corner_a);
    let mut corner_b = 0;
    for corner in corners {
        if from_corner_a[&corner] == k - 1 && corner != corner_a {
            corner_b = corner;
            break;
        }
    }
    let from_corner_b = graph.distances_from(corner_b);
    let mut grid = vec![vec![0usize; k]; k];
    grid[0][0] = corner_a;
    grid[0][k - 1] = corner_b;

    for (node, _) in graph.0 {
        let dist_a = from_corner_a[&node];
        let dist_b = from_corner_b[&node];
        let x_coord = (dist_a + dist_b + 1 - k) / 2;
        let y_coord = (dist_a + k - dist_b - 1) / 2;
        grid[x_coord][y_coord] = node;
    }

    grid
}

pub fn part1(input: &str) -> String {
    let grid = build_grid(input);
    let k = grid.len();
    grid[(k - 1) / 2][(k - 1) / 2].to_string()
}

pub fn part2(input: &str) -> String {
    let target = if cfg!(test) { 7 } else { 2026 };

    let grid = build_grid(input);
    let k = grid.len();

    let (nx1, ny1) = if cfg!(test) { (11, 20) } else { (47, 30) };
    let (nx2, ny2) = if cfg!(test) { (10, 22) } else { (29, 59) };
    let (nx3, ny3) = if cfg!(test) { (12, 20) } else { (56, 35) };

    let mut origin1 = (0, 0);
    let mut origin2 = (0, 0);
    let mut origin3 = (0, 0);

    let mut origintarget = (0, 0);

    for x in 0..k {
        for y in 0..k {
            if grid[x][y] == 1 {
                origin1 = (x as i32, y as i32)
            }
            if grid[x][y] == 2 {
                origin2 = (x as i32, y as i32)
            }
            if grid[x][y] == 3 {
                origin3 = (x as i32, y as i32)
            }
            if grid[x][y] == target {
                origintarget = (x as i32, y as i32)
            }
        }
    }
    let (x1, y1) = origin1;
    let (x2, y2) = origin2;
    let (x3, y3) = origin3;
    let (xtarget, ytarget) = origintarget;

    let a = ((y2 - y1) * (nx2 - nx3) - (y2 - y3) * (nx2 - nx1))
        / ((x2 - x3) * (y2 - y1) - (x2 - x1) * (y2 - y3));
    let c = (nx1 - a * x1 - nx2 + a * x2) / (y1 - y2);
    let e = nx1 - a * x1 - c * y1;
    let b = ((y2 - y1) * (ny2 - ny3) - (y2 - y3) * (ny2 - ny1))
        / ((x2 - x3) * (y2 - y1) - (x2 - x1) * (y2 - y3));
    let d = (ny1 - b * x1 - ny2 + b * x2) / (y1 - y2);
    let f = ny1 - b * x1 - d * y1;

    let ret_x = (a * xtarget) + (c * ytarget) + e;
    let ret_y = (b * xtarget) + (d * ytarget) + f;

    format!("{},{}", ret_x, ret_y)
}

aoc::day! {
    example: indoc::indoc! {"
         7-8
         6-9,8
         1-4,6
         5-7,6,2
         9-2,4
         3-1
         8-3
    "},
    part1 => "6",
    part2 => "12,22",
}
