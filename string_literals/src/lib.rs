pub fn is_empty(v: &str) -> bool {
    v.len() == 0
}

pub fn is_ascii(v: &str) -> bool {
    for c in  v.chars() {
        if !c.is_ascii() {
            return false;
        }
    }
    true 
}

pub fn contains(v: &str, pat: &str) -> bool {
    if v.len() < pat.len() {
        return false;
    }
    for i in 0..=v.len() - pat.len() {
        if &v[i..i + pat.len()] == pat {
            return true;
        }
    }
    false
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
let mut  mytuple  =  ("", "");
    if index > v.len() {
        return mytuple;
    }
    mytuple.0 = &v[..index];
    mytuple.1 = &v[index..];
    mytuple
}

pub fn find(v: &str, pat: char) -> usize {
    let   mut x  = 0usize;
    for  (i , c ) in v.chars().enumerate() {
        if c  == pat {
            x  = i;
            break;
        }
    }
    x
}