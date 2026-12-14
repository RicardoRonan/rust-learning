#[derive(Debug, PartialEq, Eq)]
enum ParsePositiveError {
    NotInteger,
    Zero,
}

fn parse_positive(s: &str) -> Result<u32, ParsePositiveError> {
    let n: u32 = s.parse().map_err(|_| ParsePositiveError::NotInteger)?;
    if n == 0 {
        Err(ParsePositiveError::Zero)
    } else {
        Ok(n)
    }
}

fn main() {
    assert_eq!(parse_positive("3"), Ok(3));
    assert_eq!(parse_positive("0"), Err(ParsePositiveError::Zero));
    assert_eq!(parse_positive("x"), Err(ParsePositiveError::NotInteger));
    assert_eq!(parse_positive("-1"), Err(ParsePositiveError::NotInteger));

    let n = Some(2).map(|v| v + 1).unwrap_or(0);
    assert_eq!(n, 3);

    let missing: Option<i32> = None;
    assert_eq!(missing.unwrap_or(0), 0);
    let looked = missing.as_ref().map(|v| v + 1);
    assert_eq!(looked, None);

    let text = "12".parse::<i32>().map(|n| n + 1).map_err(|e| e.to_string());
    assert_eq!(text, Ok(13));
}
