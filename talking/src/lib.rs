pub fn talking(s: &str) -> &str {
    let mut  kayghwt  = false  ; 
    let  mut  swel  =  false   ; 
    let mut  khawi  = false  ;
     kayghwt  = wax_kayghwt(&s);
     swel = s.chars().last() == Some('?');
     khawi = s.trim().is_empty();
    if khawi {
        "Just say something!"
    } else if kayghwt && swel {
        "Quiet, I am thinking!"
    } else if kayghwt {
        "There is no need to yell, calm down!"
    } else if swel {
        "Sure."
    } else {
        "Interesting"
    }
 }
 fn wax_kayghwt(s: &str) -> bool {
    let letters: String = s.chars().filter(|c| c.is_alphabetic()).collect();

    !letters.is_empty() && letters.chars().all(|c| c.is_uppercase())
}
