   use std::ops::{Add, Sub};
   
    struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>, 
}
impl Add for Matrix {
    type  Output  = Option<Matrix> ; 
    fn  add(self  ,  other : Matrix ) -> Option<Matrix> {
        if  self.rows != other.rows ||  self.cols !=  other.cols {
            return  None ;
        }
        let  mut  result = Matrix {
            rows: self.rows,
            cols: self.cols,
            data: vec![0.0; self.rows * self.cols],
        };
        for  i in  0..(self.rows * self.cols){
            result.data.push(self.data[i] + other.data[i]);  
        }
        Some(result)
    }
}


impl Sub for Matrix {
    type  Output  = Option<Matrix> ; 
     fn  sub(self  ,  other : Matrix ) -> Option<Matrix> {
        if  self.rows != other.rows ||  self.cols !=  other.cols {
            return  None ;
        }
        let  mut  result = Matrix {
            rows: self.rows,
            cols: self.cols,
            data: vec![0.0; self.rows * self.cols],
        };
        for  i in  0..(self.rows * self.cols){
            result.data.push(self.data[i] - other.data[i]);  
        }
        Some(result)
    }
}
