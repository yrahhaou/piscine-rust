mod lalgebra_scalar;
pub use lalgebra_scalar::*;
#[derive(Eq, PartialEq, Debug)]

pub struct Matrix<T>(pub Vec<Vec<T>>);

impl <T: Scalar> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(Vec::new())
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        Matrix(vec![vec![T::zero(); col]; row])
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut res = Vec::new();
        for i in 0..n{
            res.push(vec![T::zero(); n]);
            res[i][i] = T::one()
        }
        Matrix(res)
    }
}