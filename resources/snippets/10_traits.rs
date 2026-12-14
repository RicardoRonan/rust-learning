trait Area {
    fn area(&self) -> f64;
}

struct Circle {
    r: f64,
}

struct Rect {
    w: f64,
    h: f64,
}

impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Area for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

fn total<T: Area>(shapes: &[T]) -> f64 {
    shapes.iter().map(Area::area).sum()
}

fn one(shape: &impl Area) -> f64 {
    shape.area()
}

fn total_dyn(shapes: &[Box<dyn Area>]) -> f64 {
    shapes.iter().map(|shape| shape.area()).sum()
}

fn bigger<'a, T: PartialOrd>(a: &'a T, b: &'a T) -> &'a T {
    if a > b { a } else { b }
}

fn zeros<const N: usize>() -> [i32; N] {
    [0; N]
}

fn main() {
    let circles = [Circle { r: 1.0 }, Circle { r: 1.0 }];
    let sum = total(&circles);
    assert!(sum > 6.0 && sum < 6.3);
    assert!(one(&circles[0]) > 3.0);

    let boxed: Vec<Box<dyn Area>> = vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Rect { w: 2.0, h: 3.0 }),
    ];
    let sum = total_dyn(&boxed);
    assert!(sum > 9.0 && sum < 9.2);

    assert_eq!(*bigger(&3, &5), 5);
    assert_eq!(zeros::<3>(), [0, 0, 0]);
}
