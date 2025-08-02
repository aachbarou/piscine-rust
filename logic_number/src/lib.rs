pub fn number_logic(num: u32) -> bool {
    let num_str = num.to_string();
    let len = num_str.len() as u32;

    let mut sum = 0;
    for ch in num_str.chars() {
        let digit = ch.to_digit(10).expect("Not a digit");
        sum += digit.pow(len);
    }

    sum == num
}
