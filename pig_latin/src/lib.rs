pub fn pig_latin(text: &str) -> String {
    let vowels = ['A', 'E', 'I', 'O', 'U', 'Y'];
    let consonants = [
        'P', 'B', 'T', 'D', 'K', 'G', 'F', 'V', 'S', 'Z', 'M', 'N'
    ];
    let mut chars = text.chars();
    let first_char = match chars.next() {
        Some(c) => c,
        None => return String::new(), 
    };
    let first_upper = first_char.to_ascii_uppercase(); 
    let rest: String = chars.collect(); 

    if vowels.contains(&first_upper) {
        format!("{}ay", text)
    } else if consonants.contains(&first_upper) {
        format!("{}{}ay", rest, first_char)
    } else {
        text.to_string()
    }
}
