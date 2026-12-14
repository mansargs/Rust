#[cfg(test)]
#[path = "tests.rs"]
mod tests;
use std::rc::Rc;

type Link<T> = Option<Rc<Node<T>>>;
struct Node<T> {
    value: T,
    next: Link<T>,
}

struct Stack<T> {
    head: Link<T>,
}

impl<T: Clone> Stack<T> {
    #[must_use]
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push(&self, value: T) -> Self {
        Stack {
            head: Some(Rc::new(Node {
                value,
                next: self.head.clone(),
            })),
        }
    }

    pub fn peek(&self) -> Option<&T> {
        Some(&self.head.as_ref()?.value)
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn pop(&self) -> Option<(T, Self)> {
        let head = self.head.as_ref()?;
        let value = head.value.clone();
        let stack = Self {
            head: head.next.clone(),
        };
        Some((value, stack))
    }
}
