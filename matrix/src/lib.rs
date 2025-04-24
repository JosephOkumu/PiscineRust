use lalgebra_scalar::Scalar;

#[derive(Debug)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar<Item = T>> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(vec![vec![T::zero()]])
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        let mut matrix = Vec::with_capacity(row);
        for _ in 0..row {
            let mut row_vec = Vec::with_capacity(col);
            for _ in 0..col {
                row_vec.push(T::zero());
            }
            matrix.push(row_vec);
        }
        Matrix(matrix)
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut matrix = Vec::with_capacity(n);
        for i in 0..n {
            let mut row_vec = Vec::with_capacity(n);
            for j in 0..n {
                if i == j {
                    row_vec.push(T::one());
                } else {
                    row_vec.push(T::zero());
                }
            }
            matrix.push(row_vec);
        }
        Matrix(matrix)
    }
}