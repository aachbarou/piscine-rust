pub fn scytale_cipher(input: &str, columns: u32) -> String {
    let rows = (input.len() as f64 / columns as f64).ceil() as usize;
    let mut chars: Vec<char> = input.chars().collect();
    let mut rs: String = String::new();
    if  input.is_empty() { 
        return  "".to_string();
    }
    while chars.len() % columns as usize != 0 {
        chars.push(' ');
    }
    for col in 0..columns as usize {
        for row in 0..rows {
            let i = (row * columns as usize) + col;
            rs.push(chars[i]);
        }
    }
    rs.trim().to_string()
}