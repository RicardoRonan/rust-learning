use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

enum List {
    Empty,
    Node(i32, Box<List>),
}

struct Parent {
    child: RefCell<Option<Rc<Child>>>,
}

struct Child {
    parent: Weak<Parent>,
}

fn main() {
    let list = List::Node(1, Box::new(List::Empty));
    match list {
        List::Node(n, rest) => {
            assert_eq!(n, 1);
            assert!(matches!(*rest, List::Empty));
        }
        List::Empty => panic!("empty list"),
    }

    let shared = Rc::new(RefCell::new(vec![1]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(2);
    assert_eq!(shared.borrow().as_slice(), &[1, 2]);
    assert_eq!(Rc::strong_count(&shared), 2);
    drop(other);
    assert_eq!(Rc::strong_count(&shared), 1);

    let cell = Cell::new(1);
    cell.set(cell.get() + 1);
    assert_eq!(cell.get(), 2);

    let parent = Rc::new(Parent {
        child: RefCell::new(None),
    });
    let child = Rc::new(Child {
        parent: Rc::downgrade(&parent),
    });
    *parent.child.borrow_mut() = Some(Rc::clone(&child));
    assert_eq!(Rc::strong_count(&parent), 1);
    assert!(child.parent.upgrade().is_some());
    drop(child);
    drop(parent);
}
