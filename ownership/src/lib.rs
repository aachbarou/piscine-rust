pub fn first_subword(mut s: String) -> String {
    let  mut  first_subword = String::new();  
    for  (i  , c ) in  s.chars().enumerate() {
        if c.is_uppercase() && i != 0 || c == '_' || c == '-' {
            break;
        }
        first_subword.push(c);
    }
    first_subword
}