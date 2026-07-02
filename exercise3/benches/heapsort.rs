use criterion::{Criterion, criterion_group, criterion_main};
use meta_mission::{AddressableHeap, HeapId};
use rand::{RngExt, SeedableRng};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine;
use std::fmt::Debug;
use std::hint::black_box;
use std::time::Duration;

mod benches_common;
use benches_common::run_with_check;

fn heap_sort<T: Ord + Copy + Debug>(data: &[T]) -> Vec<T> {
    let mut pq = AddressableHeap::new(data.len());

    // Insert all elements
    for (i, &value) in data.iter().enumerate() {
        pq.insert(HeapId(i as u32), value);
    }

    // Extract in sorted order (min-heap gives ascending order)
    let mut result = Vec::with_capacity(data.len());
    while let Some((_, value)) = pq.pop() {
        result.push(value);
    }

    result
}

fn sort_check<T: Ord + Copy + Debug>(input: &[T], result: &[T]) {
    assert_eq!(
        input.len(),
        result.len(),
        "Output length doesn't match input length"
    );

    assert!(
        result.is_sorted_by_key(std::cmp::Reverse),
        "Result is not sorted: {:?}",
        &result[..result.len().min(20)] // Show first 20 elements for debugging
    );

    // Check that result contains same elements as input (histogram comparison)
    let mut input_sorted = input.to_vec();
    let mut result_sorted = result.to_vec();
    input_sorted.sort_unstable();
    result_sorted.sort_unstable();

    assert_eq!(
        input_sorted, result_sorted,
        "Result contains different elements than input"
    );
}

fn create_sorted_data(size: usize) -> Vec<i32> {
    (0..size as i32).collect()
}

fn create_reverse_data(size: usize) -> Vec<i32> {
    (0..size as i32).rev().collect()
}

fn create_random_data(size: usize, seed: u64) -> Vec<i32> {
    let mut rng = RngEngine::seed_from_u64(seed);
    (0..size).map(|_| rng.random_range(0..1000000)).collect()
}

fn run_heap_sort<'a, T: Ord + Copy + Debug>(input: &'a [T], output: &mut Vec<T>) -> &'a [T] {
    *output = heap_sort(input);
    input
}

pub fn heap_sort_benchmarks(c: &mut Criterion) {
    let large_sorted = create_sorted_data(100000);
    let large_reverse = create_reverse_data(100000);
    let large_random = create_random_data(100000, 456);
    let mut input = [].as_slice();

    let mut output = Vec::new();
    run_with_check!(
        c,
        "heap_sort_sorted_100k",
        input = run_heap_sort(black_box(&large_sorted), &mut output),
        sort_check(input, &output),
    );

    let mut output = Vec::new();
    run_with_check!(
        c,
        "heap_sort_reverse_100k",
        input = run_heap_sort(black_box(&large_reverse), &mut output),
        sort_check(input, &output),
    );

    let mut output = Vec::new();
    run_with_check!(
        c,
        "heap_sort_random_100k",
        input = run_heap_sort(black_box(&large_random), &mut output),
        sort_check(input, &output),
    );
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = heap_sort_benchmarks
);
criterion_main!(benches);
