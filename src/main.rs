use proconio::{fastout, input};

const TRIPLET_PERMS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
const START_CONN_ROWS: [usize; 3] = [1, 2, 0];
const END_CONN_ROWS: [usize; 3] = [1, 0, 2];
const START_GADGET_A: [(usize, usize); 5] = [(0, 0), (1, 0), (2, 0), (2, 1), (1, 2)];
const START_GADGET_B: [(usize, usize); 3] = [(2, 2), (1, 1), (0, 1)];
const START_GADGET_C: [(usize, usize); 1] = [(0, 2)];
const END_GADGET_A: [(usize, usize); 5] = [(1, 0), (0, 1), (0, 2), (1, 2), (2, 2)];
const END_GADGET_B: [(usize, usize); 3] = [(2, 1), (1, 1), (0, 0)];
const END_GADGET_C: [(usize, usize); 1] = [(2, 0)];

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

#[derive(Clone, Copy)]
enum Phase {
    Down1 = 0,
    Up = 1,
    Down2 = 2,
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
    let path = build_triplet_roundtrip_path(input);
    debug_assert!(score_path(input, &path) >= 0);
    debug_assert!(is_valid_tour(input.n, &path));
    Output { ps: path }
}

fn build_triplet_roundtrip_path(input: &Input) -> Vec<Point> {
    let n = input.n;
    assert!(n >= 8);
    let triplet_count = n / 3;
    let rem = n % 3;
    assert!(rem != 1, "n % 3 == 1 is not supported");

    let band_states: Vec<_> = (0..triplet_count)
        .map(|band_idx| optimize_triplet_band(input, band_idx, triplet_count))
        .collect();

    let mut path = Vec::with_capacity(n * n);
    for band_idx in 0..triplet_count {
        append_triplet_phase(
            &mut path,
            input.n,
            band_idx,
            &band_states[band_idx],
            Phase::Down1,
        );
    }
    for band_idx in (0..triplet_count).rev() {
        append_triplet_phase(
            &mut path,
            input.n,
            band_idx,
            &band_states[band_idx],
            Phase::Up,
        );
    }
    for band_idx in 0..triplet_count {
        append_triplet_phase(
            &mut path,
            input.n,
            band_idx,
            &band_states[band_idx],
            Phase::Down2,
        );
    }

    if rem == 2 {
        append_tail_pair(&mut path, input.n, triplet_count * 3, triplet_count);
    }

    if path.len() != n * n {
        panic!("unexpected path length: {} vs {}", path.len(), n * n);
    }
    path
}

fn optimize_triplet_band(input: &Input, band_idx: usize, band_count: usize) -> Vec<usize> {
    let n = input.n;
    let w = n - 6;
    let row_base = band_idx * 3;
    let oriented_cols = oriented_cols(n, band_idx % 2 == 0);
    let neg_inf = i64::MIN / 4;
    let mut dp = vec![vec![neg_inf; TRIPLET_PERMS.len()]; w];
    let mut prev = vec![vec![usize::MAX; TRIPLET_PERMS.len()]; w];

    for state in 0..TRIPLET_PERMS.len() {
        let perm = TRIPLET_PERMS[state];
        if !is_start_state_ok(perm) {
            continue;
        }
        dp[0][state] = triplet_column_gain(
            input,
            row_base,
            &oriented_cols,
            band_idx,
            band_count,
            0,
            perm,
        );
    }

    for x in 1..w {
        for state in 0..TRIPLET_PERMS.len() {
            let perm = TRIPLET_PERMS[state];
            let gain = triplet_column_gain(
                input,
                row_base,
                &oriented_cols,
                band_idx,
                band_count,
                x,
                perm,
            );
            for prev_state in 0..TRIPLET_PERMS.len() {
                if dp[x - 1][prev_state] == neg_inf {
                    continue;
                }
                if !is_triplet_transition_ok(TRIPLET_PERMS[prev_state], perm) {
                    continue;
                }
                let cand = dp[x - 1][prev_state] + gain;
                if cand > dp[x][state] {
                    dp[x][state] = cand;
                    prev[x][state] = prev_state;
                }
            }
        }
    }

    let mut best_state = usize::MAX;
    let mut best_score = neg_inf;
    for state in 0..TRIPLET_PERMS.len() {
        if !is_end_state_ok(TRIPLET_PERMS[state]) {
            continue;
        }
        if dp[w - 1][state] > best_score {
            best_score = dp[w - 1][state];
            best_state = state;
        }
    }
    assert!(best_state != usize::MAX, "triplet band DP failed");

    let mut states = vec![0; w];
    let mut cur = best_state;
    for x in (0..w).rev() {
        states[x] = cur;
        if x > 0 {
            cur = prev[x][cur];
        }
    }
    states
}

