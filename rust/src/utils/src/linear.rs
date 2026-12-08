use crate::matrix::Matrix;

pub fn gaussian_elimination(m: Matrix<f32>) -> Matrix<f32> {
    let mut pivot = 0;

    dbg!(&m);
    m.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_solution() {
        let m = Matrix::from_vecs(vec![
            vec![1.0, 1.0, -1.0, -2.0],
            vec![2.0, -1.0, 1.0, 5.0],
            vec![-1.0, 2.0, 2.0, 1.0],
        ]);

        let m = gaussian_elimination(m);

        assert_eq!(m[1][3], 1.0);
        assert_eq!(m[2][3], -1.0);
        assert_eq!(m[3][3], 2.0);
    }
}
