pub struct Student(pub u32, pub String, pub String);
pub fn id(student: &Student) -> u32 {
     let id    =  student.0 ;
    id 
}

pub fn first_name(student: &Student) -> &str {
    let firstname   =  student.1.as_str();
    firstname
}

pub fn last_name(student: &Student) -> &str {
     let lastname    =  student.2.as_str();
        lastname
}