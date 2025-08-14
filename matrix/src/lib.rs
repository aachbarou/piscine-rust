pub trait Scalar: Copy + std::fmt::Debug {
	fn zero() -> Self;
	fn one() -> Self;
}

impl Scalar for u32 {
	fn zero() -> Self { 0 }
	fn one() -> Self { 1 }
}

impl Scalar for i32 {
	fn zero() -> Self { 0 }
	fn one() -> Self { 1 }
}

impl Scalar for f64 {
	fn zero() -> Self { 0.0 }
	fn one() -> Self { 1.0 }
}

#[derive(Debug, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar> Matrix<T> {
	pub fn new() -> Matrix<T> {
		Matrix(vec![vec![T::zero()]])
	}
	pub fn zero(row: usize, col: usize) -> Matrix<T> {
		Matrix(vec![vec![T::zero(); col]; row])
	}
	pub fn identity(n: usize) -> Matrix<T> {
		let mut data = Vec::with_capacity(n);
		for i in 0..n {
			let mut row_vec = Vec::with_capacity(n);
			for j in 0..n {
				if i == j {
					row_vec.push(T::one());
				} else {
					row_vec.push(T::zero());
				}
			}
			data.push(row_vec);
		}
		Matrix(data)
	}
}