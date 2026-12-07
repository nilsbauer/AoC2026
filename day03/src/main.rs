use std::fs;


fn main() {
    let grid : Vec<Vec<bool>> = fs::read_to_string("input")
        .unwrap()
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();
    let x_dim = grid[0].len();
    let y_dim = grid.len();
    let mut cnt = 0;

    for (row_num, row) in grid.iter().enumerate() {
        for (col_num, pos) in row.iter().enumerate() {
            if *pos {
                cnt += count_squares_from(&grid, row_num, col_num, x_dim, y_dim);
            }
        }
    }
    println!("{cnt}");
}

fn count_squares_from(grid: &Vec<Vec<bool>>, row: usize, col: usize, x_dim: usize, y_dim: usize) -> u32 {
    let mut cnt = 0;

    for x in 1..(x_dim-col) {
        for y in 0..=col {
            if col >= y 
                && *grid.get(row+y).and_then(|r| r.get(col+x)).unwrap_or(&false)
                && *grid.get(row+x+y).and_then(|r| r.get(col+x-y)).unwrap_or(&false)
                && *grid.get(row+x).and_then(|r| r.get(col-y)).unwrap_or(&false) {
                    cnt += 1;
            }
        }
    }
    cnt
}
