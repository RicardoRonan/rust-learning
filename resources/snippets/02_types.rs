fn main() {
    let x = 1;
    let mut y = 2;
    y += 1;
    let x = x.to_string();
    assert_eq!(x, "1");
    assert_eq!(y, 3);

    assert_eq!(300u16 as u8, 44);
    assert!(u8::try_from(200u16).is_ok());
    assert!(u8::try_from(300u16).is_err());

    let rgb: [u8; 3] = [255, 0, 0];
    let row: &[u8] = &rgb[0..2];
    assert_eq!(row, &[255, 0]);

    let zeros = [0u8; 4];
    assert_eq!(zeros.len(), 4);

    let point = (1, "a");
    let (px, label) = point;
    assert_eq!(px, 1);
    assert_eq!(label, "a");
}
