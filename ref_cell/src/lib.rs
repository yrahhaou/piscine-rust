use std::cell::{RefCell, Cell};
use std::rc::Rc;

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    value: Cell<usize>,
    max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Tracker {
        Tracker {
            messages: RefCell::new(vec![]),
            value: Cell::new(0),
            max,
        }
    }

    pub fn set_value<T>(&self, val: &Rc<T>) {
        let count = Rc::strong_count(val);
        let percentage = (count as f64 / self.max as f64) * 100.0;

        if count > self.max {
            self.messages
                .borrow_mut()
                .push("Error: You can't go over your quota!".to_string());
            return;
        }

        self.value.set(count);

        if percentage > 70.0 {
            self.messages
                .borrow_mut()
                .push(format!("Warning: You have used up over {}% of your quota!", percentage as usize));
        }
    }

    pub fn peek<T>(&self, val: &Rc<T>) {
        let count = Rc::strong_count(val);
        let percentage = (count as f64 / self.max as f64) * 100.0;

        self.messages
            .borrow_mut()
            .push(format!("Info: This value would use {}% of your quota", percentage as usize));
    }
}
