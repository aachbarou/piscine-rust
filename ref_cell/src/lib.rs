use std::rc::Rc;
use std::cell::RefCell;
#[derive(Debug)]
pub struct Tracker{
    pub messages: RefCell<Vec<String>>,
    pub value: usize,
    pub max: usize,
}
impl Tracker {
     pub fn new(max: usize) -> Self {
        Tracker {
            messages:  RefCell::new(Vec::new()), 
            value: 0,
            max,
        }
    }
   pub fn set_value(&mut self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);
        
        if count > self.max {
            let   mut  oldmsj  = self.messages.borrow().clone();
            oldmsj.push(String::from("Error: You can't go over your quota!"));
            *self.messages.borrow_mut() =  oldmsj.clone() ;
            
        } else {
            self.value = count;
            let percentage = (count as f64 / self.max as f64) * 100.0;
            if percentage > 70.0 {
             let  mut   oldmsj  = self.messages.borrow().clone();
                  oldmsj.push(String::from(format!("Warning: You have used up over {:.0}% of your quota!", percentage)));
                *self.messages.borrow_mut() =  oldmsj.clone() ;
            }
        }
    }
 pub fn peek(&mut self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);
        let percentage = (count as f64 / self.max as f64) * 100.0;
        let    mut oldmsj  = self.messages.borrow().clone();
        oldmsj.push(String::from(format!("Info: This value would use {:.0}% of your quota", percentage)));
        *self.messages.borrow_mut() =  oldmsj.clone() ;
    }
}