use core::f64;

use rand::Rng;
#[derive(Clone)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub elements: Vec<Vec<f64>>,
}

impl Matrix {
    pub fn zeroes(rows: usize, cols: usize) -> Matrix {
        Matrix {
            rows,
            cols,
            elements: vec![vec![0.0; cols]; rows],
        }
    }

    pub fn dot_product(&mut self, other: &Matrix) -> Matrix {
        if self.rows != other.rows || self.cols != other.cols {
            panic!("cant do this");
        }

        let mut res = Matrix::zeroes(self.rows, self.cols);

        for i in 0..self.rows {
            for j in 0..self.cols {
                res.elements[i][j] = self.elements[i][j] + other.elements[i][j];
            }
        }
        res
    }

    pub fn random(rows: usize, cols: usize) -> Matrix {
        let mut rng = rand::rng(); // updated from `thread_rng`

        let mut res = Matrix::zeroes(rows, cols);
        for i in 0..rows {
            for j in 0..cols {
                // use random_range instead of gen_range
                res.elements[i][j] = rng.random_range(-1.0..=1.0);
            }
        }
        res
    }

    pub fn from(ele: Vec<Vec<f64>>) -> Matrix {
        let ret = Matrix {
            rows: ele.len(),
            cols: ele[0].len(),
            elements: ele,
        };
        ret
    }

    pub fn mul(&mut self, other: &Matrix) -> Matrix {
        if self.cols != other.rows {
            panic!("cant do this");
        }

        let mut ran = Matrix::zeroes(self.rows, other.cols);
        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum = sum + self.elements[i][k] * other.elements[k][j];
                }
                ran.elements[i][j] = sum;
            }
        }

        ran
    }

    pub fn add(&mut self, other: &Matrix) -> Matrix {
        if self.rows != other.rows || self.cols != other.cols {
            panic!("cant do this, check the order");
        }
        let mut ran = Matrix::zeroes(self.rows, self.cols);
        for i in 0..self.rows {
            for j in 0..self.cols {
                ran.elements[i][j] = self.elements[i][j] + other.elements[i][j];
            }
        }
        ran
    }

    pub fn sub(&mut self, other: &Matrix) -> Matrix {
        if self.rows != other.rows || self.cols != other.cols {
            panic!("cant do this, check the order");
        }
        let mut ran = Matrix::zeroes(self.rows, self.cols);
        for i in 0..self.rows {
            for j in 0..self.cols {
                ran.elements[i][j] = self.elements[i][j] - other.elements[i][j];
            }
        }
        ran
    }

    pub fn map(&self, function: &dyn Fn(f64) -> f64) -> Matrix {
        Matrix::from(
            (self.elements)
                .clone()
                .into_iter()
                .map(|row| row.into_iter().map(|value| function(value)).collect())
                .collect(),
        )
    }

    pub fn transpose(&self) -> Matrix {
        let mut res = Matrix::zeroes(self.cols, self.rows);

        for i in 0..self.rows {
            for j in 0..self.cols {
                res.elements[j][i] = self.elements[i][j];
            }
        }

        res
    } //    pub fn add1(A : &Matrix , B :Matrix) -> Matrix{
      //        let range = A.cols * A.rows;
      //        let mut ret = Matrix {
      //            rows: A.rows,
      //            cols: A.cols,
      //            elements: vec![0.0; range],
      //        };        for i in 1..range{
      //            ret.elements[i] = A.elements[i]+B.elements[i];
      //        }
      //        return ret;
      //    }
}
