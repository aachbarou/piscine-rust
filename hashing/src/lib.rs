use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let sum: i32 = list.iter().sum();
    let count = list.len();
    sum as f64 / count as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut sorted = list.to_vec();
    sorted.sort();
    let len = sorted.len();
    if len % 2 == 0 {
        (sorted[len / 2 - 1] + sorted[len / 2]) / 2
    } else {
        sorted[len / 2]
    }
}
pub fn mode(list: &[i32]) -> i32 {
    let mut max_count = 0;
    let mut mode_value = list[0];

    for i in 0..list.len() {
        let mut count = 0;
        for j in 0..list.len() {
            if list[j] == list[i] {
                count += 1;
            }
        }
        if count > max_count {
            max_count = count;
            mode_value = list[i];
        }
    }

    mode_value
}