use std::fs;

fn main(){
    let file = fs::read_to_string("data").unwrap();
    let mut grid : Vec<Vec<bool>> = Vec::new(); // disgusting type inference.
    
    for line in file.lines() {
        let mut row : Vec<bool> = Vec::new();

        for char in line.chars(){
            if char == '#'{
                row.push(true);
            } else if char == '.'{
                row.push(false);
            }
        }
        grid.push(row);
    }
    
    let mut squares = 0;

    for y in 0..(grid.len() - 1){           // we dont need to look at each as if we find a tree that is all
        for x in 0..(grid[y].len() - 1){    // the way to the right then there is no posibility of creating a
                                            // square
            if !grid[y][x] {
                continue;
            }

            for right in (x + 1)..grid[y].len(){
                
                let step = right - x;

                if grid[y][right] && y + step < grid.len(){
                    if grid[y + step][x] && grid[y + step][right]{
                        squares += 1;
                    }
                }
            }
        }
    }
    
    println!("{}",squares);



}
