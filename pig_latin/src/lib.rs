pub fn pig_latin(text: &str) -> String {
    let vowels = ['A', 'E', 'I', 'O', 'U'];

    if text.is_empty() {
        return String::new();
    }

    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();

    if vowels.contains(&chars[0].to_ascii_uppercase()) {
        return format!("{}ay", lower);
    }
    if chars.len() >= 3 {
        if !vowels.contains(&chars[0].to_ascii_uppercase())
            && chars[1] == 'q'
            && chars[2] == 'u'
        {
            let rest: String = chars[3..].iter().collect();
            let prefix: String = chars[0..3].iter().collect();
            return format!("{}{}ay", rest, prefix);
        }
    }
    let mut index = 0;
    while index < chars.len() {
        let c = chars[index];
        if vowels.contains(&c.to_ascii_uppercase()) {
            break;
        }
        index += 1;
    }
    let (prefix, rest) = chars.split_at(index);
    let prefix_str: String = prefix.iter().collect();
    let rest_str: String = rest.iter().collect();

    format!("{}{}ay", rest_str, prefix_str)
}
