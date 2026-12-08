#[derive(Debug, Clone)]
pub struct Matrix<T>(Vec<Vec<T>>);

impl<T: Clone> Matrix<T> {
    pub fn new(rows: usize, columns: usize, default: T) -> Self {
        Self(vec![vec![default; columns]; rows])
    }

    pub fn from_vecs(vs: Vec<Vec<T>>) -> Self {
        // TODO: Check same dimensions

        Self(vs)
    }
}

impl<T> Matrix<T> {
    pub fn swap(&mut self, i: usize, j: usize) {
        self.0.swap(i, j);
    }
}

impl<T: Default + Clone> Matrix<T> {
    pub fn default(rows: usize, columns: usize) -> Self {
        Self(vec![vec![T::default(); columns]; rows])
    }
}

impl<T> std::ops::Index<usize> for Matrix<T> {
    type Output = Vec<T>;

    fn index(&self, row: usize) -> &Self::Output {
        &self.0[row]
    }
}

impl<T> std::ops::IndexMut<usize> for Matrix<T> {
    fn index_mut(&mut self, row: usize) -> &mut Self::Output {
        &mut self.0[row]
    }
}

impl<T> std::ops::Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (row, column): (usize, usize)) -> &Self::Output {
        &self.0[row][column]
    }
}

impl<T> std::ops::IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut Self::Output {
        &mut self.0[row][column]
    }
}
