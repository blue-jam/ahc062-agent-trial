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
    let mut bk_blocks = Vec::<Vec<(usize, usize)>>::new();

    let num_pairs = n / 2;
    let mut curr_c = 0;

    for p in 0..num_pairs - 1 {
        let r1 = 2 * p;
        let r2 = 2 * p + 1;
        let mut p_bk = Vec::new();

        if p % 2 == 0 {
            // Even pair: Go Right
            // Both at Col 0 to connect Fwd from p-1 and Bk to p-1
            forward.push((r1, 0));
            forward.push((r2, 0));
            
            for j in 1..n - 1 {
                // To connect Bk: need r2 at Entry (n-2) and r1 at Exit (1)
                let use_r1 = if j == n - 2 {
                    true // Bk takes r2
                } else if j == 1 && p > 0 {
                    false // Bk takes r1
                } else {
                    input.a[r1][j] < input.a[r2][j]
                };

                if use_r1 {
                    forward.push((r1, j));
                    p_bk.push((r2, j));
                } else {
                    forward.push((r2, j));
                    p_bk.push((r1, j));
                }
            }
            // Col n-1: Both. End at r2 (2p+1)
            forward.push((r1, n - 1));
            forward.push((r2, n - 1));
        } else {
            // Odd pair: Go Left
            // Col n-1: Both. 
            forward.push((r1, n - 1));
            forward.push((r2, n - 1));

            for j in (1..n - 1).rev() {
                // To connect Bk: need r2 at Entry (1) and r1 at Exit (n-2)
                let use_r1 = if j == 1 {
                    true // Bk takes r2
                } else if j == n - 2 {
                    false // Bk takes r1
                } else {
                    input.a[r1][j] < input.a[r2][j]
                };

                if use_r1 {
                    forward.push((r1, j));
                    p_bk.push((r2, j));
                } else {
                    forward.push((r2, j));
                    p_bk.push((r1, j));
                }
            }
            // Col 0: Both. End at r2 (2p+1)
            forward.push((r1, 0));
            forward.push((r2, 0));
        }
        p_bk.reverse();
        bk_blocks.push(p_bk);
    }

    // Last Pair
    let p_last = num_pairs - 1;
    let r1 = 2 * p_last;
    let r2 = 2 * p_last + 1;
    let mut last_p_cells = Vec::new();

    if (num_pairs - 2) % 2 == 0 {
        // Prev was Right-going, so we enter Last Pair at n-2 and exit at n-1
        // (to connect to bk_blocks.last()'s start at n-2)
        
        // One way zig-zag to Col 0
        let mut back_way = Vec::new();
        for j in (0..=curr_c).rev() {
            if input.a[r1][j] < input.a[r2][j] {
                last_p_cells.push((r1, j));
                back_way.push((r2, j));
            } else {
                last_p_cells.push((r2, j));
                back_way.push((r1, j));
            }
        }
        // At Col 0, the last one in last_p_cells and the last one in back_way (which is (r_x, 0))
        // should be adjacent. Since they are in the same col, they are.
        back_way.reverse();
        last_p_cells.extend(back_way);
        
        // Then zig-zag back to Col n-1
        for j in 1..n {
            if input.a[r1][j] < input.a[r2][j] {
                // We already took the lighter one in 0..n-2? No, we need the other cell.
                // Wait, j=0 was already handled above (both cells taken).
                // For j in 1..n-2: only one cell was taken if we followed the "forward" logic.
                // But P_last is a full block.
                // Let's re-think P_last's full coverage.
            }
        }
        
        // Let's do a simple zig-zag for the last block that fills everything.
        last_p_cells.clear();
        // Entry (r1 or r2, n-2), Exit (r1 or r2, n-1)
        let last_f = *forward.last().unwrap();
        let mut curr = if is_adj(last_f, (r1, n - 2)) { (r1, n - 2) } else { (r2, n - 2) };
        
        let mut visited = vec![vec![false; n]; n];
        for &(r, c) in &forward { visited[r][c] = true; }
        
        // Fill 0 to n-1 in r1, r2
        // Path: (r_in, n-2) -> (r_in, n-3) -> ... -> (r_in, 0) -> (r_alt, 0) -> (r_alt, 1) -> ... -> (r_alt, n-1) -> (r_in, n-1)
        let r_in = curr.0;
        let r_alt = if r_in == r1 { r2 } else { r1 };
        
        for j in (0..=n - 2).rev() {
            last_p_cells.push((r_in, j));
        }
        for j in 0..n {
            last_p_cells.push((r_alt, j));
        }
        last_p_cells.push((r_in, n - 1));
        
    } else {
        // Prev was Left-going, so we enter Last Pair at 1 and exit at 0
        let last_f = *forward.last().unwrap();
        let mut curr = if is_adj(last_f, (r1, 1)) { (r1, 1) } else { (r2, 1) };
        let r_in = curr.0;
        let r_alt = if r_in == r1 { r2 } else { r1 };
        
        for j in 1..n {
            last_p_cells.push((r_in, j));
        }
        for j in (0..n).rev() {
            last_p_cells.push((r_alt, j));
        }
        last_p_cells.push((r_in, 0));
    }

    forward.extend(last_p_cells);
    for b in bk_blocks.into_iter().rev() {
        forward.extend(b);
    }

    forward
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
