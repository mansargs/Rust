#![forbid(unsafe_code)]

mod tests;

use std::collections::VecDeque;

pub(crate) struct MinQueue<T> {
    queue: VecDeque<T>,
    min_queue: VecDeque<T>,
}

impl<T: Ord + Clone> MinQueue<T> {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            min_queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, value: T) {
        while self
            .min_queue
            .back()
            .is_some_and(|min| min > &value) {
            self.min_queue.pop_back();
        }
        self.min_queue.push_back(value.clone());
        self.queue.push_back(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        let value = self.queue.pop_front()?;

        if self.min_queue.front() == Some(&value) {
            self.min_queue.pop_front();
        }

        Some(value)
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn front(&self) -> Option<&T> {
        self.queue.front()
    }

    pub fn min(&self) -> Option<&T> {
        self.min_queue.front()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.min_queue.clear();
    }
}

impl<T: Ord + Clone> Default for MinQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}