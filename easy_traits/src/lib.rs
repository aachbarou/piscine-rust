#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> Self;

    fn append_number(&mut self, nb_to_append: f64) -> Self;

    fn remove_punctuation_marks(&mut self) -> Self;
}

impl AppendStr for StringValue {
     fn append_str(&mut self, str_to_append: String) -> Self {
        let mut new_string = self.value.clone();
        new_string.push_str(&str_to_append);
        
        StringValue {
            value: new_string
        }
     }
         fn remove_punctuation_marks(&mut self) -> Self {
            let mut new_string = self.value.clone().chars().filter(|c| !c.is_ascii_punctuation()).collect();
                StringValue {
                    value: new_string
                }
         }
          fn append_number(&mut self, nb_to_append: f64) -> Self{
            let mut new_string = self.value.clone();
        new_string.push_str(&nb_to_append.to_string());
        StringValue {
            value: new_string
        }
          }
}