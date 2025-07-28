use std::collections::HashMap;


pub fn word_frequency_counter<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut map = HashMap::new();
    for &word in words {
        *map.entry(word).or_insert(0) += 1;
    }

    map
}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    let mut  num  =  0 ;
    for (key, value) in frequency_count {
    num +=1
}
num 
}