use proconio::{fastout, input};
use rand::prelude::SmallRng;
use rand::Rng;
use rand_core::SeedableRng;
use std::time::Instant;
use std::collections::HashMap;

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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum State { C, E, S, G, F(u8) }

fn normalize(st: &mut [State; 6]) {
    let mut map = [0; 10]; let mut next_id = 1;
    for x in st.iter_mut() {
        if let State::F(id) = x {
            let i = *id as usize;
            if map[i] == 0 { map[i] = next_id; next_id += 1; }
            *x = State::F(map[i]);
        }
    }
}

fn replace_all(st: &mut [State; 6], old: State, new: State) {
    for x in st.iter_mut() { if *x == old { *x = new; } }
}

fn merge(mut st: [State; 6], x: usize, y: usize) -> Result<([State; 6], bool), ()> {
    let a = st[x]; let b = st[y];
    if a == State::C || b == State::C { return Err(()); }
    let mut closed = false;
    if a == State::E && b == State::E { st[x] = State::F(6); st[y] = State::F(6); }
    else if a == State::E { st[x] = b; st[y] = State::C; }
    else if b == State::E { st[y] = a; st[x] = State::C; }
    else if a == State::S && b == State::S { st[x] = State::C; st[y] = State::C; }
    else if a == State::G && b == State::G { st[x] = State::C; st[y] = State::C; }
    else if (a == State::S && b == State::G) || (a == State::G && b == State::S) { return Err(()); }
    else if a == State::S && matches!(b, State::F(_)) { replace_all(&mut st, b, State::S); st[x] = State::C; st[y] = State::C; }
    else if matches!(a, State::F(_)) && b == State::S { replace_all(&mut st, a, State::S); st[x] = State::C; st[y] = State::C; }
    else if a == State::G && matches!(b, State::F(_)) { replace_all(&mut st, b, State::G); st[x] = State::C; st[y] = State::C; }
    else if matches!(a, State::F(_)) && b == State::G { replace_all(&mut st, a, State::G); st[x] = State::C; st[y] = State::C; }
    else if let (State::F(u), State::F(v)) = (a, b) { if u == v { return Err(()); } replace_all(&mut st, b, a); st[x] = State::C; st[y] = State::C; }
    else { return Err(()); }
    normalize(&mut st); Ok((st, closed))
}

