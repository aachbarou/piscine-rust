pub fn stars(n: u32) -> String {
    let mut  stars  =  String::new();
    let  n2 =  n * n ;
    for _ in   0..=n2 {
        stars.push('*')
    }
    stars
}