pub fn initials(names: Vec<&str>) -> Vec<String> {
    let  mut result = Vec::new();
     for  name in  names { 
        let mut initials = String::new();
        let  mut  spaceadd =  true   ; 
        for part in name.split_whitespace() {
            if let Some(first_char) = part.chars().next() {
                initials.push(first_char);
                initials.push('.');
                if spaceadd {
                    initials.push(' ');
                } else {
                    spaceadd = true;
                }
            }
        }
        result.push(initials.trim().to_string());
     }
    result
}