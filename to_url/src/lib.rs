pub fn to_url(s: &str) -> String {
    let  mut mys = String::new();
    for c in  s.chars() {
        if  c == ' ' {
            mys.push_str("%20") ;
            continue ;
        }
        mys.push(c) ;
    }
mys
}