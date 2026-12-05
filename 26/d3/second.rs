use std::fs;

fn main() {
    let file = fs::read_to_string("data").unwrap();
    let mut grid: Vec<Vec<bool>> = Vec::new();

    for line in file.lines() {
        let mut row: Vec<bool> = Vec::new();

        for char in line.chars() {
            if char == '#' {
                row.push(true);
            } else if char == '.' {
                row.push(false);
            }
        }

        grid.push(row);
    }

    let mut squares = 0;

    for y1 in 0..grid.len() {
        for x1 in 0..grid[y1].len() {
            if !grid[y1][x1] {
                continue;
            }

            for y2 in 0..grid.len() {
                for x2 in 0..grid[y2].len() {
                    if !grid[y2][x2] {
                        continue;
                    }

                    if x1 == x2 && y1 == y2 {
                        continue;
                    }

                    let dx = x2 as isize - x1 as isize;
                    let dy = y2 as isize - y1 as isize;

                    let x3 = x1 as isize - dy;
                    let y3 = y1 as isize + dx;
                    let x4 = x2 as isize - dy;
                    let y4 = y2 as isize + dx;

                    if x3 >= 0 && x3 < grid[0].len() as isize
                        && x4 >= 0 && x4 < grid[0].len() as isize
                        && y3 >= 0 && y3 < grid.len() as isize
                        && y4 >= 0 && y4 < grid.len() as isize
                    {
                        if grid[y3 as usize][x3 as usize]
                            && grid[y4 as usize][x4 as usize]
                        {
                            squares += 1;
                        }
                    }

                    let x3 = x1 as isize + dy;
                    let y3 = y1 as isize - dx;
                    let x4 = x2 as isize + dy;
                    let y4 = y2 as isize - dx;

                    if x3 >= 0 && x3 < grid[0].len() as isize
                        && x4 >= 0 && x4 < grid[0].len() as isize
                        && y3 >= 0 && y3 < grid.len() as isize
                        && y4 >= 0 && y4 < grid.len() as isize
                    {
                        if grid[y3 as usize][x3 as usize]
                            && grid[y4 as usize][x4 as usize]
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{}", squares / 8);
}
