use std::fs;
use std::collections;

fn main(){
    let file = fs::read_to_string("data.txt")
        .expect("no such file"); 
    let lines = file.lines();
    
    let mut ids : collections::HashMap<i32, i32> = collections::HashMap::new();

    for line in lines{
        let val:i32 = line.trim().parse().expect("bad data");

        match ids.get(&val){
            Some(count) => ids.insert(val, count+1),
            None => ids.insert(val, 1)
        };
    }
    
    let mut first = (0, i32::MAX);  // (id, count)
    let mut second = (0, i32::MAX);
    let mut third = (0, i32::MAX);

    for (&id, &count) in &ids {
        if count < first.1 {
            third = second;
            second = first;
            first = (id, count);
        } else if count < second.1 {
            third = second;
            second = (id, count);
        } else if count < third.1 {
            third = (id, count);
        }
    }
    
    let result = first.0 * second.0 * third.0;
    println!("{result}");
}
