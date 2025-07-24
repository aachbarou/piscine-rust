pub fn fibonacci(n: u32) -> u32 {

    if  n == 0 {
        return  0
    } 
    if  n== 1 {
        return  1 
    }

    let mut  fib_res  : u32 = 0 ;
    
    let mut  a : u32 =  0 ;
    let mut b : u32 = 1 ;
    for  _i in  2..=n {
        fib_res =  a + b ;
        a = b ;
        b = fib_res;
    }
    fib_res
}