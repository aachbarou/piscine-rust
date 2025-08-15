  use std::ops::{Add, Sub};
#[derive(Debug ,  PartialEq)]
pub struct Matrix(pub Vec<Vec<i64>>);



impl Add for Matrix {
    type Output = Option<Matrix>;

    fn add(self, other : Matrix) -> Self::Output {
        let rows = self.0.len();
        if rows == 0 {
            return Some(Matrix(vec![]));
        }

        let cols = self.0[0].len();
        if cols == 0 {
            return Some(Matrix(vec![vec![]]));
        }
        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let mut result_data = Vec::with_capacity(rows);
        for i in 0..rows {
            let mut row = Vec::with_capacity(cols);
            for j in 0..cols {
                row.push(self.0[i][j] + other.0[i][j]);
            }
            result_data.push(row);
        }

        Some(Matrix(result_data))
    }
}



impl Sub  for Matrix {
    type Output = Option<Matrix>;

    fn sub (self, other: Matrix) -> Self::Output {
        let rows = self.0.len();
        if rows == 0 {
            return Some(Matrix(vec![]));
        }

        let cols = self.0[0].len();
        if cols == 0 {
            return Some(Matrix(vec![vec![]]));
        }

        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let mut result_data = Vec::with_capacity(rows);
        for i in 0..rows {
            let mut row = Vec::with_capacity(cols);
            for j in 0..cols {
                row.push(self.0[i][j] - other.0[i][j]);
            }
            result_data.push(row);
        }

        Some(Matrix(result_data))
    }
}
