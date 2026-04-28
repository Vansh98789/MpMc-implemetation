use std::collections::HashSet;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::thread;
use std::time::Duration;

use mpmc_implementation::BoundedQueue;



//tesing includes-->

/*
FIFO ordering 
Blocking semantics
Non-blocking semantics
No item loss
No duplicates
No corruption under contention
Correct behavior across many capacities
Stress under asymmetric workloads
Sustained contention / repeated operations
 */





#[test]
//to test queue ordering-->
fn fifo_order() {
    let q = BoundedQueue::new(4);

    q.push(1);
    q.push(2);
    q.push(3);

    assert_eq!(q.pop(), 1);
    assert_eq!(q.pop(), 2);
    assert_eq!(q.pop(), 3);
}

#[test]
//checking try-push and try-pop
fn try_methods() {
    let q = BoundedQueue::new(1);

    assert_eq!(q.try_pop(), None);

    assert!(q.try_push(10).is_ok());
    assert_eq!(q.try_push(20), Err(20));

    assert_eq!(q.try_pop(), Some(10));
    assert_eq!(q.try_pop(), None);
}

#[test]
//checking push -->
fn push_check() {
    let q = Arc::new(BoundedQueue::new(1));
    q.push(1);

    let q2 = q.clone();

    let handle = thread::spawn(move || {
        q2.push(2);
    });

    thread::sleep(Duration::from_millis(100));
    assert!(!handle.is_finished());

    assert_eq!(q.pop(), 1);

    handle.join().unwrap();

    assert_eq!(q.pop(), 2);
}

#[test]
//checking pop -->
fn pop_check() {
    let q = Arc::new(BoundedQueue::new(1));

    let q2 = q.clone();

    let handle = thread::spawn(move || q2.pop());

    thread::sleep(Duration::from_millis(100));
    assert!(!handle.is_finished());

    q.push(42);

    assert_eq!(handle.join().unwrap(), 42);
}

#[test]
//checking loss & duplicates under stress condition
fn check_duplicate_loss() {
    let producers = 8;
    let consumers = 8;
    let per_producer = 5000;
    let total_items = producers * per_producer;

    let q = Arc::new(BoundedQueue::new(128));

    let seen = Arc::new(Mutex::new(HashSet::new()));

    let mut handles = vec![];

    for producer_id in 0..producers {
        let q = q.clone();

        handles.push(thread::spawn(move || {
            for i in 0..per_producer {
                let value = producer_id * per_producer + i;
                q.push(value);
            }
        }));
    }

    for _ in 0..consumers {
        let q = q.clone();
        let seen = seen.clone();

        handles.push(thread::spawn(move || {
            for _ in 0..(total_items / consumers) {
                let value = q.pop();

                let mut set = seen.lock().unwrap();

                assert!(
                    set.insert(value),
                    "Duplicate item detected: {}",
                    value
                );
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let set = seen.lock().unwrap();

    assert_eq!(set.len(), total_items);
}

#[test]
//check different capacity
fn multiple_capacities() {
    for capacity in [1, 2, 4, 8, 64, 256] {
        let q = BoundedQueue::new(capacity);

        for i in 0..capacity {
            q.push(i);
        }

        for i in 0..capacity {
            assert_eq!(q.pop(), i);
        }
    }
}

#[test]
//testing asymetric workload 
fn asymmetric_workload() {
    let producers = 16;
    let consumers = 2;
    let per_producer = 2000;

    let total_items = producers * per_producer;

    let q = Arc::new(BoundedQueue::new(256));

    let consumed = Arc::new(AtomicUsize::new(0));

    let mut handles = vec![];

    for _ in 0..producers {
        let q = q.clone();

        handles.push(thread::spawn(move || {
            for i in 0..per_producer {
                q.push(i);
            }
        }));
    }

    for _ in 0..consumers {
        let q = q.clone();
        let consumed = consumed.clone();

        handles.push(thread::spawn(move || {
            for _ in 0..(total_items / consumers) {
                q.pop();
                consumed.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    assert_eq!(consumed.load(Ordering::Relaxed), total_items);
}

#[test]
//testing stress condtion-->
fn stress_codition() {
    for _ in 0..10 {
        let q = Arc::new(BoundedQueue::new(64));

        let mut handles = vec![];

        for _ in 0..4 {
            let q = q.clone();

            handles.push(thread::spawn(move || {
                for i in 0..1000 {
                    q.push(i);
                }
            }));
        }

        for _ in 0..4 {
            let q = q.clone();

            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    q.pop();
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }
    }
}