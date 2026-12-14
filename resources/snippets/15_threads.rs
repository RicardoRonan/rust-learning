use std::sync::{mpsc, Mutex};
use std::thread;

fn main() {
    let handle = thread::spawn(|| 2 + 2);
    assert_eq!(handle.join().unwrap(), 4);

    let mut values = vec![1, 2, 3];
    thread::scope(|scope| {
        scope.spawn(|| {
            values.push(4);
        });
    });
    assert_eq!(values, vec![1, 2, 3, 4]);

    let (tx, rx) = mpsc::channel();
    let tx2 = tx.clone();
    thread::spawn(move || tx2.send(1).unwrap());
    thread::spawn(move || tx.send(2).unwrap());
    let mut got = vec![rx.recv().unwrap(), rx.recv().unwrap()];
    got.sort();
    assert_eq!(got, vec![1, 2]);

    let total = Mutex::new(0);
    thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                for _ in 0..1000 {
                    *total.lock().unwrap() += 1;
                }
            });
        }
    });
    assert_eq!(*total.lock().unwrap(), 2000);
}
