pub fn stars(n: u32) -> String {
    let mut  stars  =  String::new();
    let n2 = 2_u32.pow(n);
    for _ in   0..n2{
        
        stars.push('*')
    }
    
    stars
}