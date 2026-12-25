pub mod template;

// Use this file to add helper functions and additional modules.

/// Transposes a rectangular matrix, turning rows into columns.
///
/// Panics if a row is shorter than the first row.
pub fn transpose<T: Clone>(matrix: &[Vec<T>]) -> Vec<Vec<T>> {
    let cols = matrix.first().map_or(0, Vec::len);

    (0..cols)
        .map(|col| matrix.iter().map(|row| row[col].clone()).collect())
        .collect()
}

/// Rotates a rectangular matrix 90 degrees clockwise.
///
/// Panics if a row is shorter than the first row.
pub fn rotate_clockwise<T: Clone>(matrix: &[Vec<T>]) -> Vec<Vec<T>> {
    let cols = matrix.first().map_or(0, Vec::len);

    (0..cols)
        .map(|col| matrix.iter().rev().map(|row| row[col].clone()).collect())
        .collect()
}

/// Pivots smaller than this are treated as zero, because repeated subtraction
/// leaves tiny rounding errors where exact arithmetic would give 0.
const EPSILON: f64 = 1e-9;

/// Solves a system of linear equations by Gauss-Jordan elimination.
///
/// Each row is one equation: the first `unknowns` columns are the coefficients
/// and every column after that is a right-hand side. Having several right-hand
/// sides solves e.g. x and y together when they share the same coefficients.
///
/// Returns one entry per unknown, in column order, holding its value for each
/// right-hand side, or `None` if the equations don't pin that unknown down.
/// The number of equations doesn't need to match the number of unknowns.
///
/// Contradictory equations are not detected.
///
/// The matrix is left in reduced row echelon form.
/// See <https://en.wikipedia.org/wiki/Gaussian_elimination>
pub fn gaussian_elimination(matrix: &mut [Vec<f64>], unknowns: usize) -> Vec<Option<Vec<f64>>> {
    let mut solutions = vec![None; unknowns];
    let pivots = reduce(matrix, unknowns);

    for (row, &pivot_col) in matrix.iter().zip(&pivots) {
        // Any other coefficient left in the row means this unknown still
        // depends on a free one, so it has no single value.
        let is_determined = row[..unknowns]
            .iter()
            .enumerate()
            .all(|(col, value)| col == pivot_col || value.abs() < EPSILON);

        if is_determined {
            solutions[pivot_col] = Some(row[unknowns..].to_vec());
        }
    }

    solutions
}

/// Reduces the matrix in place, returning the pivot column of each leading row.
fn reduce(matrix: &mut [Vec<f64>], unknowns: usize) -> Vec<usize> {
    let mut pivots = Vec::new();

    for col in 0..unknowns {
        let pivot_row = pivots.len();

        // Swapping in the largest value avoids dividing by zero and keeps
        // rounding errors small.
        let Some(best) = (pivot_row..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
        else {
            break;
        };

        // No remaining equation constrains this unknown, so it is free.
        if matrix[best][col].abs() < EPSILON {
            continue;
        }

        matrix.swap(pivot_row, best);
        eliminate(matrix, pivot_row, col);
        pivots.push(col);
    }

    pivots
}

/// Scales the pivot to 1, then clears its column from every other row.
fn eliminate(matrix: &mut [Vec<f64>], pivot_row: usize, col: usize) {
    let scale = matrix[pivot_row][col];
    let pivot: Vec<f64> = matrix[pivot_row].iter().map(|v| v / scale).collect();

    matrix
        .iter_mut()
        .enumerate()
        .filter(|(i, row)| *i != pivot_row && row[col] != 0.0)
        .for_each(|(_, row)| {
            let factor = row[col];
            row.iter_mut()
                .zip(&pivot)
                .for_each(|(value, p)| *value -= factor * p);
        });

    matrix[pivot_row] = pivot;
}

#[cfg(test)]
mod tests {
    use super::gaussian_elimination;

    #[test]
    fn solution_satisfies_the_original_equations() {
        let original = vec![
            vec![1.5, 2.0, 1.0, -1.0, -2.0, 1.0, 1.0],
            vec![3.0, 3.0, -1.0, 16.0, 18.0, 1.0, 1.0],
            vec![1.0, 1.0, 3.0, -2.0, -6.0, 1.0, 1.0],
            vec![1.0, 1.0, 99.0, 19.0, 2.0, 1.0, 1.0],
            vec![1.0, -2.0, 16.0, 1.0, 9.0, 10.0, 1.0],
            vec![1.0, 3.0, 1.0, -5.0, 1.0, 1.0, 95.0],
        ];

        let solution: Vec<f64> = gaussian_elimination(&mut original.clone(), 6)
            .into_iter()
            .map(|values| values.unwrap()[0])
            .collect();

        // Substituting back in avoids comparing against rounded constants.
        original.iter().for_each(|row| {
            let total: f64 = row.iter().zip(&solution).map(|(a, x)| a * x).sum();
            assert!((total - row[6]).abs() < 1e-6, "{total} != {}", row[6]);
        });
    }

    #[test]
    fn swaps_rows_when_the_diagonal_is_zero() {
        // y = 2, x = 3
        let mut matrix = vec![vec![0.0, 1.0, 2.0], vec![1.0, 0.0, 3.0]];

        assert_eq!(
            gaussian_elimination(&mut matrix, 2),
            vec![Some(vec![3.0]), Some(vec![2.0])]
        );
    }

    #[test]
    fn solves_what_it_can_when_there_are_too_few_equations() {
        // a - b = 1 leaves a and b free, but c = 5 is still known
        let mut matrix = vec![vec![1.0, -1.0, 0.0, 1.0], vec![0.0, 0.0, 1.0, 5.0]];

        assert_eq!(
            gaussian_elimination(&mut matrix, 3),
            vec![None, None, Some(vec![5.0])]
        );
    }

    #[test]
    fn solves_several_right_hand_sides_at_once() {
        // a = (10, 20), b - a = (1, -2)
        let mut matrix = vec![vec![1.0, 0.0, 10.0, 20.0], vec![-1.0, 1.0, 1.0, -2.0]];

        assert_eq!(
            gaussian_elimination(&mut matrix, 2),
            vec![Some(vec![10.0, 20.0]), Some(vec![11.0, 18.0])]
        );
    }
}
