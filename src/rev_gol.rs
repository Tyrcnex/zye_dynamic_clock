use splr::Certificate;

#[derive(Debug, Clone)]
pub struct GOLState {
    pub pos: Vec<(i32, i32)>
}

pub struct SAT {
    var_name: i32,
    pub clauses: Vec<Vec<i32>>
}

impl SAT {
    pub fn new() -> Self {
        Self { var_name: 0, clauses: vec![] }
    }

    pub fn new_var(&mut self) -> i32 {
        self.var_name += 1;
        self.var_name
    }

    pub fn solve(&self) -> Option<Vec<i32>> {
        match Certificate::try_from(self.clauses.clone()).expect("panic!") {
            Certificate::UNSAT => None,
            Certificate::SAT(vec) => Some(vec),
        }
    }
}

pub fn sequential_counter(seq: &Vec<i32>, sat: &mut SAT, k: usize) -> Vec<Vec<i32>> {
    let aux_vars: Vec<Vec<i32>> = (0..seq.len()).map(|_| (0..k).map(|_| sat.new_var()).collect()).collect();
    sat.clauses.push(vec![-seq[0], aux_vars[0][0]]);
    sat.clauses.push(vec![seq[0], -aux_vars[0][0]]);
    for j in 1..k {
        sat.clauses.push(vec![-aux_vars[0][j]]);
    }
    for i in 1..seq.len() {
        sat.clauses.push(vec![-aux_vars[i-1][0], aux_vars[i][0]]); // Forward
        sat.clauses.push(vec![-seq[i], aux_vars[i][0]]); // Forward
        sat.clauses.push(vec![-aux_vars[i][0], aux_vars[i-1][0], seq[i]]); // Backward

        for j in 1..k {
            let current = aux_vars[i][j];
            let prev_same_j = aux_vars[i-1][j];
            let prev_prev_j = aux_vars[i-1][j-1];
            let x = seq[i];

            sat.clauses.push(vec![-prev_same_j, current]);
            sat.clauses.push(vec![-prev_prev_j, -x, current]);
            
            sat.clauses.push(vec![-current, prev_same_j, prev_prev_j]);
            sat.clauses.push(vec![-current, prev_same_j, x]);
        }
    }
    sat.clauses.push(vec![-aux_vars[seq.len()-2][k-1], -seq[seq.len()-1]]);
    aux_vars
}

pub fn generate_clause(grid_vars: [i32; 8], center_var: i32, sat: &mut SAT, alive: bool) {
    // --- Sum of neighbors (aux_vars[7][n - 1] checks whether if the sum ≥ n) ---
    // (i will definitely have forgotten how the fuck the sequential_counter function
    // works within 6.7 seconds of writing this, but in case future me wants to
    // search for it, find "sequential counter encoding for SAT by sinz"
    // and modify it for two-way (stricter) rather than one-way)
    let aux_vars = sequential_counter(&grid_vars.iter().copied().collect(), sat, 4);

    // remove single cells on their own, surrounded by nothing
    // -(-(sum>=1) & center) = sum>=1 | -center
    // sat.clauses.push(vec![aux_vars[7][0], -center_var]);

    // --- Checking satisfiability ---
    if alive {
        sat.clauses.push(vec![-aux_vars[7][3]]);
        sat.clauses.push(vec![aux_vars[7][1]]);
        sat.clauses.push(vec![center_var, aux_vars[7][2]]);
    } else {
        sat.clauses.push(vec![aux_vars[7][3], -aux_vars[7][1], -center_var]);
        sat.clauses.push(vec![aux_vars[7][3], -aux_vars[7][2]]);
    }
}

pub fn generate_prev_state(current: &GOLState, max_cells: Option<usize>, max_change_cells: Option<usize>, bounds: i32) -> Option<GOLState> {
    let xmin = *current.pos.iter().map(|(a, _)| a).min().unwrap();
    let xmax = *current.pos.iter().map(|(a, _)| a).max().unwrap();
    let ymin = *current.pos.iter().map(|(_, b)| b).min().unwrap();
    let ymax = *current.pos.iter().map(|(_, b)| b).max().unwrap();

    let mut sat = SAT::new();
    let mut grid: Vec<Vec<bool>> = vec![];
    let mut gvs: Vec<Vec<i32>> = vec![];
    let mut original_gvs: Vec<Vec<i32>> = vec![];
    let mut xor_vs: Vec<Vec<i32>> = vec![];

    for y in ymin-bounds..=ymax+bounds {
        let mut row = vec![];
        let mut row_vars = vec![];
        let mut row_original = vec![];
        let mut row_xor = vec![];
        for x in xmin-bounds..=xmax+bounds {
            let b = current.pos.contains(&(x, y));
            row.push(b);

            let gvar = sat.new_var();
            row_vars.push(gvar);

            let original = sat.new_var();
            row_original.push(original);
            sat.clauses.push(vec![(if b { 1 } else { -1 }) * original]);

            let xor_var = sat.new_var();
            row_xor.push(xor_var);
            sat.clauses.push(vec![xor_var, gvar, -original]);
            sat.clauses.push(vec![xor_var, -gvar, original]);
            sat.clauses.push(vec![-xor_var, gvar, original]);
            sat.clauses.push(vec![-xor_var, -gvar, -original]);
        }
        grid.push(row);
        gvs.push(row_vars);
        original_gvs.push(row_original);
        xor_vs.push(row_xor);
    }

    // main GoL clauses
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if y == 0 || y == grid.len() - 1 || x == 0 || x == grid[0].len() - 1 {
                sat.clauses.push(vec![-gvs[y][x]]);
                continue;
            }
            generate_clause(
                [gvs[y-1][x-1], gvs[y-1][x], gvs[y-1][x+1], gvs[y][x-1], gvs[y][x+1], gvs[y+1][x-1], gvs[y+1][x], gvs[y+1][x+1]],
                gvs[y][x],
                &mut sat,       
                grid[y][x],
            )
        }
    }

    // max cell restriction clauses
    if let Some(m) = max_cells {
        let cell_flat = gvs.clone().into_iter().flatten().collect();
        let max_aux = sequential_counter(&cell_flat, &mut sat, m);
        sat.clauses.push(vec![-max_aux[cell_flat.len() - 1][m - 1]]);
    }

    // cell change restriction clauses
    if let Some(m) = max_change_cells {
        let xor_flat = xor_vs.clone().into_iter().flatten().collect();
        let xor_aux = sequential_counter(&xor_flat, &mut sat, m);
        sat.clauses.push(vec![-xor_aux[xor_flat.len() - 1][m - 1]]);
    }

    let solved = sat.solve();
    if let Some(s) = solved {
        let mut final_pos = vec![];
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if s[gvs[y][x] as usize - 1] > 0 {
                    final_pos.push((x as i32, y as i32));
                }
            }
        }
        return Some(GOLState { pos: final_pos });
    }

    None
}