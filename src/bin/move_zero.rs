fn move_zero(nums: &mut Vec<i32>) {
    let mut index = 0;

    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums.swap(index, i);
            index += 1;
        }
    }
}

fn remove_zero(nums: &mut Vec<i32>) {
    let mut index = 0;
    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums.swap(index, i);
            index += 1;
        }
    }
    nums.truncate(index);
    // nums.retain(|&x| x != 0);
}
fn main() {
    let mut nums = vec![0, 1, 0, 3, 12];
    move_zero(&mut nums);
    println!("{:?}", nums);

    let mut nums_remove = vec![0, 1, 0, 3, 12];
    remove_zero(&mut nums_remove);
    println!("{:?}", nums_remove);
}
