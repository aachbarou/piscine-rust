pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut vec : Vec<char> = s1.chars().collect();
    let mut vec2 : Vec<char> = s2.chars().collect();
    
    vec.sort_unstable();
    vec2.sort_unstable();
    vec == vec2 
 }