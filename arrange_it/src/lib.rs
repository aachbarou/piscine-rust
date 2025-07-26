pub fn arrange_phrase(phrase: &str) -> String {
    let  mut  str2 : Vec<&str> = phrase.split_whitespace().collect();
    let  mut str3  : Vec<String> = Vec::new();
    let  mut  numbers : Vec<usize> = Vec::new(); 
    for  word in str2.iter_mut() {
        let mut nword  : String = String::new();
        for  char in  word.chars() {
            if char.is_ascii_digit() {
                numbers.push(char.to_digit(10).unwrap() as usize);
                continue;
            }
            nword.push(char);
        }
        // println!("word: {}, nword: {}", word, nword);
        str3.push(nword);
    }
    // println!("numbers: {:?}", numbers);
    // println!("str3: {:?}", str3);
    if numbers.len() == 0 {
        return "".to_string();
    }
    let mut result: Vec<String> = vec!["".to_string(); numbers.len()];
    for (i, num) in numbers.iter().enumerate() {
        if *num > 0 && *num <= str3.len() {
            result[*num - 1] = str3[i].clone();
        }
    }
    result.join(" ")
}