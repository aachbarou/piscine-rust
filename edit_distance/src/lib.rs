pub fn edit_distance(source: &str, target: &str) -> usize {
    let source_chars: Vec<char> = source.chars().collect();
    let target_chars: Vec<char> = target.chars().collect();
    let m = source_chars.len();
    let n = target_chars.len();
    let mut my_vec = vec![vec![0; n + 1]; m + 1];
    for i in 0..=m {
        my_vec[i][0] = i;
    }
    for j in 0..=n {
        my_vec[0][j] = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            if source_chars[i - 1] == target_chars[j - 1] {
                my_vec[i][j] = my_vec[i - 1][j - 1];
            } else {
                my_vec[i][j] = 1 + std::cmp::min(
                    my_vec[i - 1][j - 1],
                    std::cmp::min(my_vec[i][j - 1], my_vec[i - 1][j]),
                );
            }
        }
    }

    my_vec[m][n]
}