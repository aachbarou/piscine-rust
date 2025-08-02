 
use std::collections::HashMap;
pub  fn  score(str  : &str) -> i32  {
       let mut map = HashMap::new();

    let groups = [
        ("AEIOULNRST", 1),
        ("DG", 2),
        ("BCMP", 3),
        ("FHVWY", 4),
        ("K", 5),
        ("JX", 8),
        ("QZ", 10),
    ];

    for (letters, value) in groups {
        for ch in letters.chars() {
            map.insert(ch, value);
            map.insert(ch.to_ascii_lowercase(), value);
        }
    }
    let  mut  total = 0  ; 
    for ch in str.chars() {
        if let Some(&val) = map.get(&ch) {
            total += val;
        }
    }

    total
}