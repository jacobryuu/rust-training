fn format_numbers(str: &str, step: usize) -> String {
    let mut result = String::new();

    let (sign, rest) =
        if let Some(stripped) = str.strip_prefix('-') { ("-", stripped) } else { ("", str) };

    let (integer_part, decimal_part) =
        if let Some((int, dec)) = rest.split_once('.') { (int, Some(dec)) } else { (rest, None) };
    if integer_part.len() <= step {
        return result;
    }

    for (i, c) in integer_part.chars().rev().enumerate() {
        if i > 0 && i % step == 0 {
            result.push(',');
        }
        result.push(c);
    }

    let mut formatted: String = result.chars().rev().collect();

    if let Some(dec) = decimal_part {
        formatted.push('.');
        formatted.push_str(dec);
    }
    formatted.insert_str(0, sign);
    formatted
}

fn main() {
    let str = "1234567890";
    println!("{}", format_numbers(str, 3));
    let str = "-123456789";
    println!("{}", format_numbers(str, 3));
    let str = "-123456789.0101";
    println!("{}", format_numbers(str, 3));
    let str = "1234567890.1111";
    println!("{}", format_numbers(str, 3));
}
