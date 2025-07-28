use std::collections::HashMap;
pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut  big  =  0 ;
    for (key ,  value) in h {
        if  value  >  big  {
            big  =  value ; 
        }
    }
    big 
}