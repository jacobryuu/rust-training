fn merge_intervals_by_last(mut intervals: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    if intervals.is_empty() {
        return vec![];
    }
    intervals.sort_by_key(|k| k[0]);

    let mut result: Vec<[i32; 2]> = Vec::new();

    result.push(intervals[0]);

    for i in 1..intervals.len() {
        let last = result.last_mut().unwrap();
        if last[1] >= intervals[i][0] {
            last[1] = last[1].max(intervals[i][1]);
        } else {
            result.push(intervals[i]);
        }
    }

    result
}

fn merge_intervals_by_next(mut intervals: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    if intervals.is_empty() {
        return vec![];
    }
    intervals.sort_by_key(|k| k[0]);

    let mut result: Vec<[i32; 2]> = Vec::new();
    let mut current = intervals[0];

    for i in 1..intervals.len() {
        let mut next = intervals[i];

        if current[1] >= next[0] {
            current[1] = current[1].max(next[1]);
        } else {
            result.push(current);

            current = next;
        }
    }

    result.push(current);
    result
}

fn main() {
    let intervals = vec![[5, 10], [1, 3], [8, 12]];

    let result = merge_intervals_by_last(intervals);
    println!("{:?}", result);
}
