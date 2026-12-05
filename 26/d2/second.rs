use std::fs;

fn main(){
    let file:String = fs::read_to_string("data")
        .expect("no such file");

    let file = file.trim_end_matches("\n");
    let chars = file.chars();
    
    let mut counts = [0usize; 6];
    
    for char in chars {
        let color = color_val(char) as usize;
        counts[color] += 1;
    }

    let mut pos:i8 = 0;
    let mut distance = 0;

    
    loop {
        // We assume that the optimal solution is always the greedy solution.
        let (next, step) = choose_next(&mut counts, pos);

        if next == -1{
            break;
        }
        distance += step;

        pos = next;
    }
    println!("{distance}");
}
 
fn color_val(color:char)-> i8 {
    match color{
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("bad char {:?} (ASCII: {})", color, color as u32)
    }
}

fn choose_next(counts: &mut [usize; 6], current: i8) -> (i8, i64) {
    for distance in (1i8..=6).rev() {
        let candidate:usize = ((current + distance) % 6) as usize;

        if counts[candidate] > 0 { // if we have a count higher than 1 we know that the next count
                                   // optimal steps will always be that color. Which means we get a
                                   // constant time for calculating distance.
            let temp_counts = counts[candidate];
            counts[candidate] = 0;

            let first_step = distance as i64;

            let following_steps = (temp_counts as i64 - 1) * 6;

            let total_distance = first_step + following_steps;

            return (candidate as i8 , total_distance) ;
        }
    }
    return (-1, 0);
}
