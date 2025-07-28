use std::collections::HashMap;
pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut map = HashMap::new();
    for  char  in  s1.chars()  { 
          map.entry(char).or_insert(0) ;
    }
    for  char  in  s2.chars()  { 
          if  !map.get(&char).is_some() {
            return false ;
          }
    } 
    true 
 }