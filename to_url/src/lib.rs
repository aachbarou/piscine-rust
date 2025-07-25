pub fn to_url(s: &str) -> String {
    let  mys = String::new();
    for c in  s.chars() {
        if  c == ' ' {
            mys.push("%20") ;
            continue ;
        }
        mys.push(c) ;
    }
mys
}