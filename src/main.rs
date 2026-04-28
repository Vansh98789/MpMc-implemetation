use std::sync::Arc;
use std::thread;
use std::time::Duration;

use mpmc_implementation::BoundedQueue;

//implementation of mpmc
fn main() {
    let queue = Arc::new(BoundedQueue::new(3));

    let mut handles = vec![];

    for producer_id in 0..2 {
        let q = queue.clone();

        handles.push(thread::spawn(move || {
            for i in 0..5 {
                let value = producer_id * 10 + i;
                q.push(value);

                println!("Producer {} pushed {}", producer_id, value);
                thread::sleep(Duration::from_millis(100));
            }
        }));
    }

    for consumer_id in 0..2 {
        let q = queue.clone();

        handles.push(thread::spawn(move || {
            for _ in 0..5 {
                let value = q.pop();

                println!("Consumer {} popped {}", consumer_id, value);

                thread::sleep(Duration::from_millis(150));
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

}