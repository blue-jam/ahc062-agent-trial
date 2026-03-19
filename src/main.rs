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

    // Select best initial snake
    let mut initial_best_score = -1i128;
    let mut initial_best_path = Vec::new();
    
    // Row-major
    let mut p = Vec::new();
    for r in 0..input.n {
        if r % 2 == 0 { for c in 0..input.n { p.push((r, c)); } }
        else { for c in (0..input.n).rev() { p.push((r, c)); } }
    }
    update_initial(&mut initial_best_path, &mut initial_best_score, &p, &input);
    
    // Col-major
    let mut p = Vec::new();
    for c in 0..input.n {
        if c % 2 == 0 { for r in 0..input.n { p.push((r, c)); } }
        else { for r in (0..input.n).rev() { p.push((r, c)); } }
    }
    update_initial(&mut initial_best_path, &mut initial_best_score, &p, &input);

    let mut path = initial_best_path;
    let mut current_score = initial_best_score;
    let mut best_score = current_score;
    let mut best_path = path.clone();

    let duration = 2.9;
    let mut iter = 0;
    
    // Simulated Annealing parameters
    let start_temp: f64 = 1000.0;
    let end_temp: f64 = 0.1;

    while start_time.elapsed().as_secs_f64() < duration {
        iter += 1;
        let i = rng.gen_range(1..input.n * input.n - 2);
        let j = rng.gen_range(i + 1..input.n * input.n - 1);

        let p_i_prev = path[i - 1];
        let p_i = path[i];
        let p_j = path[j];
        let p_j_next = path[j + 1];

        if is_adj(p_i_prev, p_j) && is_adj(p_i, p_j_next) {
            let mut diff = 0i128;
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
    eprintln!("Iterations: {}", iter);
    eprintln!("Best score: {}", best_score);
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
