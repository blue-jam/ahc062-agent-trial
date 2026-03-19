use proconio::{fastout, input};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    i: usize,
    j: usize,
}

struct Input {
    n: usize,
    a: Vec<Vec<i64>>,
}

struct Output {
    ps: Vec<Point>,
}

impl Output {
    fn print(&self) {
        for p in &self.ps {
            println!("{} {}", p.i, p.j);
        }
    }
}

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [[i64; n]; n],
    }
    let input = Input { n, a };
    let output = solve(&input);
    output.print();
}

fn solve(input: &Input) -> Output {
    let path = build_pair_zigzag_path(input);
    debug_assert!(score_path(input, &path) >= 0);
    debug_assert!(is_valid_tour(input.n, &path));
    Output { ps: path }
}

fn build_pair_zigzag_path(input: &Input) -> Vec<Point> {
    let n = input.n;
    assert!(n % 2 == 0);
    let mut path = Vec::with_capacity(n * n);

    for c in 0..n {
        path.push(Point { i: 0, j: c });
    }

    if n == 2 {
        path.push(Point { i: 1, j: 1 });
        path.push(Point { i: 1, j: 0 });
        return path;
    }

    let pair_count = (n - 2) / 2;
    let split = pair_count / 2;
    let lower_start_row = 2 * split + 1;

    for r in 1..=lower_start_row {
        path.push(Point { i: r, j: n - 1 });
    }

    for pair_idx in split..pair_count {
        let top = 2 * pair_idx + 1;
        let bottom = top + 1;
        if pair_idx > split {
            path.push(Point { i: top, j: n - 1 });
        }
        for c in (1..n - 1).rev() {
            path.push(Point { i: top, j: c });
        }
        path.push(Point { i: bottom, j: 1 });
        for c in 2..n {
            path.push(Point { i: bottom, j: c });
        }
    }

    path.push(Point { i: n - 1, j: n - 1 });
    for c in (0..n - 1).rev() {
        path.push(Point { i: n - 1, j: c });
    }

    if split < pair_count {
        for r in (lower_start_row..n - 1).rev() {
            if path.last().copied() != Some(Point { i: r, j: 0 }) {
                path.push(Point { i: r, j: 0 });
            }
        }
    }

    for pair_idx in (0..split).rev() {
        let top = 2 * pair_idx + 1;
        let bottom = top + 1;
        if path.last().copied() != Some(Point { i: bottom, j: 0 }) {
            path.push(Point { i: bottom, j: 0 });
        }
        for c in 1..n - 1 {
            path.push(Point { i: bottom, j: c });
        }
        path.push(Point { i: top, j: n - 2 });
        for c in (0..n - 2).rev() {
            path.push(Point { i: top, j: c });
        }
    }

    if path.len() != n * n {
        panic!("unexpected path length: {} vs {}", path.len(), n * n);
    }
    path
}

fn score_path(input: &Input, path: &[Point]) -> i64 {
    path.iter()
        .enumerate()
        .map(|(idx, p)| idx as i64 * input.a[p.i][p.j])
        .sum()
}

fn is_adjacent(a: Point, b: Point) -> bool {
    let di = a.i.abs_diff(b.i);
    let dj = a.j.abs_diff(b.j);
    di <= 1 && dj <= 1 && (di != 0 || dj != 0)
}

fn is_valid_tour(n: usize, path: &[Point]) -> bool {
    if path.len() != n * n {
        return false;
    }
    let mut seen = vec![false; n * n];
    for (idx, &p) in path.iter().enumerate() {
        if p.i >= n || p.j >= n {
            return false;
        }
        let id = p.i * n + p.j;
        if seen[id] {
            return false;
        }
        seen[id] = true;
        if idx > 0 && !is_adjacent(path[idx - 1], p) {
            return false;
        }
    }
    true
}
