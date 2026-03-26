fn add_binary(a: &str, b: &str) -> String {
    let mut i = a.len() as i32 - 1;
    let mut j = b.len() as i32 - 1;

    let mut result = String::new();
    let mut carry = 0;

    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();

    while i >= 0 || j >= 0 || carry > 0 {
        let mut sum = carry;

        if i >= 0 {
            let digit = (a_bytes[i as usize] - b'0') as i32;
            sum += digit;
            i -= 1;
        }

        if j >= 0 {
            let digit = (b_bytes[j as usize] - b'0') as i32;
            sum += digit;
            j -= 1;
        }

        let current_digit = sum % 2;
        carry = sum / 2;
        println!("{} {} ", current_digit, carry);
        result.push((current_digit + b'0' as i32) as u8 as char);
    }
    result.chars().rev().collect()
}

fn main() {
    println!("{}", add_binary("1", "11"));
    println!("{}", add_binary("1010", "1111"));
}
