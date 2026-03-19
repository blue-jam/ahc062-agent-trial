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

    let rev_path: Vec<(usize, usize)> = path.iter().rev().cloned().collect();
    let rev_score = calc_score(&rev_path, &input);
    if rev_score > best_score {
        best_score = rev_score;
        best_path = rev_path.clone();
        path = rev_path;
        current_score = rev_score;
    }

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
    let num_groups_3 = n / 3;
    let mut block_perms_3 = Vec::new();
    let mut rows_list_3 = Vec::new();

    for g in 0..num_groups_3 {
        let rows = [3 * g, 3 * g + 1, 3 * g + 2];
        block_perms_3.push(optimize_group_3(input, rows));
        rows_list_3.push(rows);
    }

    let mut block_perms_2 = Vec::new();
    let mut rows_list_2 = Vec::new();
    if n % 3 == 2 {
        let rows = [3 * num_groups_3, 3 * num_groups_3 + 1];
        block_perms_2.push(optimize_group_2(input, rows));
        rows_list_2.push(rows);
    }

    let mut final_row = None;
    if n % 3 == 1 {
        final_row = Some(n - 1);
    }

    let mut path = Vec::new();

    // Pass 1: Top to Bottom (Forward)
    for g in 0..num_groups_3 {
        let rows = rows_list_3[g];
        let perms = &block_perms_3[g];
        if g % 2 == 0 {
            for j in 0..n { path.push((rows[perms[j][0]], j)); }
        } else {
            for j in (0..n).rev() { path.push((rows[perms[j][0]], j)); }
        }
    }
    for g in 0..block_perms_2.len() {
        let rows = rows_list_2[g];
        let perms = &block_perms_2[g];
        let total_g = num_groups_3 + g;
        if total_g % 2 == 0 {
            for j in 0..n { path.push((rows[perms[j][0]], j)); }
        } else {
            for j in (0..n).rev() { path.push((rows[perms[j][0]], j)); }
        }
    }
    if let Some(r) = final_row {
        let total_g = num_groups_3 + block_perms_2.len();
        if total_g % 2 == 0 {
            for j in 0..n { path.push((r, j)); }
        } else {
            for j in (0..n).rev() { path.push((r, j)); }
        }
    }

    // Pass 2: Bottom to Top (Backward)
    if let Some(r) = final_row {
        // No second pass for a single row usually, but we need to visit all cells.
        // Wait, single row was already fully visited in Pass 1.
    }
    for g in (0..block_perms_2.len()).rev() {
        let rows = rows_list_2[g];
        let perms = &block_perms_2[g];
        let total_g = num_groups_3 + g;
        // Direction should be reverse of Pass 1 to connect?
        // Pass 1 ended at j=n-1 if total_g was even, j=0 if odd.
        if total_g % 2 == 0 {
            for j in (0..n).rev() { path.push((rows[perms[j][1]], j)); }
        } else {
            for j in 0..n { path.push((rows[perms[j][1]], j)); }
        }
    }
    for g in (0..num_groups_3).rev() {
        let rows = rows_list_3[g];
        let perms = &block_perms_3[g];
        if g % 2 == 0 {
            for j in (0..n).rev() { path.push((rows[perms[j][1]], j)); }
        } else {
            for j in 0..n { path.push((rows[perms[j][1]], j)); }
        }
    }

    // Pass 3: Top to Bottom (Remaining rows in 3-row blocks)
    for g in 0..num_groups_3 {
        let rows = rows_list_3[g];
        let perms = &block_perms_3[g];
        if g % 2 == 0 {
            for j in 0..n { path.push((rows[perms[j][2]], j)); }
        } else {
            for j in (0..n).rev() { path.push((rows[perms[j][2]], j)); }
        }
    }

    path
}

fn optimize_group_3(input: &Input, rows: [usize; 3]) -> Vec<[usize; 3]> {
    let n = input.n;
    let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut dp = vec![vec![(-1i128, 0usize); 6]; n];

    for p in 0..6 {
        dp[0][p] = (calc_col_score_3(input, &rows, 0, perms[p]), 0);
    }

    for j in 1..n {
        for p in 0..6 {
            let perm = perms[p];
            let mut best_prev = -1i128;
            let mut best_p_prev = 0;
            for p_prev in 0..6 {
                if dp[j - 1][p_prev].0 == -1 { continue; }
                let perm_prev = perms[p_prev];
                if (perm[0] as isize - perm_prev[0] as isize).abs() <= 1
                    && (perm[1] as isize - perm_prev[1] as isize).abs() <= 1
                    && (perm[2] as isize - perm_prev[2] as isize).abs() <= 1
                {
                    if dp[j - 1][p_prev].0 > best_prev {
                        best_prev = dp[j - 1][p_prev].0;
                        best_p_prev = p_prev;
                    }
                }
            }
            if best_prev != -1 {
                dp[j][p] = (best_prev + calc_col_score_3(input, &rows, j, perm), best_p_prev);
            }
        }
    }

    let mut best_score = -1i128;
    let mut best_p = 0;
    for p in 0..6 {
        if dp[n - 1][p].0 > best_score {
            best_score = dp[n - 1][p].0;
            best_p = p;
        }
    }

    let mut res_perms = vec![[0; 3]; n];
    let mut curr_p = best_p;
    for j in (0..n).rev() {
        res_perms[j] = perms[curr_p];
        curr_p = dp[j][curr_p].1;
    }
    res_perms
}

fn optimize_group_2(input: &Input, rows: [usize; 2]) -> Vec<[usize; 2]> {
    let n = input.n;
    let perms = [[0, 1], [1, 0]];
    let mut dp = vec![vec![(-1i128, 0usize); 2]; n];

    for p in 0..2 {
        dp[0][p] = (calc_col_score_2(input, &rows, 0, perms[p]), 0);
    }

    for j in 1..n {
        for p in 0..2 {
            let perm = perms[p];
            let mut best_prev = -1i128;
            let mut best_p_prev = 0;
            for p_prev in 0..2 {
                if dp[j - 1][p_prev].0 == -1 { continue; }
                if (perm[0] as isize - perms[p_prev][0] as isize).abs() <= 1
                    && (perm[1] as isize - perms[p_prev][1] as isize).abs() <= 1
                {
                    if dp[j - 1][p_prev].0 > best_prev {
                        best_prev = dp[j - 1][p_prev].0;
                        best_p_prev = p_prev;
                    }
                }
            }
            if best_prev != -1 {
                dp[j][p] = (best_prev + calc_col_score_2(input, &rows, j, perm), best_p_prev);
            }
        }
    }

    let mut best_score = -1i128;
    let mut best_p = 0;
    for p in 0..2 {
        if dp[n - 1][p].0 > best_score {
            best_score = dp[n - 1][p].0;
            best_p = p;
        }
    }

    let mut res_perms = vec![[0; 2]; n];
    let mut curr_p = best_p;
    for j in (0..n).rev() {
        res_perms[j] = perms[curr_p];
        curr_p = dp[j][curr_p].1;
    }
    res_perms
}

fn calc_col_score_3(input: &Input, rows: &[usize; 3], j: usize, p: [usize; 3]) -> i128 {
    1 * input.a[rows[p[0]]][j] as i128 + 3 * input.a[rows[p[1]]][j] as i128 + 5 * input.a[rows[p[2]]][j] as i128
}

fn calc_col_score_2(input: &Input, rows: &[usize; 2], j: usize, p: [usize; 2]) -> i128 {
    1 * input.a[rows[p[0]]][j] as i128 + 3 * input.a[rows[p[1]]][j] as i128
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