fn build_group_path(input: &Input, g: usize) -> Vec<(usize, usize)> {
    let n = input.n;
    let mut dp_steps: Vec<HashMap<[State; 5], (i64, Option<[State; 5]>, Vec<usize>)>> = Vec::with_capacity(4 * n + 1);
    let mut initial_dp = HashMap::new();
    initial_dp.insert([State::C, State::C, State::C, State::C, State::C], (0i64, None, vec![]));
    dp_steps.push(initial_dp);

    let is_last = g == (n / 4) - 1;

    let s_in: Option<usize>;
    let g_in: Option<usize>;
    let s_out: usize;
    let g_out: usize;
    
    if is_last {
        s_in = None;
        g_in = None;
        s_out = 4 * n - 4; // (0, N-1)
        g_out = 4 * n - 8; // (0, N-2)
    } else if g % 2 == 0 {
        s_in  = Some(0); // (0, 0)
        g_in  = Some(4); // (0, 1) -> Wait! local(0, 1) means row 0, col 1. Index i = c*4 + r = 1*4 + 0 = 4. correct.
        s_out = 4 * n - 1; // (3, N-1) -> Index i = (N-1)*4 + 3 = 4N - 1. correct.
        g_out = 4 * n - 5; // (3, N-2) -> Index i = (N-2)*4 + 3 = 4N - 5. correct.
    } else {
        s_in  = Some(3); // (3, 0) -> Index i = 0*4 + 3 = 3. correct.
        g_in  = Some(7); // (3, 1) -> Index i = 1*4 + 3 = 7. correct.
        s_out = 4 * n - 4; // (0, N-1) -> Index i = (N-1)*4 + 0 = 4N - 4. correct.
        g_out = 4 * n - 8; // (0, N-2) -> Index i = (N-2)*4 + 0 = 4N - 8. correct.
    }

    for i in 0..4 * n {
        let r = i % 4; let c = i / 4;
        let rr = 4 * g + r;
        let cc = c;
        
        let mut init_state = State::E;
        if s_in == Some(i) { init_state = State::S; }
        if g_in == Some(i) { init_state = State::G; }
        
        let mut valid_offsets = vec![];
        if r > 0 { valid_offsets.push(1); }
        if i >= 3 && r < 3 { valid_offsets.push(3); }
        if i >= 4 { valid_offsets.push(4); }
        if i >= 5 && r > 0 { valid_offsets.push(5); }
        
        let mut w_bottom: i64 = 0;
        for rg in (g + 1)..(n / 4) {
            for r_sub in 0..4 {
                for c_sub in 0..n {
                    w_bottom += input.a[rg * 4 + r_sub][c_sub] as i64;
                }
            }
        }
        let k_diff = (n * n - 8 * g * n) as i64;
        
        let mut next_dp = HashMap::new();
        for (&st, &(cost, _, _)) in &dp_steps[i] {
            let temp_st = [st[0], st[1], st[2], st[3], st[4], init_state];
            let mut try_edges = |edges: &[usize]| {
                let mut cur_st = temp_st; let mut ok = true;
                let mut sorted_edges = edges.to_vec(); sorted_edges.sort_by(|a, b| b.cmp(a));
                for &e in &sorted_edges {
                    match merge(cur_st, 5 - e, 5) {
                        Ok((new_st, _)) => { cur_st = new_st; },
                        Err(()) => { ok = false; break; }
                    }
                }
                if !ok { return; }
                
                if i >= 5 {
                    let dropped_cell = i - 5;
                    let dropped_state = cur_st[0];
                    if dropped_state != State::C {
                        if is_last {
                            if dropped_cell == s_out && matches!(dropped_state, State::F(_)) {}
                            else if dropped_cell == g_out && matches!(dropped_state, State::F(_)) {}
                            else { return; }
                        } else {
                            if dropped_cell == s_out && dropped_state == State::S {}
                            else if dropped_cell == g_out && dropped_state == State::G {}
                            else { return; }
                        }
                    }
                }
                
                let new_st = [cur_st[1], cur_st[2], cur_st[3], cur_st[4], cur_st[5]];
                
                let cell_cost = match cur_st[5] {
                    State::S => 0,
                    State::G => k_diff * (input.a[rr][cc] as i64) - w_bottom,
                    _ => (k_diff * (input.a[rr][cc] as i64) - w_bottom) / 2,
                };
                
                let new_cost = cost + cell_cost;
                if let Some(&(existing_cost, _, _)) = next_dp.get(&new_st) {
                    if new_cost > existing_cost { next_dp.insert(new_st, (new_cost, Some(st), sorted_edges.to_vec())); }
                } else { next_dp.insert(new_st, (new_cost, Some(st), sorted_edges.to_vec())); }
            };
            
            try_edges(&[]);
            for &e1 in &valid_offsets { try_edges(&[e1]); }
            if init_state == State::E || i == s_out || i == g_out {
                for j1 in 0..valid_offsets.len() {
                    for j2 in j1+1..valid_offsets.len() { try_edges(&[valid_offsets[j1], valid_offsets[j2]]); }
                }
            }
        }
        dp_steps.push(next_dp);
    }
    
    let final_dp = &dp_steps[4 * n];
    let mut best_cost = i64::MIN;
    let mut best_st = [State::C; 5];
    
    for (&st, &(cost, _, _)) in final_dp {
        let mut ok = true;
        if is_last {
            for k in 0..5 {
                let cell = 4 * n - 5 + k;
                let state = st[k];
                if state != State::C {
                    if cell == s_out && matches!(state, State::F(_)) {}
                    else if cell == g_out && matches!(state, State::F(_)) {}
                    else { ok = false; break; }
                }
            }
        } else {
            for k in 0..5 {
                let cell = 4 * n - 5 + k;
                let state = st[k];
                if state != State::C {
                    if cell == s_out && state == State::S {}
                    else if cell == g_out && state == State::G {}
                    else { ok = false; break; }
                }
            }
        }
        
        if ok {
            if cost > best_cost {
                best_cost = cost;
                best_st = st;
            }
        }
    }
    
    let mut current_st = best_st;
    let mut all_edges = Vec::new();
    for i in (0..4 * n).rev() {
        let &( _, prev_st_opt, ref edges) = dp_steps[i + 1].get(&current_st).unwrap();
        for &e in edges { all_edges.push((i, i - e)); }
        if let Some(prev) = prev_st_opt { current_st = prev; }
    }
    
    all_edges
}

