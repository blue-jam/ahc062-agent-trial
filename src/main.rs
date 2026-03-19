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
    build_even_pair(&mut path, input.n / 2, 0, 0);

    if path.len() != n * n {
        panic!("unexpected path length: {} vs {}", path.len(), n * n);
    }
    path
}

fn build_even_pair(path: &mut Vec<Point>, pair_count: usize, pair_idx: usize, left: usize) {
    let n = pair_count * 2;
    let top = pair_idx * 2;
    let bottom = top + 1;
    let right = n - 1;

    for j in left..=right {
        path.push(Point { i: top, j });
    }

    if pair_idx + 1 == pair_count {
        for j in (0..=right).rev() {
            path.push(Point { i: bottom, j });
        }
        for j in 0..left {
            path.push(Point { i: top, j });
        }
        return;
    }

    path.push(Point {
        i: bottom,
        j: right,
    });
    build_odd_pair(path, pair_count, pair_idx + 1, left);
    for j in (0..right).rev() {
        path.push(Point { i: bottom, j });
    }
    for j in 0..left {
        path.push(Point { i: top, j });
    }
}

fn build_odd_pair(path: &mut Vec<Point>, pair_count: usize, pair_idx: usize, left: usize) {
    let n = pair_count * 2;
    let top = pair_idx * 2;
    let bottom = top + 1;
    let right = n - 1;

    path.push(Point { i: top, j: right });

    if pair_idx + 1 == pair_count {
        for j in (0..=right).rev() {
            path.push(Point { i: bottom, j });
        }
        for j in 0..right {
            path.push(Point { i: top, j });
        }
        return;
    }

    for j in (left + 1..=right).rev() {
        path.push(Point { i: bottom, j });
    }
    build_even_pair(path, pair_count, pair_idx + 1, left + 1);
    for j in (0..=left).rev() {
        path.push(Point { i: bottom, j });
    }
    for j in 0..right {
        path.push(Point { i: top, j });
    }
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
