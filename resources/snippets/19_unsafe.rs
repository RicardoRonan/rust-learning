fn first(data: &[i32]) -> Option<i32> {
    data.first().copied()
}

/// # Safety
///
/// `index` must be less than `data.len()`.
unsafe fn at(data: &[i32], index: usize) -> i32 {
    unsafe { *data.get_unchecked(index) }
}

fn main() {
    let data = [10, 20, 30];
    assert_eq!(first(&data), Some(10));
    assert_eq!(first(&[]), None);

    let index = 1;
    assert!(index < data.len());
    let value = unsafe { at(&data, index) };
    assert_eq!(value, 20);
}
