use proconio::{fastout, input};
use rand::prelude::SmallRng;
use rand::Rng;
use rand_core::SeedableRng;
use std::time::Instant;

const TIME_LIMIT_MS: u128 = 2700;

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

#[fastout]
fn main() {
    let mut rng = SeedableRng::seed_from_u64(0);
    let start_time = Instant::now();
    input! {
        n: usize,
        a: [[i32; n]; n],
    }
    let path = solve(&mut rng, start_time, n, &a);
    for &(i, j) in &path {
        println!("{} {}", i, j);
    }
}

fn solve(
    rng: &mut SmallRng,
    start_time: Instant,
    n: usize,
    a: &[Vec<i32>],
) -> Vec<(usize, usize)> {
    let nn = n * n;
    let n32 = n as i32;

    // Flatten a to contiguous array indexed by i*n+j
    let a_flat: Vec<i32> = (0..n).flat_map(|i| a[i].iter().copied()).collect();

    // Initial path: pick best among snake and Warnsdorff from several starts
    let score_path = |p: &[(usize, usize)]| -> i64 {
        p.iter().enumerate().map(|(k, &(i, j))| k as i64 * a[i][j] as i64).sum()
    };
    let snake = build_snake_path(n);
    let mut best_path = snake;
    let mut best_score = score_path(&best_path);
    let min_a_start = a_flat.iter().enumerate().min_by_key(|&(_, &v)| v).map(|(id, _)| id).unwrap_or(0);
    for &start in &[min_a_start, 0, n - 1, (n - 1) * n, n * n - 1] {
        let p = build_greedy_path_from(n, &a_flat, start);
        if p.len() == nn {
            let s = score_path(&p);
            if s > best_score {
                best_score = s;
                best_path = p;
            }
        }
    }

    // Encode path as u16: cell_id = i*n+j (max 39999 < 65535 for N=200)
    let mut path: Vec<u16> = best_path.iter().map(|&(i, j)| (i * n + j) as u16).collect();

    // pos[cell_id] = position in path (u16 since nn ≤ 40000 < 65535)
    let mut pos: Vec<u16> = vec![0u16; nn];
    for (k, &id) in path.iter().enumerate() {
        pos[id as usize] = k as u16;
    }

    let t_start = 5e6_f64;
    let t_end = 1.0_f64;
    let total_ms = TIME_LIMIT_MS as f64;
    let mut iters = 0u64;

    let mut elapsed_ms = 0u128;
    let mut t = t_start;
    loop {
        iters += 1;
        if iters % 1000 == 0 {
            elapsed_ms = start_time.elapsed().as_millis();
            if elapsed_ms >= TIME_LIMIT_MS {
                break;
            }
            t = t_start * (t_end / t_start).powf(elapsed_ms as f64 / total_ms);
        }

        // Pick random l in [1, nn-1]
        let l = rng.gen_range(1usize..nn);

        let id_lp = path[l - 1] as usize; // cell_id of path[l-1]
        let id_l = path[l]; // cell_id of path[l]

        let i_lp = (id_lp / n) as i32;
        let j_lp = (id_lp % n) as i32;
        let i_l = (id_l as usize / n) as i32;
        let j_l = (id_l as usize % n) as i32;

        for &(di, dj) in &DIRS {
            let ni = i_lp + di;
            let nj = j_lp + dj;
            if ni < 0 || ni >= n32 || nj < 0 || nj >= n32 {
                continue;
            }

            let neighbor_id = (ni * n32 + nj) as u16;
            let r = pos[neighbor_id as usize] as usize;
            if r <= l {
                continue;
            }

            // Second validity: path[l] must be king-adjacent to path[r+1]
            if r + 1 < nn {
                let id_r1 = path[r + 1] as usize;
                let i_r1 = (id_r1 / n) as i32;
                let j_r1 = (id_r1 % n) as i32;
                let dr = (i_l - i_r1).abs();
                let dc = (j_l - j_r1).abs();
                if dr > 1 || dc > 1 || (dr == 0 && dc == 0) {
                    continue;
                }
            }

            // delta = sum_{j=l}^{r} (r+l - 2j) * a[path[j]]
            let rl = (r + l) as i64;
            let mut delta: i64 = 0;
            for j in l..=r {
                let id_j = path[j] as usize;
                delta += (rl - 2 * j as i64) * a_flat[id_j] as i64;
            }

            if delta >= 0 || rng.gen::<f64>() < (delta as f64 / t).exp() {
                path[l..=r].reverse();
                for k in l..=r {
                    pos[path[k] as usize] = k as u16;
                }
                break;
            }
        }
    }

    eprintln!("iters={}", iters);
    path.iter()
        .map(|&id| (id as usize / n, id as usize % n))
        .collect()
}

fn build_greedy_path_from(n: usize, a_flat: &[i32], start: usize) -> Vec<(usize, usize)> {
    let nn = n * n;
    let n32 = n as i32;
    let mut path = Vec::with_capacity(nn);
    let mut visited = vec![false; nn];

    path.push((start / n, start % n));
    visited[start] = true;

    for _ in 1..nn {
        let last_id = path.last().map(|&(i, j)| i * n + j).unwrap();
        let ci = (last_id / n) as i32;
        let cj = (last_id % n) as i32;

        let mut best_id: Option<usize> = None;
        let mut best_key = (usize::MAX, i32::MAX);

        for &(di, dj) in &DIRS {
            let ni = ci + di;
            let nj = cj + dj;
            if ni < 0 || ni >= n32 || nj < 0 || nj >= n32 {
                continue;
            }
            let nid = (ni * n32 + nj) as usize;
            if visited[nid] {
                continue;
            }

            let mut deg = 0usize;
            for &(ddi, ddj) in &DIRS {
                let nni = ni + ddi;
                let nnj = nj + ddj;
                if nni >= 0 && nni < n32 && nnj >= 0 && nnj < n32 {
                    if !visited[(nni * n32 + nnj) as usize] {
                        deg += 1;
                    }
                }
            }

            let key = (deg, a_flat[nid]);
            if key < best_key {
                best_key = key;
                best_id = Some(nid);
            }
        }

        match best_id {
            Some(nid) => {
                path.push((nid / n, nid % n));
                visited[nid] = true;
            }
            None => return path,
        }
    }

    path
}

fn build_snake_path(n: usize) -> Vec<(usize, usize)> {
    let mut path = Vec::with_capacity(n * n);
    for i in 0..n {
        if i % 2 == 0 {
            for j in 0..n {
                path.push((i, j));
            }
        } else {
            for j in (0..n).rev() {
                path.push((i, j));
            }
        }
    }
    path
}
