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

#[derive(Clone, Copy)]
enum Dir {
    LeftToRight,
    RightToLeft,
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
    let mut path = build_pair_zigzag_path(input);
    let mut best_score = score_path(input, &path);

    let mut reversed = path.clone();
    reversed.reverse();
    let reversed_score = score_path(input, &reversed);
    if reversed_score > best_score {
        best_score = reversed_score;
        path = reversed;
    }

    debug_assert!(best_score >= 0);
    debug_assert!(is_valid_tour(input.n, &path));
    Output { ps: path }
}

fn build_pair_zigzag_path(input: &Input) -> Vec<Point> {
    let n = input.n;
    assert!(n % 2 == 0);

    let pair_count = n / 2;
    let block_cols = n / 2;
    let mut path = Vec::with_capacity(n * n);

    for pair_idx in 0..pair_count {
        let r = pair_idx * 2;
        let dir = if pair_idx % 2 == 0 {
            Dir::LeftToRight
        } else {
            Dir::RightToLeft
        };

        match dir {
            Dir::LeftToRight => {
                for block_idx in 0..block_cols {
                    let c = block_idx * 2;
                    let values = block_values(&input.a, r, c);
                    let is_turn_block = block_idx + 1 == block_cols;
                    let perm = choose_block_perm(values, dir, is_turn_block);
                    append_block(&mut path, r, c, &perm);
                }
            }
            Dir::RightToLeft => {
                for block_idx in (0..block_cols).rev() {
                    let c = block_idx * 2;
                    let values = block_values(&input.a, r, c);
                    let is_turn_block = block_idx == 0;
                    let perm = choose_block_perm(values, dir, is_turn_block);
                    append_block(&mut path, r, c, &perm);
                }
            }
        }
    }

    path
}

fn block_values(a: &[Vec<i64>], r: usize, c: usize) -> [i64; 4] {
    [a[r][c], a[r][c + 1], a[r + 1][c], a[r + 1][c + 1]]
}

fn choose_block_perm(values: [i64; 4], dir: Dir, is_turn_block: bool) -> [usize; 4] {
    match dir {
        Dir::LeftToRight => {
            let normal = [0, 1, 2, 3];
            let diagonal = [0, 2, 1, 3];
            if is_turn_block {
                let outer_avg = (values[0] + values[1] + values[3]) as f64 / 3.0;
                let inner = values[2] as f64;
                if inner < outer_avg {
                    diagonal
                } else {
                    normal
                }
            } else if values[2] < values[1] {
                diagonal
            } else {
                normal
            }
        }
        Dir::RightToLeft => {
            let normal = [1, 0, 3, 2];
            let diagonal = [1, 3, 0, 2];
            if is_turn_block {
                let outer_avg = (values[1] + values[2] + values[3]) as f64 / 3.0;
                let inner = values[0] as f64;
                if inner < outer_avg {
                    diagonal
                } else {
                    normal
                }
            } else if values[0] < values[3] {
                normal
            } else {
                diagonal
            }
        }
    }
}

fn append_block(path: &mut Vec<Point>, r: usize, c: usize, perm: &[usize; 4]) {
    for &local in perm {
        path.push(block_point(r, c, local));
    }
}

fn block_point(r: usize, c: usize, local: usize) -> Point {
    let di = local / 2;
    let dj = local % 2;
    Point {
        i: r + di,
        j: c + dj,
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
