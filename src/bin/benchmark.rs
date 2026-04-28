use std::sync::Arc;
use std::thread;
use std::time::Instant;

use mpmc_implementation::BoundedQueue;

// benchmark check includes-->
/*
all required thread counts
all required capacities
asymmetric workloads
warmup runs
formatted output
*/


fn run_benchmark(
    producers: usize,
    consumers: usize,
    capacity: usize,
    ops_per_producer: usize,
) -> f64 {
    let q = Arc::new(BoundedQueue::new(capacity));

    let total_ops = producers * ops_per_producer;

    let start = Instant::now();

    let mut handles = vec![];

    for producer_id in 0..producers {
        let q = q.clone();

        handles.push(thread::spawn(move || {
            for i in 0..ops_per_producer {
                q.push((producer_id, i));
            }
        }));
    }

    for _ in 0..consumers {
        let q = q.clone();

        handles.push(thread::spawn(move || {
            for _ in 0..(total_ops / consumers) {
                q.pop();
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let elapsed = start.elapsed().as_secs_f64();

    total_ops as f64 / elapsed
}

fn benchmark_case(
    producers: usize,
    consumers: usize,
    capacity: usize,
    ops_per_producer: usize,
) {
    // warmup
    let _ = run_benchmark(producers, consumers, capacity, 10_000);

    // actual run
    let throughput = run_benchmark(producers, consumers, capacity, ops_per_producer);

    println!(
        "P:{:<2} C:{:<2} Cap:{:<4} => {:>12.2} ops/sec",
        producers,
        consumers,
        capacity,
        throughput
    );
}

fn main() {
    let ops_per_producer = 100_000;

    println!("symmetric benchmarks--> ");

    for capacity in [64, 256, 1024] {
        println!("\nCapacity = {}", capacity);

        for pairs in [1, 2, 4, 8, 16] {
            benchmark_case(pairs, pairs, capacity, ops_per_producer);
        }
    }

    println!("\n asymmetric workloads-->");

    benchmark_case(16, 2, 256, ops_per_producer);
    benchmark_case(2, 16, 256, ops_per_producer);
}