fn solve(rng: &mut SmallRng, start_time: Instant, input: &Input) {
    let n = input.n;
    let n2 = n * n;
    
    let mut big_adj = vec![vec![]; n2];
    
    for g in 0..(n / 4) {
        let edges = build_group_path(input, g);
        for &(u, v) in &edges {
            let u_r = 4 * g + u % 4; let u_c = u / 4;
            let v_r = 4 * g + v % 4; let v_c = v / 4;
            big_adj[u_r * n + u_c].push(v_r * n + v_c);
            big_adj[v_r * n + v_c].push(u_r * n + u_c);
        }
        // Connect groups
        if g < (n / 4) - 1 {
            if g % 2 == 0 {
                // Even to Odd connection on the Right
                let s1_u = (4 * g + 3) * n + (n - 1);
                let s1_v = (4 * g + 4) * n + (n - 1);
                big_adj[s1_u].push(s1_v); big_adj[s1_v].push(s1_u);
                
                let s2_u = (4 * g + 3) * n + (n - 2);
                let s2_v = (4 * g + 4) * n + (n - 2);
                big_adj[s2_u].push(s2_v); big_adj[s2_v].push(s2_u);
            } else {
                // Odd to Even connection on the Left
                let s1_u = (4 * g + 3) * n + 0;
                let s1_v = (4 * g + 4) * n + 0;
                big_adj[s1_u].push(s1_v); big_adj[s1_v].push(s1_u);
                
                let s2_u = (4 * g + 3) * n + 1;
                let s2_v = (4 * g + 4) * n + 1;
                big_adj[s2_u].push(s2_v); big_adj[s2_v].push(s2_u);
            }
        }
    }

    // Traverse the path from (0,0) global start
    let mut path = Vec::with_capacity(n2);
    let mut curr = 0; let mut prev = usize::MAX;
    loop {
        path.push((curr / n, curr % n));
        if curr == 0 * n + 1 { break; } // Global G is at (0, 1) !!! For G0, g_in is (0,1)
        let mut nxt = usize::MAX;
        if big_adj[curr].len() > 0 {
            nxt = if big_adj[curr][0] != prev { big_adj[curr][0] } else if big_adj[curr].len() > 1 { big_adj[curr][1] } else { usize::MAX };
        }
        if nxt == usize::MAX { break; }
        prev = curr; curr = nxt;
    }

    // Output and SA Phase
    let mut pos = vec![vec![0; n]; n];
    for (k, &(x, y)) in path.iter().enumerate() { pos[x][y] = k; }
    
    let mut current_score: i64 = 0;
    for k in 0..path.len() {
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

    if path.len() == n2 {
        loop {
            iter += 1;
            if iter & 127 == 0 {
                let elapsed = start_time.elapsed().as_millis();
                if elapsed >= TIME_LIMIT_MS { break; }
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
                        if dxx <= 1 && dyy <= 1 { valid = true; }
                    } else if j == n2 - 1 { valid = true; }
                    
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
                                best_path.copy_from_slice(&path);
                            }
                        }
                    }
                }
            }
        }
    }
    
    eprintln!("Iterations: {}, Accepted: {}, Best Score: {}, Path Length: {}", iter, accepted, best_score, path.len());
    let output = Output { path: best_path };
    output.print();
}