fn is_start_state_ok(perm: [usize; 3]) -> bool {
    (0..3).all(|phase| perm[phase].abs_diff(START_CONN_ROWS[phase]) <= 1)
}

fn is_end_state_ok(perm: [usize; 3]) -> bool {
    (0..3).all(|phase| perm[phase].abs_diff(END_CONN_ROWS[phase]) <= 1)
}

fn triplet_column_gain(
    input: &Input,
    row_base: usize,
    oriented_cols: &[usize],
    band_idx: usize,
    band_count: usize,
    x: usize,
    perm: [usize; 3],
) -> i64 {
    let n = input.n as i64;
    let band_count = band_count as i64;
    let band_idx = band_idx as i64;
    let w = (input.n - 6) as i64;
    let col = oriented_cols[3 + x];
    let x = x as i64;

    let len_a = n + 4;
    let len_b = n;
    let len_c = n - 4;

    let base_a = band_idx * len_a;
    let base_b = band_count * len_a + (band_count - 1 - band_idx) * len_b;
    let base_c = band_count * (len_a + len_b) + band_idx * len_c;

    let time_a = base_a + START_GADGET_A.len() as i64 + x;
    let time_b = base_b + END_GADGET_B.len() as i64 + (w - 1 - x);
    let time_c = base_c + START_GADGET_C.len() as i64 + x;

    input.a[row_base + perm[0]][col] * time_a
        + input.a[row_base + perm[1]][col] * time_b
        + input.a[row_base + perm[2]][col] * time_c
}

fn is_triplet_transition_ok(prev: [usize; 3], next: [usize; 3]) -> bool {
    (0..3).all(|k| prev[k].abs_diff(next[k]) <= 1)
}

fn append_triplet_phase(
    path: &mut Vec<Point>,
    n: usize,
    band_idx: usize,
    states: &[usize],
    phase: Phase,
) {
    let row_base = band_idx * 3;
    let oriented_cols = oriented_cols(n, band_idx % 2 == 0);
    match phase {
        Phase::Down1 => {
            append_start_gadget(path, row_base, &oriented_cols, &START_GADGET_A);
            for (x, &state) in states.iter().enumerate() {
                let perm = TRIPLET_PERMS[state];
                path.push(Point {
                    i: row_base + perm[0],
                    j: oriented_cols[3 + x],
                });
            }
            append_end_gadget(path, row_base, &oriented_cols, &END_GADGET_A);
        }
        Phase::Up => {
            append_end_gadget(path, row_base, &oriented_cols, &END_GADGET_B);
            for (x, &state) in states.iter().enumerate().rev() {
                let perm = TRIPLET_PERMS[state];
                path.push(Point {
                    i: row_base + perm[1],
                    j: oriented_cols[3 + x],
                });
            }
            append_start_gadget(path, row_base, &oriented_cols, &START_GADGET_B);
        }
        Phase::Down2 => {
            append_start_gadget(path, row_base, &oriented_cols, &START_GADGET_C);
            for (x, &state) in states.iter().enumerate() {
                let perm = TRIPLET_PERMS[state];
                path.push(Point {
                    i: row_base + perm[2],
                    j: oriented_cols[3 + x],
                });
            }
            append_end_gadget(path, row_base, &oriented_cols, &END_GADGET_C);
        }
    }
}

fn append_start_gadget(
    path: &mut Vec<Point>,
    row_base: usize,
    oriented_cols: &[usize],
    local_path: &[(usize, usize)],
) {
    for &(r, c) in local_path {
        path.push(Point {
            i: row_base + r,
            j: oriented_cols[c],
        });
    }
}

fn append_end_gadget(
    path: &mut Vec<Point>,
    row_base: usize,
    oriented_cols: &[usize],
    local_path: &[(usize, usize)],
) {
    let n = oriented_cols.len();
    for &(r, c) in local_path {
        path.push(Point {
            i: row_base + r,
            j: oriented_cols[n - 3 + c],
        });
    }
}

fn append_tail_pair(path: &mut Vec<Point>, n: usize, row_base: usize, triplet_count: usize) {
    if triplet_count % 2 == 0 {
        for j in 2..n {
            path.push(Point { i: row_base, j });
        }
        for j in (0..n).rev() {
            path.push(Point { i: row_base + 1, j });
        }
        for j in 0..2 {
            path.push(Point { i: row_base, j });
        }
    } else {
        for j in (0..=n - 3).rev() {
            path.push(Point { i: row_base, j });
        }
        for j in 0..n {
            path.push(Point { i: row_base + 1, j });
        }
        for j in ((n - 2)..n).rev() {
            path.push(Point { i: row_base, j });
        }
    }
}

fn oriented_cols(n: usize, left_to_right: bool) -> Vec<usize> {
    if left_to_right {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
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
