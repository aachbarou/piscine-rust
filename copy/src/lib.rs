pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let  mut mytpl =  (c, 0.0, 0.0);
    mytpl.1 = (c as f64 ).exp();
   mytpl.2 =  (c.abs() as f64).ln();
    mytpl
}

pub fn str_function(a: String) -> (String, String) {
    let mut result_string = String::new();

    for c in a.chars() {
        if let Some(num) = c.to_digit(10) {
            if !result_string.is_empty() {
                result_string.push(' ');
            }
            let exp_str = (num as f64).exp().to_string();
            result_string.push_str(&exp_str);
        }
    }

    (a, result_string)
}
pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let exp_vec: Vec<f64> = b.iter()
                           .map(|&val| (val as f64).ln())
                           .collect();

    (b, exp_vec)
}