pub fn search(array: &[i32], key: i32) -> Option<usize> {
    for  (i  , elem)  in  array.iter().enumerate().rev(){ 
        if  *elem  ==  key {
             return  Some(i)
        }
    }
    None 
}
