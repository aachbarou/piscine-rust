pub fn rotate(input: &str, key: i8) -> String {
    input.chars().map(|c| {
        match c {
            'a'..='z' => {
                let offset = c as i16 - 'a' as i16;
                let rotated = (offset + key as i16) % 26;
                let wrapped = if rotated < 0 { rotated + 26 } else { rotated };
                (wrapped as u8 + b'a') as char
            },
            'A'..='Z' => {
                let offset = c as i16 - 'A' as i16;
                let rotated = (offset + key as i16) % 26;
                let wrapped = if rotated < 0 { rotated + 26 } else { rotated };
                (wrapped as u8 + b'A') as char
            },
            _ => c, 
        }
    }).collect()
}
