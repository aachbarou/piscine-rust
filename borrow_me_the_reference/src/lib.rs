pub fn delete_and_backspace(s: &mut String) {
    let  mut  nstr  = String::new();
    let  mut  skip  = 0 ; 
    for  c in s.chars() {
       if  c == '-' {
        nstr.pop();
       }else  if  c == '+' {
        skip += 1;
       }else  if  skip > 0 {
        skip -= 1;
       }else  {
        nstr.push(c);
       }
    }
    *s = nstr;
}

pub fn do_operations(v: &mut [String]) {
    for s in v.iter_mut() {
       let mut  nums =  (0, 0);
        let  mut  parts  : Vec<&str> ;
        let  mut  oper = '+';
       if s.contains('+'){
              parts = s.split('+').collect();
       }else  {
                parts = s.split('-').collect();
                oper = '-';
       }
      
       for (i , op)  in parts.iter().enumerate(){
        if  i  == 0 {
             nums.0  = op.parse::<i32>().unwrap_or(0);
        }
        else if  i  == 1 {
             nums.1  = op.parse::<i32>().unwrap_or(0);
        }
       }
        if  oper == '+' {
            *s = (nums.0 + nums.1).to_string();
        } else {
            *s = (nums.0 - nums.1).to_string();
        }
    }  

       
}