use proconio::{fastout, input};
use rand::prelude::SmallRng;
use rand::Rng;
use rand_core::SeedableRng;
use std::time::Instant;

const TIME_LIMIT_MS: u128 = 2900;

struct Input {
    n: usize,
    a: Vec<Vec<usize>>,
}

struct Output {
    path: Vec<(usize, usize)>,
}

impl Output {
    fn print(&self) {
        for p in &self.path {
            println!("{} {}", p.0, p.1);
        }
    }
}

#[fastout]
fn main() {
    let mut rng = SeedableRng::seed_from_u64(0);
    let start_time = Instant::now();
    input! {
        n: usize,
        a: [[usize; n]; n],
    }
    let input = Input { n, a };

    solve(&mut rng, start_time, &input);
}

fn solve(rng: &mut SmallRng, start_time: Instant, input: &Input) {
    let n = input.n;
    let n2 = n * n;
    let mut path = Vec::with_capacity(n2);
    let mut pos = vec![vec![0; n]; n];

    // DP over 66 groups of 3 rows
    let groups = 66;

    const PERMS: [[usize; 3]; 6] = [
        [0, 1, 2], [0, 2, 1], [1, 0, 2],
        [1, 2, 0], [2, 0, 1], [2, 1, 0]
    ];
    let weights = [1i64, 3, 5];

    let mut seq = Vec::new();
    for g in 0..groups {
        let is_last = g == groups - 1;
        if g % 2 == 0 {
            let start_col = if g == 0 { 0 } else { 3 };
            let end_col = if is_last { n - 1 } else { n - 4 };
            for c in start_col..=end_col {
                seq.push((g, c));
            }
        } else {
            let start_col = if g == 0 { n - 1 } else { n - 4 };
            let end_col = if is_last { 0 } else { 3 };
            let mut c = start_col;
            loop {
                seq.push((g, c));
                if c == end_col { break; }
                c -= 1;
            }
        }
    }

    let steps = seq.len();
    let mut dp = vec![[-1e18 as i64; 6]; steps];
    let mut parent = vec![[usize::MAX; 6]; steps];

    let (g0, c0) = seq[0];
    for i in 0..6 {
        let r1 = PERMS[i][1];
        let r2 = PERMS[i][2];
        if r1.abs_diff(r2) <= 1 {
            let mut cost = 0;
            for p in 0..3 {
                cost += weights[p] * input.a[3 * g0 + PERMS[i][p]][c0] as i64;
            }
            dp[0][i] = cost;
        }
    }

    fn get_right_turn_cells(r0: usize, c0: usize, layer: usize) -> Vec<(usize, usize)> {
        match layer {
            0 => vec![(r0+2, c0), (r0+3, c0)],
            1 => vec![(r0+1, c0), (r0+1, c0+1), (r0+2, c0+1), (r0+3, c0+1), (r0+4, c0+1), (r0+4, c0)],
            2 => vec![(r0, c0), (r0, c0+1), (r0, c0+2), (r0+1, c0+2), (r0+2, c0+2), (r0+3, c0+2), (r0+4, c0+2), (r0+5, c0+2), (r0+5, c0+1), (r0+5, c0)],
            _ => unreachable!(),
        }
    }

    fn get_left_turn_cells(r0: usize, layer: usize) -> Vec<(usize, usize)> {
        match layer {
            0 => vec![(r0+2, 2), (r0+3, 2)],
            1 => vec![(r0+1, 2), (r0+1, 1), (r0+2, 1), (r0+3, 1), (r0+4, 1), (r0+4, 2)],
            2 => vec![(r0, 2), (r0, 1), (r0, 0), (r0+1, 0), (r0+2, 0), (r0+3, 0), (r0+4, 0), (r0+5, 0), (r0+5, 1), (r0+5, 2)],
            _ => unreachable!(),
        }
    }

    for step in 1..steps {
        let (g, c) = seq[step];
        let (prev_g, _prev_c) = seq[step - 1];

        if g == prev_g {
            for curr in 0..6 {
                for prev in 0..6 {
                    if dp[step - 1][prev] < 0 { continue; }
                    let mut valid = true;
                    for p in 0..3 {
                        if PERMS[curr][p].abs_diff(PERMS[prev][p]) > 1 {
                            valid = false;
                            break;
                        }
                    }
                    if valid {
                        let mut cell_cost = 0;
                        for p in 0..3 {
                            cell_cost += weights[p] * input.a[3 * g + PERMS[curr][p]][c] as i64;
                        }
                        let cand = dp[step - 1][prev] + cell_cost;
                        if cand > dp[step][curr] {
                            dp[step][curr] = cand;
                            parent[step][curr] = prev;
                        }
                    }
                }
            }
        } else {
            for prev in 0..6 {
                if dp[step - 1][prev] < 0 { continue; }
                let mut curr = 0;
                for i in 0..6 {
                    if PERMS[i] == [2 - PERMS[prev][0], 2 - PERMS[prev][1], 2 - PERMS[prev][2]] {
                        curr = i;
                        break;
                    }
                }

                let is_right = prev_g % 2 == 0;
                let mut turn_cost = 0;
                for p in 0..3 {
                    let layer = 2 - PERMS[prev][p];
                    let cells = if is_right {
                        get_right_turn_cells(3 * prev_g, n - 3, layer)
                    } else {
                        get_left_turn_cells(3 * prev_g, layer)
                    };
                    for &(tr, tc) in &cells {
                        turn_cost += weights[p] * input.a[tr][tc] as i64;
                    }
                }

                let mut cell_cost = 0;
                for p in 0..3 {
                    cell_cost += weights[p] * input.a[3 * g + PERMS[curr][p]][c] as i64;
                }

                let cand = dp[step - 1][prev] + turn_cost + cell_cost;
                if cand > dp[step][curr] {
                    dp[step][curr] = cand;
                    parent[step][curr] = prev;
                }
            }
        }
    }

    let mut last_s = 0;
    let mut best_val = -1e18 as i64;
    for i in 0..6 {
        if PERMS[i][2] == 2 {
            if dp[steps - 1][i] > best_val {
                best_val = dp[steps - 1][i];
                last_s = i;
            }
        }
    }

    let mut best_seq = vec![0; steps];
    let mut curr_s = last_s;
    for step in (0..steps).rev() {
        best_seq[step] = curr_s;
        if step > 0 {
            curr_s = parent[step][curr_s];
        }
    }

    let mut p1 = Vec::new();
    let mut p2 = Vec::new();
    let mut p3 = Vec::new();

    for step in 0..steps {
        let (g, c) = seq[step];
        let s = best_seq[step];

        if step > 0 && seq[step].0 != seq[step - 1].0 {
            let prev_g = seq[step - 1].0;
            let prev_s = best_seq[step - 1];
            let is_right = prev_g % 2 == 0;
            
            for p in 0..3 {
                let layer = 2 - PERMS[prev_s][p];
                let cells = if is_right {
                    get_right_turn_cells(3 * prev_g, n - 3, layer)
                } else {
                    get_left_turn_cells(3 * prev_g, layer)
                };
                let target = if p == 0 { &mut p1 } else if p == 1 { &mut p2 } else { &mut p3 };
                target.extend(cells);
            }
        }

        p1.push((3 * g + PERMS[s][0], c));
        p2.push((3 * g + PERMS[s][1], c));
        p3.push((3 * g + PERMS[s][2], c));
    }

    p2.reverse();
    for c in 0..n { p3.push((198, c)); }
    for c in (0..n).rev() { p3.push((199, c)); }

    path.extend(p1);
    path.extend(p2);
    path.extend(p3);

    for (k, &(x, y)) in path.iter().enumerate() {
        pos[x][y] = k;
    }

    let mut current_score: i64 = 0;
    for k in 0..n2 {
        let (x, y) = path[k];
        current_score += (k as i64) * (input.a[x][y] as i64);
    }
    
    let mut best_score = current_score;
    let mut best_path = path.clone();

    let start_temp: f64 = 1e8;
    let end_temp: f64 = 1e4;
    let mut temp = start_temp;
    
    let mut iter = 0usize;
    let mut accepted = 0usize;
    
    let dx = [-1, -1, -1, 0, 1, 1, 1, 0];
    let dy = [-1, 0, 1, 1, 1, 0, -1, -1];

    loop {
        iter += 1;
        if iter & 127 == 0 {
            let elapsed = start_time.elapsed().as_millis();
            if elapsed >= TIME_LIMIT_MS {
                break;
            }
            let time_ratio = elapsed as f64 / TIME_LIMIT_MS as f64;
            temp = start_temp * (end_temp / start_temp).powf(time_ratio);
        }
        
        let i = rng.gen_range(0..n2 - 1);
        let (ix, iy) = path[i];
        
        let dir = rng.gen_range(0..8);
        let nx = ix as i32 + dx[dir];
        let ny = iy as i32 + dy[dir];
        
        if nx >= 0 && nx < n as i32 && ny >= 0 && ny < n as i32 {
            let j = pos[nx as usize][ny as usize];
            if j > i + 1 {
                let mut valid = false;
                if j < n2 - 1 {
                    let (i1x, i1y) = path[i + 1];
                    let (j1x, j1y) = path[j + 1];
                    let dxx = (i1x as i32 - j1x as i32).abs();
                    let dyy = (i1y as i32 - j1y as i32).abs();
                    if dxx <= 1 && dyy <= 1 {
                        valid = true;
                    }
                } else if j == n2 - 1 {
                    valid = true;
                }
                
                if valid {
                    let mut delta: i64 = 0;
                    for k in i + 1..=j {
                        let (px, py) = path[k];
                        delta += ((i + j + 1) as i64 - 2 * (k as i64)) * (input.a[px][py] as i64);
                    }
                    
                    if delta >= 0 || rng.gen_bool((delta as f64 / temp).exp().min(1.0)) {
                        current_score += delta;
                        path[i + 1..=j].reverse();
                        for k in i + 1..=j {
                            let (px, py) = path[k];
                            pos[px][py] = k;
                        }
                        accepted += 1;
                        
                        if current_score > best_score {
                            best_score = current_score;
                            // Only copy if it is a new global best
                            best_path.copy_from_slice(&path);
                        }
                    }
                }
            }
        }
    }
    
    eprintln!("Iterations: {}, Accepted: {}, Best Score: {}", iter, accepted, best_score);
    let output = Output { path: best_path };
    output.print();
}
