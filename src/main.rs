use proconio::{fastout, input};
use rand::prelude::SmallRng;
use rand::Rng;
use rand_core::SeedableRng;
use std::time::Instant;

const TIME_LIMIT_MS: u128 = 2900;

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [[i64; n]; n],
    }
    solve(n, a);
}

#[inline(always)]
fn is_king_adj(a: usize, b: usize, n: usize) -> bool {
    (a / n).abs_diff(b / n) <= 1 && (a % n).abs_diff(b % n) <= 1 && a != b
}

/// King's Tour solver: boustrophedon initialization + SA with 2-opt and or-opt.
fn solve(n: usize, a: Vec<Vec<i64>>) {
    let nn = n * n;
    let mut rng = SmallRng::seed_from_u64(42);
    let start = Instant::now();

    const DIRS: [(i32, i32); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    // Build boustrophedon (snake) initial path: row i alternates direction.
    let mut path: Vec<usize> = Vec::with_capacity(nn);
    for i in 0..n {
        if i % 2 == 0 {
            for j in 0..n {
                path.push(i * n + j);
            }
        } else {
            for j in (0..n).rev() {
                path.push(i * n + j);
            }
        }
    }

    // pos[cell] = current position of cell in path (inverse mapping).
    let mut pos = vec![0usize; nn];
    for (k, &cell) in path.iter().enumerate() {
        pos[cell] = k;
    }

    // Flatten A for cache-friendly access.
    let a_flat: Vec<i64> = (0..n).flat_map(|r| a[r].iter().copied()).collect();

    let mut score: i64 = path
        .iter()
        .enumerate()
        .map(|(k, &cell)| k as i64 * a_flat[cell])
        .sum();
    let mut best_score = score;
    let mut best_path = path.clone();

    let total_time = TIME_LIMIT_MS as f64;
    let t_start = 1e8_f64;
    let t_end = 1e0_f64;

    let mut last_elapsed = 0.0_f64;
    let mut iter = 0u64;

    loop {
        iter += 1;
        if iter & 0x7FF == 0 {
            last_elapsed = start.elapsed().as_millis() as f64;
            if last_elapsed >= total_time {
                break;
            }
        }

        let t = last_elapsed / total_time;
        let temp = t_start * (t_end / t_start).powf(t);

        if iter % 3 != 0 {
            // ---- 2-opt: reverse contiguous segment path[l..=r] ----
            // First edge: path[l-1] <-> path[r] (guaranteed by king-neighbor search).
            // Second edge: path[l] <-> path[r+1] (checked explicitly).
            // delta = sum_{m=l}^{r} (l+r-2m) * A[path[m]]
            let l = rng.gen_range(1..nn);
            let prev = path[l - 1];
            let pr = (prev / n) as i32;
            let pc = (prev % n) as i32;
            let dir_start = rng.gen_range(0..8_usize);
            for d in 0..8 {
                let (dr, dc) = DIRS[(dir_start + d) % 8];
                let nr = pr + dr;
                let nc = pc + dc;
                if nr < 0 || nr >= n as i32 || nc < 0 || nc >= n as i32 {
                    continue;
                }
                let nbr = nr as usize * n + nc as usize;
                let r = pos[nbr];
                if r <= l {
                    continue;
                }
                if r + 1 < nn && !is_king_adj(path[l], path[r + 1], n) {
                    continue;
                }
                let lr_sum = l as i64 + r as i64;
                let delta: i64 = (l..=r)
                    .map(|m| (lr_sum - 2 * m as i64) * a_flat[path[m]])
                    .sum();
                let accept = if delta > 0 {
                    true
                } else {
                    rng.gen_bool(((delta as f64) / temp).exp().min(1.0_f64))
                };
                if accept {
                    for k in l..=r {
                        pos[path[k]] = l + r - k;
                    }
                    path[l..=r].reverse();
                    score += delta;
                    if score > best_score {
                        best_score = score;
                        best_path = path.clone();
                    }
                    break;
                }
            }
        } else {
            // ---- or-opt: relocate single cell path[i] to between path[j] and path[j+1] ----
            // Removal valid:  path[i-1] <-> path[i+1] king-adjacent.
            // Insertion valid: path[j] <-> path[i] (nbr is king-adj to cell_i)
            //                  path[i] <-> path[j+1] king-adjacent.
            let i = rng.gen_range(1..nn - 1);
            if !is_king_adj(path[i - 1], path[i + 1], n) {
                continue;
            }
            let cell_i = path[i];
            let ri = (cell_i / n) as i32;
            let ci = (cell_i % n) as i32;
            let dir_start = rng.gen_range(0..8_usize);
            for d in 0..8 {
                let (dr, dc) = DIRS[(dir_start + d) % 8];
                let nr = ri + dr;
                let nc = ci + dc;
                if nr < 0 || nr >= n as i32 || nc < 0 || nc >= n as i32 {
                    continue;
                }
                // Insert cell_i between path[j] (= nbr) and path[j+1].
                let nbr = nr as usize * n + nc as usize;
                let j = pos[nbr];
                // Skip trivially equivalent insertions.
                if j == i || j + 1 == i || j == i - 1 {
                    continue;
                }
                // Also need cell_i king-adjacent to path[j+1].
                if j + 1 < nn && !is_king_adj(cell_i, path[j + 1], n) {
                    continue;
                }
                // Compute delta.
                let delta: i64 = if j > i {
                    // Forward: cell_i moves from pos i to pos j;
                    // elements i+1..=j shift left by 1 (k -= 1 each).
                    // delta = (j-i)*A[cell_i] - sum(A[path[i+1..=j]])
                    (j - i) as i64 * a_flat[cell_i]
                        - (i + 1..=j).map(|m| a_flat[path[m]]).sum::<i64>()
                } else {
                    // Backward: cell_i moves from pos i to pos j+1;
                    // elements j+1..=i-1 shift right by 1 (k += 1 each).
                    // delta = (j+1-i)*A[cell_i] + sum(A[path[j+1..=i-1]])
                    (j + 1) as i64 * a_flat[cell_i] - i as i64 * a_flat[cell_i]
                        + (j + 1..i).map(|m| a_flat[path[m]]).sum::<i64>()
                };
                let accept = if delta > 0 {
                    true
                } else {
                    rng.gen_bool(((delta as f64) / temp).exp().min(1.0_f64))
                };
                if accept {
                    if j > i {
                        // rotate_left(1): [i, i+1, ..., j] -> [i+1, ..., j, i]
                        for k in i..j {
                            pos[path[k + 1]] = k;
                        }
                        pos[cell_i] = j;
                        path[i..=j].rotate_left(1);
                    } else {
                        // rotate_right(1): [j+1, ..., i-1, i] -> [i, j+1, ..., i-1]
                        for k in (j + 1..i).rev() {
                            pos[path[k]] = k + 1;
                        }
                        pos[cell_i] = j + 1;
                        path[j + 1..=i].rotate_right(1);
                    }
                    score += delta;
                    if score > best_score {
                        best_score = score;
                        best_path = path.clone();
                    }
                    break;
                }
            }
        }
    }

    // Output the best path found.
    for &cell in &best_path {
        println!("{} {}", cell / n, cell % n);
    }
}
