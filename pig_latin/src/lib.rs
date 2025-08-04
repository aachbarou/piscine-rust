pub fn pig_latin(text: &str) -> String {
    let vowels = ['A', 'E', 'I', 'O', 'U'];
    let mut chars = text.chars().collect::<Vec<char>>();

    if chars.is_empty() {
        return String::new();
    }
    let lower_chars: Vec<char> = text.to_lowercase().chars().collect();

    if vowels.contains(&chars[0].to_ascii_uppercase()) {
        return format!("{}ay", text);
    }
    let mut index = 0;
    while index < lower_chars.len() {
        let c = lower_chars[index];
        if vowels.contains(&c.to_ascii_uppercase()) {
            if index > 0 && lower_chars.get(index - 1) == Some(&'q') && c == 'u' {
                index += 1;
            }
            break;
        }
        index += 1;
    }
    let (prefix, rest) = lower_chars.split_at(index);
    let result = format!(
        "{}{}ay",
        rest.iter().collect::<String>(),
        prefix.iter().collect::<String>()
    );

    result
}
