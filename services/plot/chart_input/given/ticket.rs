use super::fields::Input;
use std::cell::RefCell;

struct Ready {
    address: usize,
    input: Input,
}

thread_local! {
    static READY: RefCell<Option<Ready>> = const { RefCell::new(None) };
}

struct Held(Option<Ready>);

impl Drop for Held {
    fn drop(&mut self) {
        READY.set(self.0.take());
    }
}

fn address_of(text: &str) -> usize {
    text.as_ptr() as usize
}

pub fn hand<T>(input: Input, build: impl FnOnce(&str) -> T) -> T {
    let ticket = String::from("{}");

    let ready = Ready {
        address: address_of(&ticket),
        input,
    };

    let _held = Held(READY.replace(Some(ready)));

    build(&ticket)
}

pub fn take(text: &str) -> Option<Input> {
    READY.with_borrow_mut(|ready| {
        ready
            .take_if(|ready| ready.address == address_of(text))
            .map(|ready| ready.input)
    })
}

#[cfg(test)]
mod tests {
    use super::{hand, take};
    use crate::bindings::fn_registry;
    use crate::plot::chart_input::types::{ChartArgs, ChartOpts};

    fn titled(title: &str) -> super::Input {
        (
            title.to_string(),
            ChartArgs::default(),
            ChartOpts::default(),
        )
    }

    #[test]
    fn only_the_ticket_reads_the_input_and_only_once() {
        hand(titled("t"), |ticket| {
            assert!(take("{}").is_none());
            assert_eq!(take(ticket).expect("handed").0, "t");
            assert!(take(ticket).is_none());
        });
    }

    #[test]
    fn a_nested_call_gives_the_outer_input_back() {
        hand(titled("outer"), |outer| {
            hand(titled("inner"), |inner| {
                assert!(take(outer).is_none());
                assert_eq!(take(inner).expect("handed").0, "inner");
            });

            assert_eq!(take(outer).expect("still there").0, "outer");
        });
    }

    #[test]
    fn an_unread_input_does_not_outlive_the_call() {
        let address = hand(titled("t"), |ticket| ticket.as_ptr() as usize);

        assert_ne!(address, 0);
        assert!(super::READY.with_borrow(Option::is_none));
    }

    #[test]
    fn every_builder_trusted_with_a_ticket_reads_it() {
        let trusted = fn_registry::iter_entries().filter(|entry| entry.takes_ticket());

        let unread: Vec<&str> = trusted
            .filter(|entry| {
                hand(titled("t"), |ticket| {
                    (entry.invoke)(ticket);

                    super::READY.with_borrow(Option::is_some)
                })
            })
            .map(|entry| entry.name)
            .collect();

        assert!(
            unread.is_empty(),
            "builders that ignored the ticket: {unread:?}"
        );
    }
}
