use std::collections::HashMap;

fn count_unique_characters(str: &str) -> i32 {
    let mut frequency_map: HashMap<char, i32> = HashMap::new();
    for c in str.chars() {
        *frequency_map.entry(c).or_insert(0) += 1;
    }

    // frequency_map.values().filter(|&&count| count == 1).count() as i32

    let mut unique_count = 0;

    for count in frequency_map.values() {
        if *count == 1 {
            unique_count += 1;
        }
    }
    unique_count
}
fn main() {
    let str = "abacada";
    println!("{}", count_unique_characters(str));
}
