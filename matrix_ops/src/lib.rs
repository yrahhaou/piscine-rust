use std::ops::{Add, Sub};
use lalgebra_scalar::Scalar;

#[derive(Debug, PartialEq, Eq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar> Add for Matrix<T> {
    type Output = Option<self::Matrix<T>>;
    fn add(self, rh: Self) -> Self::Output {
        let mut res = Vec::new();
        if self.0.len() != rh.0.len(){
            return None;
        }else {
            for i in 0..self.0.len() {
                if self.0[i].len() != rh.0[i].len(){
                    return None;
                }
                let mut vec = Vec::new();
                for j in 0..self.0[i].len(){
                    vec.push(self.0[i][j] + rh.0[i][j]);
                }
                res.push(vec);
            }
            Some(Matrix(res))
        }
    }

}

impl<T: Scalar> Sub for Matrix<T> {
    type Output = Option<self::Matrix<T>>;

    fn sub(self, rh: Self) -> Self::Output {
        let mut res = Vec::new();
        if self.0.len() != rh.0.len() {
            return None;
        } else {
            for i in 0..self.0.len() {
                if self.0[i].len() != rh.0[i].len() {
                    return None;
                }
                let mut vec = Vec::new();
                for j in 0..self.0[i].len() {
                    vec.push(self.0[i][j] - rh.0[i][j]);
                }
                res.push(vec);
            }
            Some(Matrix(res))
        }
    }
}