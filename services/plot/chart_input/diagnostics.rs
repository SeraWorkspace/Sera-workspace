use std::cell::RefCell;

thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn note(message: String) {
    NOTES.with_borrow_mut(|notes| {
        if !notes.contains(&message) {
            notes.push(message);
        }
    });
}

pub fn take() -> Vec<String> {
    NOTES.with_borrow_mut(std::mem::take)
}

pub fn report() {
    for message in take() {
        eprintln!("seraplot: {message}");
    }
}
