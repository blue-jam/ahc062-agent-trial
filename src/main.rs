use proconio::{fastout, input};

const NEG_INF: i64 = -(1_i64 << 60);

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
struct State {
    start: usize,
    end: usize,
}

#[derive(Clone)]
struct BlockInfo {
    values: [i64; 4],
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
    let block_size = 2;
    let b = input.n / block_size;
    let states = build_states();
    let blocks = build_blocks(input);

    let mut candidates = Vec::new();
    let row_snake = build_row_snake_order(b);
    let col_snake = build_col_snake_order(b);
    candidates.push(row_snake.clone());
    candidates.push(reverse_order(&row_snake));
    candidates.push(col_snake.clone());
    candidates.push(reverse_order(&col_snake));

    let mut best_score = NEG_INF;
    let mut best_path = Vec::new();

    for order in candidates {
        let (score, path) = solve_for_order(input.n, &blocks, &order, &states);
        if score > best_score {
            best_score = score;
            best_path = path;
        }
    }

    debug_assert!(is_valid_tour(input.n, &best_path));
    Output { ps: best_path }
}

fn build_states() -> Vec<State> {
    let mut states = Vec::new();
    for start in 0..4 {
        for end in 0..4 {
            if start != end {
                states.push(State { start, end });
            }
        }
    }
    states
}

fn build_blocks(input: &Input) -> Vec<BlockInfo> {
    let b = input.n / 2;
    let mut blocks = Vec::with_capacity(b * b);
    for br in 0..b {
        for bc in 0..b {
            let r = br * 2;
            let c = bc * 2;
            blocks.push(BlockInfo {
                values: [
                    input.a[r][c],
                    input.a[r][c + 1],
                    input.a[r + 1][c],
                    input.a[r + 1][c + 1],
                ],
            });
        }
    }
    blocks
}

fn build_row_snake_order(b: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(b * b);
    for br in 0..b {
        if br % 2 == 0 {
            for bc in 0..b {
                order.push(br * b + bc);
            }
        } else {
            for bc in (0..b).rev() {
                order.push(br * b + bc);
            }
        }
    }
    order
}

fn build_col_snake_order(b: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(b * b);
    for bc in 0..b {
        if bc % 2 == 0 {
            for br in 0..b {
                order.push(br * b + bc);
            }
        } else {
            for br in (0..b).rev() {
                order.push(br * b + bc);
            }
        }
    }
    order
}

fn reverse_order(order: &[usize]) -> Vec<usize> {
    let mut rev = order.to_vec();
    rev.reverse();
    rev
}

fn solve_for_order(
    n: usize,
    blocks: &[BlockInfo],
    order: &[usize],
    states: &[State],
) -> (i64, Vec<Point>) {
    let state_count = states.len();
    let block_count = order.len();
    let mut prev_dp = vec![NEG_INF; state_count];
    let mut next_dp = vec![NEG_INF; state_count];
    let mut parent = vec![vec![usize::MAX; state_count]; block_count];

    for (idx, &block_id) in order.iter().enumerate() {
        let info = &blocks[block_id];
        for value in &mut next_dp {
            *value = NEG_INF;
        }
        let base = (idx * 4) as i64;

        for (next_state_idx, next_state) in states.iter().enumerate() {
            let relative = block_relative_score(info, next_state);
            let total = base * info.values.iter().sum::<i64>() + relative;

            if idx == 0 {
                next_dp[next_state_idx] = total;
                continue;
            }

            let next_start = block_cell_point(n, block_id, next_state.start);
            let mut best_prev = usize::MAX;
            let mut best_value = NEG_INF;

            for (prev_state_idx, prev_state) in states.iter().enumerate() {
                if prev_dp[prev_state_idx] == NEG_INF {
                    continue;
                }
                let prev_end = block_cell_point(n, order[idx - 1], prev_state.end);
                if !is_adjacent(prev_end, next_start) {
                    continue;
                }
                let candidate = prev_dp[prev_state_idx] + total;
                if candidate > best_value {
                    best_value = candidate;
                    best_prev = prev_state_idx;
                }
            }

            if best_prev != usize::MAX {
                next_dp[next_state_idx] = best_value;
                parent[idx][next_state_idx] = best_prev;
            }
        }

        std::mem::swap(&mut prev_dp, &mut next_dp);
    }

    let mut best_last_state = 0;
    let mut best_score = NEG_INF;
    for (state_idx, &score) in prev_dp.iter().enumerate() {
        if score > best_score {
            best_score = score;
            best_last_state = state_idx;
        }
    }

    let mut chosen_states = vec![0usize; block_count];
    let mut cur = best_last_state;
    for idx in (0..block_count).rev() {
        chosen_states[idx] = cur;
        if idx > 0 {
            cur = parent[idx][cur];
        }
    }

    let mut path = Vec::with_capacity(n * n);
    for (idx, &block_id) in order.iter().enumerate() {
        let perm = best_perm(&blocks[block_id], states[chosen_states[idx]]);
        for &local in &perm {
            path.push(block_cell_point(n, block_id, local));
        }
    }

    (best_score, path)
}

fn best_perm(block: &BlockInfo, state: State) -> [usize; 4] {
    let mut middle = [usize::MAX; 2];
    let mut ptr = 0;
    for local in 0..4 {
        if local != state.start && local != state.end {
            middle[ptr] = local;
            ptr += 1;
        }
    }
    if block.values[middle[0]] > block.values[middle[1]] {
        middle.swap(0, 1);
    }
    [state.start, middle[0], middle[1], state.end]
}

fn block_relative_score(block: &BlockInfo, state: &State) -> i64 {
    let perm = best_perm(block, *state);
    perm.iter()
        .enumerate()
        .map(|(idx, &local)| idx as i64 * block.values[local])
        .sum()
}

fn block_cell_point(n: usize, block_id: usize, local: usize) -> Point {
    let b = n / 2;
    let br = block_id / b;
    let bc = block_id % b;
    let di = local / 2;
    let dj = local % 2;
    Point {
        i: br * 2 + di,
        j: bc * 2 + dj,
    }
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
