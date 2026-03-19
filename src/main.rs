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

    let mut forward_path = Vec::with_capacity(n2 / 2);
    let mut backward_path = Vec::with_capacity(n2 / 2);

    for k in 0..n / 2 {
        let r0 = 2 * k;
        let r1 = 2 * k + 1;

        if k % 2 == 0 {
            // Even pair: Left to Right
            
            // 1. Left Edge (Start of Even pair) (cols 0, 1)
            let c0 = 1;
            let c1 = 0;
            let avg_a = (input.a[r0][c1] + input.a[r1][c1] + input.a[r1][c0]) as f64 / 3.0;
            let b_val = input.a[r0][c0] as f64;
            if avg_a < b_val {
                forward_path.push((r0, c1));
                forward_path.push((r1, c1));
                forward_path.push((r1, c0));
                backward_path.push((r0, c0));
            } else {
                forward_path.push((r0, c0));
                backward_path.push((r0, c1));
                backward_path.push((r1, c1));
                backward_path.push((r1, c0));
            }

            // 2. Inner cols (cols 2 to n-3)
            for c in 2..n - 2 {
                if input.a[r0][c] < input.a[r1][c] {
                    forward_path.push((r0, c));
                    backward_path.push((r1, c));
                } else {
                    forward_path.push((r1, c));
                    backward_path.push((r0, c));
                }
            }
            
            // 3. Right Edge (End of Even pair) (cols n-2, n-1)
            let c0 = n - 2;
            let c1 = n - 1;
            let avg_a = (input.a[r0][c0] + input.a[r0][c1] + input.a[r1][c1]) as f64 / 3.0;
            let b_val = input.a[r1][c0] as f64;
            if avg_a < b_val {
                forward_path.push((r0, c0));
                forward_path.push((r0, c1));
                forward_path.push((r1, c1));
                backward_path.push((r1, c0));
            } else {
                forward_path.push((r1, c0));
                backward_path.push((r0, c0));
                backward_path.push((r0, c1));
                backward_path.push((r1, c1));
            }

        } else {
            // Odd pair: Right to Left
            
            // 1. Right Edge (Start of Odd pair) (cols n-2, n-1)
            let c0 = n - 2;
            let c1 = n - 1;
            let avg_a = (input.a[r0][c1] + input.a[r1][c1] + input.a[r1][c0]) as f64 / 3.0;
            let b_val = input.a[r0][c0] as f64;
            if avg_a < b_val {
                forward_path.push((r0, c1));
                forward_path.push((r1, c1));
                forward_path.push((r1, c0));
                backward_path.push((r0, c0));
            } else {
                forward_path.push((r0, c0));
                backward_path.push((r0, c1));
                backward_path.push((r1, c1));
                backward_path.push((r1, c0));
            }

            // 2. Inner cols (cols n-3 down to 2)
            for c in (2..n - 2).rev() {
                if input.a[r0][c] < input.a[r1][c] {
                    forward_path.push((r0, c));
                    backward_path.push((r1, c));
                } else {
                    forward_path.push((r1, c));
                    backward_path.push((r0, c));
                }
            }

            // 3. Left Edge (End of Odd pair) (cols 0, 1)
            let c0 = 1;
            let c1 = 0;
            let avg_a = (input.a[r0][c0] + input.a[r0][c1] + input.a[r1][c1]) as f64 / 3.0;
            let b_val = input.a[r1][c0] as f64;
            if avg_a < b_val {
                forward_path.push((r0, c0));
                forward_path.push((r0, c1));
                forward_path.push((r1, c1));
                backward_path.push((r1, c0));
            } else {
                forward_path.push((r1, c0));
                backward_path.push((r0, c0));
                backward_path.push((r0, c1));
                backward_path.push((r1, c1));
            }
        }
    }

    backward_path.reverse();
    path.extend(forward_path);
    path.extend(backward_path);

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
