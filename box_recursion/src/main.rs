use box_recursion::*;

fn main() {
    let mut list = WorkEnvironment::new();

    list.add_worker("Marie", "CEO");
    list.add_worker("Monica", "Manager");
    list.add_worker("Ana", "Normal Worker");
    list.add_worker("Alice", "Normal Worker");

    println!("{:#?}", list);

    println!("{:?}", list.last_worker());

    list.remove_worker();
    list.remove_worker();
    list.remove_worker();

    println!("{:?}", list);

    list.remove_worker();

    println!("{:?}", list);
}


// use std::rc::Rc;
// use std::mem;
// // use std::cell::RefCell;
// pub enum List {
//     Cons(i32, String ), 
//     Nil,
    
// }
// fn   main(){ 
//     let  st =  List:: Cons(2  , String::from(""));
//     let string_in_enum = match &st {
//         List::Cons(_, s) => s,
//         _ => panic!("Expected Cons"),
//     };
//  //   let  st2  = Rc::new(st.clone()) ;
//     // let st  = Rc::new(String::from("ahmed"));
//     // let  st2  = Rc::clone(&st.clone());
//     println!("{} " ,  string_in_enum.capacity() + string_in_enum.len())
// }