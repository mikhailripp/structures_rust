use std::fmt::Debug;

use meta_mission::{AddressableHeap, HeapId};

mod tests_common;
use tests_common::{check_heap_consistency, run_heap_with_random_entries};

#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
struct OrderedF64(f64);

impl Eq for OrderedF64 {}

impl Ord for OrderedF64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

#[test]
fn empty_heap() {
    let mut heap = AddressableHeap::<i32>::new(0);
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.top(), None);
    assert_eq!(heap.pop(), None);
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.contains(HeapId(0)), false);
    assert_eq!(heap.get_priority(HeapId(0)), None);

    let mut heap = AddressableHeap::<i32>::new(10);
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.top(), None);
    assert_eq!(heap.pop(), None);
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.contains(HeapId(0)), false);
    assert_eq!(heap.get_priority(HeapId(0)), None);
}

#[test]
fn inserts_and_gets_single_element() {
    let mut heap = AddressableHeap::<i32>::new(1);
    heap.insert(HeapId(0), 0);
    assert_eq!(heap.pop(), Some((HeapId(0), 0)));
}

#[test]
fn small_heap_is_consistent() {
    let mut heap = AddressableHeap::<i32>::new(5);
    check_heap_consistency(&heap, &[], 5);
    heap.insert(HeapId(2), 12);
    check_heap_consistency(&heap, &[(2, 12)], 5);
    heap.insert(HeapId(1), 11);
    check_heap_consistency(&heap, &[(1, 11), (2, 12)], 5);
    heap.insert(HeapId(0), 10);
    check_heap_consistency(&heap, &[(0, 10), (1, 11), (2, 12)], 5);
}

#[test]
#[should_panic]
fn invalid_update1() {
    let mut heap = AddressableHeap::<i32>::new(0);
    heap.update_priority(HeapId(0), 0);
}

#[test]
#[should_panic]
fn invalid_update2() {
    let mut heap = AddressableHeap::<i32>::new(100);
    heap.update_priority(HeapId(0), 0);
}

#[test]
#[should_panic]
fn invalid_insert1() {
    let mut heap = AddressableHeap::<i32>::new(0);
    heap.insert(HeapId(0), 0);
}

#[test]
#[should_panic]
fn invalid_insert2() {
    let mut heap = AddressableHeap::<i32>::new(1);
    heap.insert(HeapId(0), 1);
    heap.insert(HeapId(0), -1);
}

#[test]
fn sorts_3_elements() {
    let mut heap = AddressableHeap::<i32>::new(3);
    heap.insert(HeapId(2), -1);
    heap.insert(HeapId(1), 10);
    heap.insert(HeapId(0), 1);
    check_heap_consistency(&heap, &[(0, 1), (1, 10), (2, -1)], 3);

    let first_ref = heap.top().expect("The heap is not empty, but returns None");
    let first = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(first_ref, first);
    assert_eq!(first, (HeapId(1), 10));
    let second_ref = heap.top().expect("The heap is not empty, but returns None");
    let second = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(second_ref, second);
    assert_eq!(second, (HeapId(0), 1));
    let third_ref = heap.top().expect("The heap is not empty, but returns None");
    let third = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(third_ref, third);
    assert_eq!(third, (HeapId(2), -1));
    check_heap_consistency(&heap, &[], 3);
}

#[test]
fn sorts_3_elements_float_prio() {
    let mut heap = AddressableHeap::<OrderedF64>::new(10);
    heap.insert(HeapId(9), OrderedF64(0.0));
    heap.insert(HeapId(3), OrderedF64(2.0));
    heap.insert(HeapId(0), OrderedF64(3.0));
    check_heap_consistency(
        &heap,
        &[
            (0, OrderedF64(3.0)),
            (3, OrderedF64(2.0)),
            (9, OrderedF64(0.0)),
        ],
        10,
    );

    let first_ref = heap.top().expect("The heap is not empty, but returns None");
    let first = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(first_ref, first);
    assert_eq!(first, (HeapId(0), OrderedF64(3.0)));
    let second_ref = heap.top().expect("The heap is not empty, but returns None");
    let second = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(second_ref, second);
    assert_eq!(second, (HeapId(3), OrderedF64(2.0)));
    let third_ref = heap.top().expect("The heap is not empty, but returns None");
    let third = heap.pop().expect("The heap is not empty, but returns None");
    assert_eq!(third_ref, third);
    assert_eq!(third, (HeapId(9), OrderedF64(0.0)));
    check_heap_consistency(&heap, &[], 10);
}

#[test]
fn updates_2_elements() {
    let mut heap = AddressableHeap::<i32>::new(2);
    heap.insert(HeapId(0), 10);
    heap.insert(HeapId(1), 11);
    check_heap_consistency(&heap, &[(0, 10), (1, 11)], 2);
    assert_eq!(heap.top(), Some((HeapId(1), 11)));

    heap.update_priority(HeapId(0), 20);
    check_heap_consistency(&heap, &[(0, 20), (1, 11)], 2);
    assert_eq!(heap.top(), Some((HeapId(0), 20)));
    heap.update_priority(HeapId(1), 21);
    check_heap_consistency(&heap, &[(0, 20), (1, 21)], 2);
    assert_eq!(heap.top(), Some((HeapId(1), 21)));
    heap.update_priority(HeapId(1), -1);
    check_heap_consistency(&heap, &[(0, 20), (1, -1)], 2);
    assert_eq!(heap.top(), Some((HeapId(0), 20)));
    heap.update_priority(HeapId(0), -10);
    check_heap_consistency(&heap, &[(0, -10), (1, -1)], 2);
    assert_eq!(heap.top(), Some((HeapId(1), -1)));
}

#[test]
fn sorts_10_random_entries() {
    run_heap_with_random_entries(20, false, false);
}

#[test]
fn sorts_300_random_entries() {
    run_heap_with_random_entries(600, false, false);
}

#[test]
fn sorts_10_random_entries_with_updates() {
    run_heap_with_random_entries(10, true, false);
}

#[test]
fn sorts_300_random_entries_with_updates() {
    run_heap_with_random_entries(300, true, false);
}

#[test]
fn processes_10_random_entries_with_updates_and_pops() {
    run_heap_with_random_entries(10, true, true);
}

#[test]
fn sorts_300_random_entries_with_updates_and_pops() {
    run_heap_with_random_entries(300, true, true);
}
