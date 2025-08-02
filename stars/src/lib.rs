pub fn stars(n: u32) -> String {
    let mut  stars  =  String::new();
    let  n2 =  n * n ;
    if n <= 1  {
        stars.push('*');
    }
    for _ in   0..n2{
        
        stars.push('*')
    }
    
    stars
}