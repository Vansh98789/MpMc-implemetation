use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

pub struct BoundedQueue<T> {
    queue: Mutex<VecDeque<T>>,
    not_empty: Condvar,
    not_full: Condvar,
    capacity: usize,
}

impl<T: Send> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be greater than 0");

        Self {
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
            capacity,
        }
    }

    pub fn push(&self, item: T) {
        let mut guard = self.queue.lock().unwrap();

        while guard.len() == self.capacity {
            guard = self.not_full.wait(guard).unwrap();
        }

        guard.push_back(item);
        drop(guard);

        self.not_empty.notify_one();
    }

    pub fn pop(&self) -> T {
        let mut guard = self.queue.lock().unwrap();

        while guard.is_empty() {
            guard = self.not_empty.wait(guard).unwrap();
        }

        let item = guard.pop_front().unwrap();
        drop(guard);

        self.not_full.notify_one();

        item
    }

    pub fn try_push(&self, item: T) -> Result<(), T> {
        let mut guard = self.queue.lock().unwrap();

        if guard.len() == self.capacity {
            return Err(item);
        }

        guard.push_back(item);
        drop(guard);

        self.not_empty.notify_one();

        Ok(())
    }

    pub fn try_pop(&self) -> Option<T> {
        let mut guard = self.queue.lock().unwrap();

        let item = guard.pop_front();
        drop(guard);

        if item.is_some() {
            self.not_full.notify_one();
        }

        item
    }
}