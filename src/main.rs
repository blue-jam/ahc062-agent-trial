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
enum State {
    C, // Closed
    E, // Empty
    S, // Start
    G, // Goal
    F(u8), // Floating component with id 1..5
}

fn normalize(st: &mut [State; 6]) {
    let mut map = [0; 10];
    let mut next_id = 1;
    for x in st.iter_mut() {
        if let State::F(id) = x {
            let i = *id as usize;
            if map[i] == 0 {
                map[i] = next_id;
                next_id += 1;
            }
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

    if a == State::E && b == State::E {
        st[x] = State::F(6); st[y] = State::F(6);
    } else if a == State::E {
        st[x] = b; st[y] = State::C;
    } else if b == State::E {
        st[y] = a; st[x] = State::C;
    } else if a == State::S && b == State::S {
        return Err(());
    } else if a == State::G && b == State::G {
        return Err(());
    } else if (a == State::S && b == State::G) || (a == State::G && b == State::S) {
        st[x] = State::C; st[y] = State::C; closed = true;
    } else if a == State::S && matches!(b, State::F(_)) {
        replace_all(&mut st, b, State::S); st[x] = State::C; st[y] = State::C;
    } else if matches!(a, State::F(_)) && b == State::S {
        replace_all(&mut st, a, State::S); st[x] = State::C; st[y] = State::C;
    } else if a == State::G && matches!(b, State::F(_)) {
        replace_all(&mut st, b, State::G); st[x] = State::C; st[y] = State::C;
    } else if matches!(a, State::F(_)) && b == State::G {
        replace_all(&mut st, a, State::G); st[x] = State::C; st[y] = State::C;
    } else if let (State::F(u), State::F(v)) = (a, b) {
        if u == v { return Err(()); }
        replace_all(&mut st, b, a); st[x] = State::C; st[y] = State::C;
    } else {
        return Err(());
    }
    normalize(&mut st);
    Ok((st, closed))
}

fn build_group_path(input: &Input, g: usize) -> Vec<(usize, usize)> {
    let n = input.n;
    let mut dp_steps: Vec<HashMap<[State; 5], (i64, Option<[State; 5]>, Vec<usize>)>> = Vec::with_capacity(4 * n + 1);
    
    let mut initial_dp = HashMap::new();
    initial_dp.insert([State::C, State::C, State::C, State::C, State::C], (0i64, None, vec![]));
    dp_steps.push(initial_dp);

    for i in 0..4 * n {
        let r = i % 4; let c = i / 4;
        let rr = 4 * g + r;
        let cc = c;
        
        let init_state = if i == 0 { State::S } else if i == 3 { State::G } else { State::E };
        let mut valid_offsets = vec![];
        if r > 0 { valid_offsets.push(1); }
        if i >= 3 && r < 3 { valid_offsets.push(3); }
        if i >= 4 { valid_offsets.push(4); }
        if i >= 5 && r > 0 { valid_offsets.push(5); }
        
        let mut next_dp = HashMap::new();
        
        for (&st, &(cost, _, _)) in &dp_steps[i] {
            let temp_st = [st[0], st[1], st[2], st[3], st[4], init_state];
            let mut try_edges = |edges: &[usize]| {
                let mut cur_st = temp_st; let mut path_closed = false; let mut ok = true;
                let mut sorted_edges = edges.to_vec();
                sorted_edges.sort_by(|a, b| b.cmp(a));
                for &e in &sorted_edges {
                    match merge(cur_st, 5 - e, 5) {
                        Ok((new_st, closed)) => { cur_st = new_st; if closed { path_closed = true; } },
                        Err(()) => { ok = false; break; }
                    }
                }
                if !ok { return; }
                if path_closed && i != 4 * n - 1 { return; }
                if i >= 5 && cur_st[0] != State::C { return; }
                
                let new_st = [cur_st[1], cur_st[2], cur_st[3], cur_st[4], cur_st[5]];
                
                let c_val = c as i64;
                let n_val = n as i64;
                let a_val = input.a[rr][cc] as i64;
                
                let cell_cost_val = match cur_st[5] {
                    State::S => (2 * c_val + 1) * a_val,
                    State::G => (4 * n_val - 2 * c_val) * a_val,
                    _ => (2 * n_val) * a_val,
                };
                let new_cost = cost + cell_cost_val;
                
                if let Some(&(existing_cost, _, _)) = next_dp.get(&new_st) {
                    if new_cost > existing_cost { next_dp.insert(new_st, (new_cost, Some(st), sorted_edges.to_vec())); }
                } else { next_dp.insert(new_st, (new_cost, Some(st), sorted_edges.to_vec())); }
            };
            
            try_edges(&[]);
            for &e1 in &valid_offsets { try_edges(&[e1]); }
            if init_state == State::E {
                for j1 in 0..valid_offsets.len() {
                    for j2 in j1+1..valid_offsets.len() { try_edges(&[valid_offsets[j1], valid_offsets[j2]]); }
                }
            }
        }
        dp_steps.push(next_dp);
    }
    
    let end_st = [State::C, State::C, State::C, State::C, State::C];
    let mut current_st = end_st;
    let mut all_edges = Vec::new();
    for i in (0..4 * n).rev() {
        let &(_, prev_st_opt, ref edges) = dp_steps[i + 1].get(&current_st).unwrap();
        for &e in edges { all_edges.push((i, i - e)); }
        if let Some(prev) = prev_st_opt { current_st = prev; }
    }
    
    let mut adj = vec![vec![]; 4 * n];
    for &(u, v) in &all_edges { adj[u].push(v); adj[v].push(u); }
    
    let mut path = Vec::with_capacity(4 * n);
    let mut curr = 0; let mut prev = usize::MAX;
    loop {
        let rr = 4 * g + curr % 4; let cc = curr / 4;
        path.push((rr, cc));
        if curr == 3 { break; }
        let nxt = if adj[curr][0] != prev { adj[curr][0] } else { adj[curr][1] };
        prev = curr; curr = nxt;
    }
    path
}

fn solve(rng: &mut SmallRng, start_time: Instant, input: &Input) {
    let n = input.n;
    let n2 = n * n;
    let mut path = Vec::with_capacity(n2);
    let mut pos = vec![vec![0; n]; n];

    for g in 0..(n / 4) {
        let group_path = build_group_path(input, g);
        path.extend(group_path);
    }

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
