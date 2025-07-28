pub fn capitalize_first(input: &str) -> String {
    let  mut  res = String::new(); 
    for  (i , char )  in input.to_string().chars().enumerate(){
        if  i  ==  0  {
            res.push(char.to_uppercase().next().unwrap());
        }
        else {
            res.push(char);
        }
    }
    res 
    //input.to_string().to_uppercase()
}

pub fn title_case(input: &str) -> String {
    let  mut  cap  = false  ; 
    let mut  res  = String::new();
    for  (i  ,  char) in  input.to_string().chars().enumerate(){
        if  i == 0  ||  cap   {
            res.push(char.to_uppercase().next().unwrap())
        }else {
            res.push(char) ;
        }
        if  char  == ' ' || char  == '\t'  {
            cap  = true  ; 
        }else  { 
            cap  = false ; 
        }
        
     }
    res 
}

pub fn change_case(input: &str) -> String {
     let mut  res  =  String::new(); 
     for  cha in input.to_string().chars() {
        if  cha.is_lowercase() {
            res.push(cha.to_uppercase().next().unwrap());
        }else {
            res.push(cha.to_lowercase().next().unwrap());
        }
     } 
        res 
}