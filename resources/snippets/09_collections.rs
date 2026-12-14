use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut v = Vec::with_capacity(4);
    v.extend([1, 2, 3, 4]);
    assert_eq!(v.first().copied(), Some(1));
    assert_eq!(v.get(9), None);
    assert_eq!(v[0], 1);
    v.retain(|n| n % 2 == 1);
    assert_eq!(v, vec![1, 3]);

    let mut scores = HashMap::new();
    *scores.entry("a").or_insert(0) += 1;
    *scores.entry("a").or_insert(0) += 1;
    assert_eq!(scores.get("a").copied(), Some(2));
    assert_eq!(scores.get("missing").copied().unwrap_or(0), 0);

    let mut ordered = BTreeMap::new();
    ordered.insert("b", 1);
    ordered.insert("a", 2);
    let keys: Vec<_> = ordered.keys().copied().collect();
    assert_eq!(keys, vec!["a", "b"]);

    let sentence = "one two two";
    let mut counts = HashMap::new();
    for word in sentence.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    assert_eq!(counts.get("two").copied(), Some(2));
}
