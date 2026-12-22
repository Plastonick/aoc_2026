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
