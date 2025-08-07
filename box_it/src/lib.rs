pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    s.split_whitespace()
        .filter_map(|number| {
            let mut mul = 1;
            let mut num_str = number;

            if number.ends_with('k') {
                mul = 1000;
                num_str = &number[0..number.len() - 1];
            }
            if let Ok(n) = num_str.parse::<u32>() {
                Some(n * mul)
            } 
            else if let Ok(n_float) = num_str.parse::<f32>() {
                Some((n_float * mul as f32) as u32)
            } 
            else {
                None
            }
        })
        .map(Box::new)
        .collect()
}
pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut  myvec =   Vec::<u32>::new() ;
   // println!("{:?}" , a) ;
    for  bx  in  a  {
        myvec.push(*bx);
    }
    myvec
}
