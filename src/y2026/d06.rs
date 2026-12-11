//! https://adventofcode.com/2026/day/6

use std::collections::VecDeque;

/// 解析输入，返回邻接表和一个上界（最大的 ID + 1）。
fn parse_input(input: &str) -> (Vec<Vec<usize>>, usize) {
    let mut edges = Vec::new();
    let mut max_id = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (a, rest) = line.split_once('-').expect("missing '-'");
        let a: usize = a.trim().parse().unwrap();
        max_id = max_id.max(a);

        for b in rest.split(',') {
            let b = b.trim();
            if b.is_empty() {
                continue;
            }
            let b: usize = b.parse().unwrap();
            max_id = max_id.max(b);
            edges.push((a, b));
        }
    }

    let n = max_id + 1;
    let mut adj = vec![Vec::new(); n];
    for (a, b) in edges {
        adj[a].push(b);
        adj[b].push(a);
    }
    (adj, n)
}

fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let n = adj.len();
    let mut dist = vec![usize::MAX; n];
    let mut q = VecDeque::with_capacity(n);
    dist[start] = 0;
    q.push_back(start);

    while let Some(u) = q.pop_front() {
        let du = dist[u];
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = du + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

/// 还原出 k×k 的网格，grid[y][x] = 灯 ID。
/// 约定：角点 A 在 (0,0)，与 A 相邻的角点 B 在 (k-1,0)。
fn build_grid(input: &str) -> Vec<Vec<usize>> {
    let (adj, n) = parse_input(input);

    // 有效节点数（ID 可能不连续，跳过空洞）
    let node_count = adj.iter().filter(|a| !a.is_empty()).count();
    let k = node_count.isqrt();
    assert_eq!(k * k, node_count, "节点数不是完全平方数");

    // 正方形网格中度数为 2 的节点恰好是四个角
    let corners: Vec<usize> = (0..n).filter(|&i| adj[i].len() == 2).collect();
    assert_eq!(corners.len(), 4, "角点数应为 4");

    let corner_a = corners[0];
    let dist_a = bfs(&adj, corner_a);
    let corner_b = corners
        .iter()
        .copied()
        .find(|&c| c != corner_a && dist_a[c] == k - 1)
        .expect("找不到与 A 相邻的角点");
    let dist_b = bfs(&adj, corner_b);

    // 网格坐标：A=(0,0), B=(k-1,0)
    // da = x + y, db = (k-1-x) + y
    // => x = (da - db + k - 1) / 2, y = (da + db - (k-1)) / 2
    let mut grid = vec![vec![0usize; k]; k];
    for node in 0..n {
        if adj[node].is_empty() {
            continue;
        }
        let da = dist_a[node];
        let db = dist_b[node];
        let x = (da + k - 1 - db) / 2;
        let y = (da + db - (k - 1)) / 2;
        grid[y][x] = node;
    }
    grid
}

pub fn part1(input: &str) -> String {
    let grid = build_grid(input);
    let k = grid.len();
    grid[(k - 1) / 2][(k - 1) / 2].to_string()
}

pub fn part2(input: &str) -> String {
    let grid = build_grid(input);
    let k = grid.len();

    let target = if cfg!(test) { 7 } else { 2026 };
    let (p1, p2, p3) = if cfg!(test) {
        ((11i64, 20i64), (10, 22), (12, 20))
    } else {
        ((47, 30), (29, 59), (56, 35))
    };

    // 在网格中找到 ID 对应的原始坐标
    let find = |id: usize| -> (i64, i64) {
        for y in 0..k {
            for x in 0..k {
                if grid[y][x] == id {
                    return (x as i64, y as i64);
                }
            }
        }
        panic!("id {} 不在网格中", id);
    };

    let q1 = find(1);
    let q2 = find(2);
    let q3 = find(3);
    let qt = find(target);

    // 原始网格基向量
    let u = (q2.0 - q1.0, q2.1 - q1.1); // q2 - q1
    let v = (q3.0 - q1.0, q3.1 - q1.1); // q3 - q1

    // 目标网格基向量
    let w = (p2.0 - p1.0, p2.1 - p1.1); // p2 - p1
    let z = (p3.0 - p1.0, p3.1 - p1.1); // p3 - p1

    let candidates: [(i64, i64, i64, i64); 8] = [
        (1, 0, 0, 1),   // 恒等
        (0, -1, 1, 0),  // 90°
        (-1, 0, 0, -1), // 180°
        (0, 1, -1, 0),  // 270°
        (1, 0, 0, -1),  // 关于 x 轴反射
        (-1, 0, 0, 1),  // 关于 y 轴反射
        (0, 1, 1, 0),   // 关于 y=x 反射
        (0, -1, -1, 0), // 关于 y=-x 反射
    ];

    let (m00, m01, m10, m11) = candidates
        .into_iter()
        .find(|&(a, b, c, d)| {
            a * u.0 + b * u.1 == w.0
                && c * u.0 + d * u.1 == w.1
                && a * v.0 + b * v.1 == z.0
                && c * v.0 + d * v.1 == z.1
        })
        .expect("找不到能把 1,2,3 映射到目标坐标的旋转/翻转");

    let t = (qt.0 - q1.0, qt.1 - q1.1);
    let rx = m00 * t.0 + m01 * t.1 + p1.0;
    let ry = m10 * t.0 + m11 * t.1 + p1.1;

    format!("{},{}", rx, ry)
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
