use std::fs;

#[derive(Copy, Clone)]
#[repr(i16)]
enum Colors{
  Red = 0,
  Orange = 1,
  Yellow = 2,
  Green = 3,
  Blue = 4,
  Violet = 5
}

fn main(){
    let file:String = fs::read_to_string("data")
        .expect("no such file");

    let file = file.trim_end_matches("\n");

    let chars = file.chars();
    
    let mut pos = Colors::Red;
    let mut distance = 0;

    for char in chars{
        let next = color_val(char);
        distance += forward_distance(pos, next);
        pos = next;
    }
    println!("{distance}");
}
 
fn color_val(color:char)-> Colors {
    match color{
        'r' => Colors::Red,
        'o' => Colors::Orange,
        'y' => Colors::Yellow,
        'g' => Colors::Green,
        'b' => Colors::Blue,
        'v' => Colors::Violet,
        _ => panic!("bad char {:?} (ASCII: {})", color, color as u32)
    }
}

fn forward_distance(from:Colors, to:Colors) -> i16{
    let to = to as i16;
    let from = from as i16;

    let distance = (to - from + 6) % 6;

    if distance == 0 {
        6
    } else {
        distance
    }
}

