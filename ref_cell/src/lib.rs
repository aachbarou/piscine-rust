use std::rc::Rc;
use std::cell::RefCell;
#[derive(Debug)]
pub struct Tracker{
    pub messages: RefCell<Vec<String>>,
    pub value: RefCell<usize>,
    pub max: usize,
}
impl Tracker {
     pub fn new(max: usize) -> Self {
        Tracker {
            messages:  RefCell::new(Vec::new()), 
            value: RefCell::new(0),
            max,
        }
    }
   pub fn set_value(&self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);
        if count > self.max {
            let   mut  oldmsj  = self.messages.borrow().clone();
            oldmsj.push(String::from("Error: You can't go over your quota!"));
            *self.messages.borrow_mut() =  oldmsj.clone() ;
            
        } else {
            *self.value.borrow_mut() = count;
            let percentage = ((count as f64 * 100.0) / self.max as f64).floor();
            if percentage > 70.0  {
             let  mut   oldmsj  = self.messages.borrow().clone();
                  oldmsj.push(String::from(format!("Warning: You have used up over {:.0}% of your quota!", percentage)));
                *self.messages.borrow_mut() =  oldmsj.clone() ;
            }
        }
    }
 pub fn peek(&self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);
        let percentage = ((count as f64 * 100.0) / self.max as f64).floor();
        let    mut oldmsj  = self.messages.borrow().clone();
        oldmsj.push(String::from(format!("Info: This value would use {:.0}% of your quota", percentage)));
        *self.messages.borrow_mut() =  oldmsj.clone() ;
    }
}