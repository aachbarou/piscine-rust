pub fn first_fifty_even_square() -> Vec<i32> {
    let  mut myvec  =  Vec::new();
    for i in 1..=50 {
        let  n  = (i * 2) * (i * 2);
        myvec.push(n);
    }
    myvec
}