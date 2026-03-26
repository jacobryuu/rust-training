fn reserve_management(reservations: Vec<[i32; 2]>, book: [i32; 2]) -> bool {
    if reservations.is_empty() {
        return true;
    }

    let start = book[0];
    let end = book[1];
    for r in reservations {
        if r[0] < end && r[1] > start {
            return false;
        }
    }

    true
}

fn main() {
    // Example usage
    let reservations = vec![[10, 20], [40, 45]];
    let book = [25, 35];
    let result = reserve_management(reservations, book);
    println!("Can book: {}", result);
}
