use std::collections::HashMap;

fn calculate_change(
    purchase_amount: i32,
    payment_amount: i32,
    inventory: &HashMap<i32, i32>,
) -> Result<HashMap<i32, i32>, String> {
    if payment_amount < purchase_amount {
        return Err("received must be greater than price".to_string());
    }

    if payment_amount == purchase_amount {
        return Ok(HashMap::new());
    }

    let mut change = payment_amount - purchase_amount;

    let total_cash_available: i32 = inventory.iter().map(|(k, v)| k * v).sum();
    if total_cash_available < change {
        return Err("change is not enough for inventory".to_string());
    }

    let mut result = HashMap::new();

    let mut denominations: Vec<i32> = inventory.keys().cloned().collect();

    denominations.sort_by(|a, b| b.cmp(a));

    for denom in denominations {
        let available = inventory.get(&denom).unwrap();

        if change >= denom && *available > 0 {
            let needed = change / denom;
            let use_count = needed.min(*available);

            if use_count > 0 {
                result.insert(denom, use_count);
                change -= denom * use_count;
            }
        }
    }
    if change == 0 {
        Ok(result)
    } else {
        Err("在庫不足のためお釣りを返せません".to_string())
    }
}

fn main() {
    let mut inventory = HashMap::new();
    inventory.insert(1000, 1);
    inventory.insert(500, 1);
    inventory.insert(100, 3);
    inventory.insert(10, 10);
    inventory.insert(1, 10);

    match calculate_change(1600, 2000, &inventory) {
        Ok(change) => println!("{:?}", change),
        Err(e) => println!("Error: {}", e),
    }
}
