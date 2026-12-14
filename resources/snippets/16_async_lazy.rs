use std::future::Future;

async fn double(n: i32) -> i32 {
    n * 2
}

fn assert_unpolled(_fut: impl Future<Output = i32>) {}

fn main() {
    let fut = double(21);
    assert_unpolled(fut);
}
