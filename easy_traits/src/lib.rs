#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) ;

    fn append_number(&mut self, nb_to_append: f64);

    fn remove_punctuation_marks(&mut self);
}

impl AppendStr for StringValue {
     fn append_str(&mut self, str_to_append: String){
        let mut new_string = self.value.clone();
        new_string.push_str(&str_to_append);
       // println!("{}",new_string);
        self.value = new_string
     }
         fn remove_punctuation_marks(&mut self) {
            let mut new_string = self.value.clone().chars().filter(|c| !c.is_ascii_punctuation()).collect();
            self.value =  new_string
         }
          fn append_number(&mut self, nb_to_append: f64){
            let mut new_string = self.value.clone();
        new_string.push_str(&nb_to_append.to_string());
        self.value = new_string
          }
}