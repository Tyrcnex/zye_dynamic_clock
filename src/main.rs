mod kenken;
mod rev_gol;

use kenken::generate_latin_squares;
use rev_gol::{generate_prev_state, GOLState};

fn find_recursive_prev(current_state: &GOLState, parameter: Option<usize>) -> Option<GOLState> {
    println!(" - Searching state (len {}) with parameter {parameter:?}", current_state.pos.len());
    let state = generate_prev_state(&current_state, None, parameter, 4);
    if let Some(p) = parameter {
        if let Some(s) = state {
            return Some(s);
        } else {
            if p > 5 * current_state.pos.len() { return None; }
            return find_recursive_prev(&current_state, Some((p as f64 * 1.2) as usize));
        }
    } else {
        if state.is_none() { return None; }
        else { return find_recursive_prev(&current_state, Some((current_state.pos.len() as f64 * 0.8) as usize)); }
    }
}

fn main() {
    let original_state = GOLState { pos: vec![(10,1),(11,1),(8,2),(9,2),(10,2),(11,2),(12,2),(13,2),(7,3),(14,3),(6,4),(15,4),(6,5),(15,5),(6,6),(15,6),(6,7),(15,7),(7,8),(14,8),(8,9),(9,9),(10,9),(11,9),(12,9),(13,9),(10,10),(11,10),(8,11),(9,11),(12,11),(13,11),(7,12),(14,12),(7,13),(14,13),(7,14),(14,14),(8,15),(13,15),(9,16),(10,16),(11,16),(12,16)] };
    let mut current_state = original_state.clone();
    let mut states = vec![];
    for i in 0..6 {
        println!("Finding GoL Stage {i}");
        let state = find_recursive_prev(&current_state, None);
        if let Some(s) = state {
            current_state = s;
            states.push(current_state.clone());
            println!("{current_state:?}");
        } else {
            println!("Could not find state!");
            break;
        }
    }
}
