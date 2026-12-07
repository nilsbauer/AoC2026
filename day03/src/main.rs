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
                let max_distance = (x_dim - col_num).min(y_dim - row_num);
                cnt += count_squares_from(&grid, max_distance, row_num, col_num);
            }
        }
    }
    println!("{cnt}");
}

fn count_squares_from(grid: &Vec<Vec<bool>>, max_distance: usize, row: usize, col: usize) -> u32 {
    let mut cnt = 0;
    for distance in 1..max_distance {
        if grid[row+distance][col] && grid[row][col+distance] && grid[row+distance][col+distance] {
            cnt += 1;
        }
    }
    cnt
}
