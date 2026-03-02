use itertools::Itertools;
use rand::seq::SliceRandom;

// use the sat solver to solve this later

fn check_new_row<const T: usize>(board: &[[usize; T]; T], perm: &[usize; T], n: usize) -> bool {
    if n == 0 { return true }
    for x in 0..T {
        for j in 0..=n-1 {
            if board[j][x] == perm[x] { return false }
        }
    }
    true
}

pub fn generate_latin_squares<const T: usize>() -> Vec<[[usize; T]; T]> {
    let mut rng = rand::rng();
    let perms: Vec<[usize; T]> = (1..=T).permutations(T).map(|v| v.try_into().unwrap()).collect();
    let mut all = vec![[[0; T]; T]];
    for n in 0..T {
        all.shuffle(&mut rng);
        let mut new: Vec<[[usize; T]; T]> = vec![];
        for board in &all {
            for perm in &perms {
                if check_new_row(board, perm, n) {
                    let mut new_board = *board;
                    new_board[n] = *perm;
                    new.push(new_board);
                }
            }
        }
        std::mem::swap(&mut new, &mut all);
        all.truncate(1000000); // safeguard
        println!("finished {n}: len all is {}", all.len());
    }
    all
}