use std::{collections::HashSet, fmt::Debug};

use ntest::assert_false;
use rand::{RngExt, SeedableRng, distr::Uniform};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine;

use meta_mission::{AddressableHeap, CompanyData, CompanyID, HeapId};

#[allow(dead_code)]
pub fn assert_company_matches(
    company: Option<CompanyData>,
    id: u64,
    company_name: &str,
    valuation: i32,
) {
    let expected = format!("expected: ({id}, \"{company_name}\", {valuation})");
    assert!(company.is_some(), "{expected}");
    if let Some(company) = company {
        assert_eq!(company.id, CompanyID(id), "got: {company:?};  {expected}");
        assert_eq!(company.name, company_name, "got: {company:?};  {expected}");
        assert_eq!(
            company.valuation, valuation,
            "got: {company:?};  {expected}"
        );
    }
}

#[allow(dead_code)]
pub fn check_heap_consistency<PriorityT: Ord + Eq + Copy + Debug>(
    heap: &AddressableHeap<PriorityT>,
    expected_entries: &[(u32, PriorityT)],
    max_size: u32,
) {
    assert_eq!(expected_entries.len(), heap.len());
    for id in 0..max_size {
        let expected = expected_entries
            .iter()
            .find(|&&(expected_id, _)| id == expected_id);
        let should_be_contained = expected.is_some();
        assert_eq!(
            should_be_contained,
            heap.contains(HeapId(id)),
            "contained element does not match expectation (id={id})"
        );
        if let Some((_, expected_prio)) = expected {
            assert_eq!(
                Some(expected_prio),
                heap.get_priority(HeapId(id)).as_ref(),
                "priority doesn't match (id={id})"
            );
        } else {
            assert_eq!(
                None,
                heap.get_priority(HeapId(id)),
                "priority should be none, as entry is not contained (id={id})"
            );
        }
    }
    assert_false!(heap.contains(HeapId(max_size)));
}

#[allow(dead_code)]
pub fn run_heap_with_random_entries(num_entries: usize, include_updates: bool, interleave: bool) {
    assert!(!interleave || include_updates);

    let mut last_appearance = vec![0_usize; num_entries];
    let mut popped = vec![0_usize; num_entries];
    let mut events = Vec::new();
    let mut prios = HashSet::new();

    let mut target_count = num_entries / 2;
    if include_updates {
        target_count += num_entries / 2;
    }
    if interleave {
        target_count += num_entries / 2;
    }

    // generate random events
    let mut engine = RngEngine::seed_from_u64(37);
    let coin_distr = Uniform::<f32>::new(0.0, 1.0).unwrap();
    let id_distr = Uniform::<u32>::new(0, num_entries as u32).unwrap();
    let max_prio = usize::min(4 * num_entries, u16::MAX as usize);
    let prio_distr: Uniform<u16> = Uniform::<u16>::new(0, max_prio as u16).unwrap();
    while events.len() < target_count {
        if interleave && engine.sample(coin_distr) < 0.3 {
            // generate a "pop" event
            let max = last_appearance
                .iter()
                .copied()
                .zip(popped.iter().copied())
                .filter(|&(i, pop_idx)| i > 0 && pop_idx == 0)
                .map(|(i, _)| {
                    let (id, p): (u32, Option<u16>) = events[i - 1];
                    (id, p.unwrap())
                })
                .max_by_key(|&(_, p)| p);
            if let Some((max_id, _)) = max {
                assert!(popped[max_id as usize] == 0);
                events.push((max_id, None));
                popped[max_id as usize] = events.len();
            }
        } else {
            // generate an "insert" or "update" event
            let id = loop {
                let id = engine.sample(id_distr);
                if popped[id as usize] == 0
                    && (include_updates || last_appearance[id as usize] == 0)
                {
                    break id;
                }
            };
            let prio = loop {
                let prio = engine.sample(prio_distr);
                if !prios.contains(&prio) {
                    break prio;
                }
            };
            events.push((id, Some(prio)));
            assert!(prios.insert(prio));
            last_appearance[id as usize] = events.len();
        }
    }

    // compute the solution
    let mut solution = last_appearance
        .into_iter()
        .zip(popped.into_iter())
        .filter(|&(i, _)| i > 0)
        .map(|(i, j)| {
            assert!(j == 0 || j > i);
            let (id, p) = events[i - 1];
            (id, p.unwrap(), j)
        })
        .collect::<Vec<_>>();
    solution.sort_by_key(|&(_, prio, pop_idx)| ((events.len() - pop_idx) % events.len(), prio));

    // insert the entries into the heap
    let mut heap = AddressableHeap::<u16>::new(num_entries);
    let mut current_entries = Vec::new();
    for (_, (id, prio)) in events.into_iter().enumerate() {
        if let Some(prio) = prio {
            // insert a new entry or update an existing entry
            if let Some(entry) = current_entries
                .iter_mut()
                .find(|(entry_id, _)| *entry_id == id)
            {
                assert!(include_updates);
                *entry = (id, prio);
                heap.update_priority(HeapId(id), prio);
            } else {
                current_entries.push((id, prio));
                heap.insert(HeapId(id), prio);
            }
            check_heap_consistency(&heap, &current_entries, num_entries as u32);
        } else {
            // pop an entry from the heap
            let (expected_id, expected_prio, pop_idx) = solution.pop().unwrap();
            assert!(pop_idx > 0);
            let top = heap.top().expect("The heap is not empty, but returns None");
            let pop = heap.pop().expect("The heap is not empty, but returns None");
            assert_eq!(top, pop);
            assert_eq!(pop, (HeapId(expected_id), expected_prio));
            current_entries.retain(|&(id, _)| id != expected_id);
            check_heap_consistency(&heap, &current_entries, num_entries as u32);
        }
    }

    // pop all remaining entries
    for (expected_id, expected_prio, pop_idx) in solution.into_iter().rev() {
        assert!(pop_idx == 0);
        let top = heap.top().expect("The heap is not empty, but returns None");
        let pop = heap.pop().expect("The heap is not empty, but returns None");
        assert_eq!(top, pop);
        assert_eq!(pop, (HeapId(expected_id), expected_prio));
        current_entries.retain(|(entry_id, _)| *entry_id != expected_id);
        check_heap_consistency(&heap, &current_entries, num_entries as u32);
    }

    assert_eq!(0, heap.len());
    assert_eq!(None, heap.top());
    assert_eq!(None, heap.pop());
}
