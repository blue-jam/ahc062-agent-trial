use proconio::input;
use rand::Rng;
use rand::prelude::SmallRng;
use rand_core::SeedableRng;
use std::time::Instant;

struct Input {
    n: usize,
    a: Vec<Vec<i64>>,
}

struct Output {
    path: Vec<(usize, usize)>,
}

impl Output {
    fn print(&self) {
        for (r, c) in &self.path {
            println!("{} {}", r, c);
        }
    }
}

fn main() {
    let start_time = Instant::now();
    input! {
        n: usize,
        a: [[i64; n]; n],
    }
    let input = Input { n, a };

    let mut rng = SmallRng::seed_from_u64(42);

    let mut initial_path = generate_zigzag(&input);
    let mut current_score = calc_score(&initial_path, &input);
    
    let mut path = initial_path;
    let mut best_score = current_score;
    let mut best_path = path.clone();

    let duration = 2.9;
    let mut iter = 0;
    
    // Simulated Annealing parameters
    let start_temp: f64 = 100.0;
    let end_temp: f64 = 0.1;

    while start_time.elapsed().as_secs_f64() < duration {
        iter += 1;
        let i = rng.gen_range(1..path.len() - 2);
        let j = rng.gen_range(i + 1..path.len() - 1);

        let p_i_prev = path[i - 1];
        let p_i = path[i];
        let p_j = path[j];
        let p_j_next = path[j + 1];

        if is_adj(p_i_prev, p_j) && is_adj(p_i, p_j_next) {
            let mut diff = 0i128;
            // Diff calculation could be optimized further but 2-opt is fine
            for k in i..=j {
                let old_pos = k as i128;
                let new_pos = (i + j - k) as i128;
                diff += (new_pos - old_pos) * (input.a[path[k].0][path[k].1] as i128);
            }

            let progress = start_time.elapsed().as_secs_f64() / duration;
            let temp = start_temp * (end_temp / start_temp).powf(progress);
            
            if diff >= 0 || rng.gen_bool((diff as f64 / temp).exp()) {
                current_score += diff;
                path[i..=j].reverse();
                if current_score > best_score {
                    best_score = current_score;
                    best_path = path.clone();
                }
            }
        }
    }

    let output = Output { path: best_path };
    output.print();
    eprintln!("Path length: {}", output.path.len());
    eprintln!("Iterations: {}", iter);
    eprintln!("Best score: {}", best_score);
}

fn generate_zigzag(input: &Input) -> Vec<(usize, usize)> {
    let n = input.n;
    let mut forward = Vec::new();
    let mut backward_blocks = Vec::<Vec<(usize, usize)>>::new();

    // Row 0: all forward
    for c in 0..n {
        forward.push((0, c));
    }

    let mut last_row_visited = false;
    let num_pairs = (n - 1) / 2;
    for i in 1..=num_pairs {
        let r1 = 2 * i - 1;
        let r2 = 2 * i;

        if r2 == n - 1 {
            // Last pair covers the last row
            for c in (1..n).rev() {
                forward.push((r1, c));
            }
            for c in (1..n).rev() {
                forward.push((r2, c));
            }
            backward_blocks.push(vec![(r1, 0)]);
            last_row_visited = true;
            break;
        }

        if i % 2 == 1 {
            // Skip-Up Block: Forward only edge/corner, Backward zigzags
            let c_outer = n - 1;
            let c_mid = n - 2;
            let c_inner = n - 3;

            // Choice at c_mid. A = {(r1, c_outer), (r2, c_outer), (r1, c_mid)}, B = {(r2, c_mid)}
            let val_a = (input.a[r1][c_outer] + input.a[r2][c_outer] + input.a[r1][c_mid]) as f64 / 3.0;
            let val_b = input.a[r2][c_mid] as f64;

            if val_a < val_b {
                forward.push((r1, c_outer));
                forward.push((r1, c_mid));
                forward.push((r2, c_outer));

                let mut b = Vec::new();
                for c in 0..=c_inner {
                    if input.a[r1][c] > input.a[r2][c] {
                        b.push((r1, c)); b.push((r2, c));
                    } else {
                        b.push((r2, c)); b.push((r1, c));
                    }
                }
                b.push((r2, c_mid));
                backward_blocks.push(b);
            } else {
                forward.push((r1, c_outer));
                forward.push((r2, c_mid));
                forward.push((r2, c_outer));

                let mut b = Vec::new();
                for c in 0..=c_inner {
                    if input.a[r1][c] > input.a[r2][c] {
                        b.push((r1, c)); b.push((r2, c));
                    } else {
                        b.push((r2, c)); b.push((r1, c));
                    }
                }
                b.push((r1, c_mid));
                backward_blocks.push(b);
            }
        } else {
            // Zig-Down Block: Forward zigzags, Backward only edge
            let c_outer = 0;
            let c_mid = 1;
            let c_inner = 2;

            for c in (c_inner + 1..n).rev() {
                if input.a[r1][c] < input.a[r2][c] {
                    forward.push((r1, c));
                    forward.push((r2, c));
                } else {
                    forward.push((r2, c));
                    forward.push((r1, c));
                }
            }
            forward.push((r1, c_inner));

            // Choice at c_mid. A = {(r1, c_outer), (r2, c_outer), (r1, c_mid)}, B = {(r2, c_mid)}
            let val_a = (input.a[r1][c_outer] + input.a[r2][c_outer] + input.a[r1][c_mid]) as f64 / 3.0;
            let val_b = input.a[r2][c_mid] as f64;

            if val_a < val_b {
                forward.push((r1, c_mid));
                forward.push((r2, c_outer));
                backward_blocks.push(vec![(r2, c_mid), (r1, c_outer)]);
            } else {
                forward.push((r2, c_mid));
                forward.push((r2, c_outer));
                backward_blocks.push(vec![(r1, c_mid), (r1, c_outer)]);
            }

            for c in (0..c_inner).rev() {
                if input.a[r1][c] < input.a[r2][c] {
                    // But these are already in backward_blocks.
                }
            }
        }
    }

    if !last_row_visited {
        for c in (0..n).rev() {
            forward.push((n - 1, c));
        }
    }

    let mut path = forward;
    for b in backward_blocks.into_iter().rev() {
        path.extend(b);
    }
    
    path
}

fn update_initial(best_path: &mut Vec<(usize, usize)>, best_score: &mut i128, path: &Vec<(usize, usize)>, input: &Input) {
    let s = calc_score(path, input);
    if s > *best_score {
        *best_score = s;
        *best_path = path.clone();
    }
    let mut p_rev = path.clone();
    p_rev.reverse();
    let s_rev = calc_score(&p_rev, input);
    if s_rev > *best_score {
        *best_score = s_rev;
        *best_path = p_rev;
    }
}

fn is_adj(p1: (usize, usize), p2: (usize, usize)) -> bool {
    (p1.0 as isize - p2.0 as isize).abs() <= 1 && (p1.1 as isize - p2.1 as isize).abs() <= 1
}

fn calc_score(path: &Vec<(usize, usize)>, input: &Input) -> i128 {
    let mut score = 0i128;
    for (k, &(r, c)) in path.iter().enumerate() {
        score += (k as i128) * (input.a[r][c] as i128);
    }
    score
}
