fn count_ones(str: &str) -> i32 {
    let mut result = 0;
    str.chars().for_each(|c| {
        if c == '1' {
            result += 1;
        }
    });

    result
}
fn main() {
    println!("{}", count_ones("101010111"));
}
