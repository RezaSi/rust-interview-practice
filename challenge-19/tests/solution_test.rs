use challenge_19::{filter_even, find_max, remove_duplicates, reverse_in_place, reverse_slice};

#[test]
fn find_max_of_an_empty_slice_is_none() {
    assert_eq!(find_max(&[]), None);
}

#[test]
fn find_max_of_several_numbers() {
    assert_eq!(find_max(&[42]), Some(42));
    assert_eq!(find_max(&[3, 1, 4, 1, 5, 9, 2, 6]), Some(9));
    assert_eq!(find_max(&[1, 9, 3, 9, 5]), Some(9));
}

#[test]
fn find_max_with_negative_numbers() {
    assert_eq!(find_max(&[-3, -1, -4, -1, -5, -9, -2, -6]), Some(-1));
    assert_eq!(find_max(&[-3, 1, -4, 1, -5, 9, -2, 6]), Some(9));
    assert_eq!(find_max(&[i32::MIN, i32::MIN]), Some(i32::MIN));
}

#[test]
fn remove_duplicates_keeps_the_first_occurrence() {
    assert_eq!(
        remove_duplicates(&[3, 1, 4, 1, 5, 9, 2, 6]),
        [3, 1, 4, 5, 9, 2, 6]
    );
    assert_eq!(remove_duplicates(&[1, 2, 3, 1, 2, 3]), [1, 2, 3]);
    assert_eq!(remove_duplicates(&[5, -5, 5, -5]), [5, -5]);
}

#[test]
fn remove_duplicates_edge_cases() {
    assert_eq!(remove_duplicates(&[]), Vec::<i32>::new());
    assert_eq!(remove_duplicates(&[1, 2, 3, 4, 5]), [1, 2, 3, 4, 5]);
    assert_eq!(remove_duplicates(&[1, 1, 1, 1, 1]), [1]);
    assert_eq!(remove_duplicates(&[1, 1, 2, 2, 3, 3]), [1, 2, 3]);
}

#[test]
fn reverse_slice_returns_a_new_vector() {
    let numbers = [1, 2, 3, 4, 5];

    let reversed = reverse_slice(&numbers);

    assert_eq!(reversed, [5, 4, 3, 2, 1]);
    assert_eq!(numbers, [1, 2, 3, 4, 5], "the input is only borrowed");
}

#[test]
fn reverse_slice_edge_cases() {
    assert_eq!(reverse_slice(&[]), Vec::<i32>::new());
    assert_eq!(reverse_slice(&[42]), [42]);
    assert_eq!(reverse_slice(&[1, 2, 3, 4]), [4, 3, 2, 1]);
    assert_eq!(reverse_slice(&[1, 2, 2, 3, 1]), [1, 3, 2, 2, 1]);
}

#[test]
fn reverse_in_place_changes_the_slice_itself() {
    let mut odd = vec![1, 2, 3, 4, 5];
    reverse_in_place(&mut odd);
    assert_eq!(odd, [5, 4, 3, 2, 1]);

    let mut even = [10, 20, 30, 40];
    reverse_in_place(&mut even);
    assert_eq!(even, [40, 30, 20, 10]);

    let mut part = [1, 2, 3, 4, 5, 6];
    reverse_in_place(&mut part[1..4]);
    assert_eq!(part, [1, 4, 3, 2, 5, 6], "works on any part of a slice");

    let mut empty: [i32; 0] = [];
    reverse_in_place(&mut empty);
}

#[test]
fn filter_even_keeps_even_numbers() {
    assert_eq!(filter_even(&[1, 2, 3, 4, 5, 6]), [2, 4, 6]);
    assert_eq!(filter_even(&[2, 4, 6, 8, 10]), [2, 4, 6, 8, 10]);
    assert_eq!(filter_even(&[1, 3, 5, 7, 9]), Vec::<i32>::new());
    assert_eq!(filter_even(&[]), Vec::<i32>::new());
}

#[test]
fn filter_even_with_zero_and_negatives() {
    assert_eq!(filter_even(&[0, 1, 2, 3]), [0, 2]);
    assert_eq!(filter_even(&[-1, -2, -3, -4]), [-2, -4]);
    assert_eq!(filter_even(&[i32::MIN, i32::MAX]), [i32::MIN]);
}
