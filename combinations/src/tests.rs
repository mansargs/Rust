use super::*;
#[test]
fn test_combinations_k_two() {
    let result = Combinations::generate(&[1, 2, 3, 4], 2);

    assert_eq!(
        result,
        vec![
            vec![1, 2],
            vec![1, 3],
            vec![1, 4],
            vec![2, 3],
            vec![2, 4],
            vec![3, 4],
        ]
    );
}

#[test]
fn test_combinations_k_one() {
    let result = Combinations::generate(&[1, 2, 3], 1);

    assert_eq!(result, vec![vec![1], vec![2], vec![3]]);
}

#[test]
fn test_combinations_k_zero() {
    let result = Combinations::generate(&[1, 2, 3], 0);

    assert_eq!(result, vec![vec![]]);
}

#[test]
fn test_k_greater_than_slice_length() {
    let result = Combinations::generate(&[1, 2, 3], 4);

    assert!(result.is_empty());
}

#[test]
fn test_empty_slice_k_zero() {
    let result: Vec<Vec<i32>> = Combinations::generate(&[], 0);

    assert_eq!(result, vec![vec![]]);
}

#[test]
fn test_empty_slice_k_one() {
    let result: Vec<Vec<i32>> = Combinations::generate(&[], 1);

    assert!(result.is_empty());
}

#[test]
fn test_k_equals_slice_length() {
    let result = Combinations::generate(&[1, 2, 3], 3);

    assert_eq!(result, vec![vec![1, 2, 3]]);
}

#[test]
fn test_combinations_with_strings() {
    let result = Combinations::generate(&["a", "b", "c"], 2);

    assert_eq!(
        result,
        vec![
            vec!["a", "b"],
            vec!["a", "c"],
            vec!["b", "c"],
        ]
    );
}

#[test]
fn test_single_element() {
    let result = Combinations::generate(&[42], 1);

    assert_eq!(result, vec![vec![42]]);
}