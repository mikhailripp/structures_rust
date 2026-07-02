use std::{cmp::Reverse, collections::BTreeSet, i32};

use meta_mission::{
    CompanyData, CompanyID, CompanySelector, Filter, Ordering, QueryEngine, TaskID,
    data_queries::TaskData,
    random_queries::{QueryGenerator, QueryTester},
};
mod tests_common;
use ntest::{assert_false, assert_true};

fn all_tasks(engine: &mut QueryEngine) -> Vec<TaskData> {
    engine
        .query_company_tasks(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::All,
        )
        .collect::<Vec<_>>()
}

fn pop_all_tasks(engine: &QueryEngine) -> Vec<TaskData> {
    let mut copy = engine.clone();
    let mut result = Vec::new();
    while let Some(task) = copy.pop_highest_priority_task() {
        result.push(task);
    }
    result
}

fn assert_task_matches(task: Option<TaskData>, id: u32, priority: i32) {
    assert_true!(task.is_some());
    if let Some(task) = task {
        assert_eq!(task.id, TaskID(id));
        assert_eq!(task.priority, priority);
    }
}

fn assert_tasks_equal(tasks: &[TaskData], expected: &[(i32, u32)]) {
    assert!(expected.is_sorted_by_key(|&v| Reverse(v)));
    assert_true!(tasks.is_sorted_by_key(|&v| Reverse(v.priority)));
    let expected = expected
        .iter()
        .map(|&(priority, id)| TaskData {
            priority,
            id: TaskID(id),
        })
        .collect::<Vec<_>>();
    let mut cpy = tasks.to_vec();
    cpy.sort_by_key(|&v| Reverse(v));
    assert_eq!(cpy, expected);
}

#[test]
fn empty_data() {
    let mut engine = QueryEngine::new(1);

    assert_eq!(engine.get_highest_priority_task(), None);
    assert_eq!(engine.pop_highest_priority_task(), None);
    assert_tasks_equal(&all_tasks(&mut engine), &[]);
}

#[test]
fn inserts_and_gets_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_eq!(engine.get_highest_priority_task(), None);
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));

    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
}

#[test]
fn inserts_and_pops_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_eq!(engine.pop_highest_priority_task(), None);
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));

    assert_task_matches(engine.pop_highest_priority_task(), 0, 10);
}

#[test]
fn inserts_and_queries_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_tasks_equal(&all_tasks(&mut engine), &[]);

    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_tasks_equal(&all_tasks(&mut engine), &[(10, 0)]);
}

#[test]
fn inserts_invalid_company_1() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_false!(engine.set_task_for_company(CompanyID(666), None));
    assert_eq!(engine.get_highest_priority_task(), None);
}

#[test]
fn inserts_invalid_company_2() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());

    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
    assert_false!(engine.set_task_for_company(CompanyID(666), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
}

#[test]
fn inserts_invalid_task() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));

    let task_id = engine.add_task();
    assert_true!(task_id.is_none());
    assert_false!(engine.set_task_for_company(CompanyID(0), Some(TaskID(1))));
    assert_eq!(engine.get_highest_priority_task(), None);
    assert_false!(engine.set_task_for_company(CompanyID(0), Some(TaskID(1))));

    let mut engine = QueryEngine::new(3);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));

    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    let task_id = engine.add_task();
    assert_true!(task_id.is_none());
    assert_false!(engine.set_task_for_company(CompanyID(0), Some(TaskID(3))));
}

#[test]
fn switches_invalid_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);

    assert_false!(engine.set_task_for_company(CompanyID(0), Some(TaskID(2))));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
    assert_tasks_equal(&all_tasks(&mut engine), &[(10, 0)]);
}

#[test]
fn orders_three_tasks() {
    let mut engine = QueryEngine::new(3);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_true!(engine.add_company(CompanyID(1), String::from("Company 1"), 11));
    assert_true!(engine.add_company(CompanyID(2), String::from("Company 2"), 11));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(2), task_id));

    assert_tasks_equal(&all_tasks(&mut engine), &[(11, 2), (11, 1), (10, 0)]);
}

#[test]
fn orders_three_tasks_by_popping() {
    let mut engine = QueryEngine::new(3);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_true!(engine.add_company(CompanyID(1), String::from("Company 1"), 11));
    assert_true!(engine.add_company(CompanyID(2), String::from("Company 2"), 11));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(2), task_id));

    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(11, 2), (11, 1), (10, 0)]);
}

#[test]
fn updates_priority_for_second_company() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_true!(engine.add_company(CompanyID(1), String::from("Company 1"), -1));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id));

    assert_tasks_equal(&all_tasks(&mut engine), &[(9, 0)]);
}

#[test]
fn updates_priority_for_removed_company() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);

    assert_true!(engine.remove_company(CompanyID(0)));
    assert_task_matches(engine.get_highest_priority_task(), 0, 0);
}

#[test]
fn updates_priority_when_updating_company() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);

    assert_true!(engine.update_company_valuation(CompanyID(0), 33));
    assert_task_matches(engine.get_highest_priority_task(), 0, 33);
}

#[test]
fn removes_task_that_is_already_none() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_true!(engine.set_task_for_company(CompanyID(0), None));
    assert_eq!(engine.get_highest_priority_task(), None);
}

#[test]
fn removes_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);

    assert_true!(engine.set_task_for_company(CompanyID(0), None));
    assert_task_matches(engine.get_highest_priority_task(), 0, 0);
    assert_true!(engine.set_task_for_company(CompanyID(0), None));
    assert_task_matches(engine.get_highest_priority_task(), 0, 0);
}

#[test]
fn switches_task() {
    let mut engine = QueryEngine::new(2);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));

    assert_task_matches(engine.pop_highest_priority_task(), 1, 10);
    assert_task_matches(engine.pop_highest_priority_task(), 0, 0);
}

#[test]
fn switches_to_same_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);

    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.get_highest_priority_task(), 0, 10);
    assert_tasks_equal(&all_tasks(&mut engine), &[(10, 0)]);

    assert_true!(engine.remove_company(CompanyID(0)));
    assert_task_matches(engine.get_highest_priority_task(), 0, 0);
    assert_tasks_equal(&all_tasks(&mut engine), &[]);
}

#[test]
fn switches_would_update_popped_task() {
    let mut engine = QueryEngine::new(2);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    assert_true!(engine.add_company(CompanyID(1), String::from("Company 1"), 1));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id));
    assert_task_matches(engine.pop_highest_priority_task(), 0, 11);
    assert_eq!(engine.get_highest_priority_task(), None);

    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_true!(engine.set_task_for_company(CompanyID(1), None));
    assert_task_matches(engine.get_highest_priority_task(), 1, 10);
    assert_tasks_equal(&all_tasks(&mut engine), &[(10, 1)]);
}

#[test]
fn removal_would_update_popped_task() {
    let mut engine = QueryEngine::new(2);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.pop_highest_priority_task(), 0, 10);
    assert_eq!(engine.get_highest_priority_task(), None);

    assert_true!(engine.remove_company(CompanyID(0)));
    assert_eq!(engine.get_highest_priority_task(), None);
}

#[test]
fn update_would_update_popped_task() {
    let mut engine = QueryEngine::new(2);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.pop_highest_priority_task(), 0, 10);
    assert_eq!(engine.get_highest_priority_task(), None);

    assert_true!(engine.update_company_valuation(CompanyID(0), 20));
    assert_eq!(engine.get_highest_priority_task(), None);
}

#[test]
fn filter_would_apply_to_popped_task() {
    let mut engine = QueryEngine::new(1);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 10));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id));
    assert_task_matches(engine.pop_highest_priority_task(), 0, 10);
    assert_eq!(engine.get_highest_priority_task(), None);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(0)),
            Filter::TaskEquals(TaskID(1)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(0)),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);
}

#[test]
fn maintains_order_while_switching_tasks() {
    let mut engine = QueryEngine::new(4);
    assert_true!(engine.add_company(CompanyID(0), String::from("Company 0"), 1));
    assert_true!(engine.add_company(CompanyID(1), String::from("Company 1"), 2));
    assert_true!(engine.add_company(CompanyID(2), String::from("Company 2"), 4));
    let task_id_0 = engine.add_task();
    assert_true!(task_id_0.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id_0));
    let task_id_1 = engine.add_task();
    assert_true!(task_id_1.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id_1));
    let task_id_2 = engine.add_task();
    assert_true!(task_id_2.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(2), task_id_2));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(4, 2), (2, 1), (1, 0)]);

    assert_true!(engine.set_task_for_company(CompanyID(0), task_id_1));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(4, 2), (3, 1), (0, 0)]);
    assert_true!(engine.set_task_for_company(CompanyID(0), task_id_1));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(4, 2), (3, 1), (0, 0)]);

    assert_true!(engine.set_task_for_company(CompanyID(1), task_id_0));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(4, 2), (2, 0), (1, 1)]);

    assert_true!(engine.set_task_for_company(CompanyID(2), None));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(2, 0), (1, 1), (0, 2)]);

    assert_true!(engine.set_task_for_company(CompanyID(1), None));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(1, 1), (0, 2), (0, 0)]);

    assert_false!(engine.set_task_for_company(CompanyID(555), Some(TaskID(13))));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(1, 1), (0, 2), (0, 0)]);

    assert_true!(engine.set_task_for_company(CompanyID(1), task_id_1));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(3, 1), (0, 2), (0, 0)]);

    assert_true!(engine.set_task_for_company(CompanyID(2), task_id_0));
    assert_tasks_equal(&pop_all_tasks(&mut engine), &[(4, 0), (3, 1), (0, 2)]);
}

static COMPANIES: [CompanyData<'static>; 5] = [
    CompanyData {
        id: CompanyID(1),
        name: "Company 1",
        valuation: 999,
    },
    CompanyData {
        id: CompanyID(7),
        name: "Company 7",
        valuation: 10,
    },
    CompanyData {
        id: CompanyID(13),
        name: "Company 13",
        valuation: -15,
    },
    CompanyData {
        id: CompanyID(35),
        name: "Company 35",
        valuation: 10,
    },
    CompanyData {
        id: CompanyID(87151),
        name: "Company 87151",
        valuation: 9,
    },
];

fn setup_data() -> QueryEngine {
    let mut engine = QueryEngine::new(4);
    for c in COMPANIES {
        engine.add_company(c.id, c.name.to_owned(), c.valuation);
    }
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(1), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(13), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(35), task_id));
    let task_id = engine.add_task();
    assert_true!(task_id.is_some());
    assert_true!(engine.set_task_for_company(CompanyID(87151), task_id));
    engine
}

fn assert_set_equals(companies: &BTreeSet<CompanyData>, expected: &[CompanyData]) {
    if companies.len() != expected.len() {
        panic!("Result does not match expectation:\nresult={companies:?}\nexpected={expected:?}")
    }
    for c in expected {
        if !companies.contains(&c) {
            panic!(
                "Result does not match expectation:\nresult={companies:?}\nexpected={expected:?}"
            )
        }
    }
}

#[test]
fn priority_filter_excludes_companies_without_task() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    assert_true!(engine.set_task_for_company(CompanyID(87151), None));
    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);
}

#[test]
fn filters_single_company_by_tasks() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(1)),
            Filter::TaskEquals(TaskID(0)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[0]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(333)),
            Filter::TaskEquals(TaskID(0)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(1)),
            Filter::TaskEquals(TaskID(88)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::PriorityInRange(9, 10),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::PriorityInRange(10, 100),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::PriorityInRange(9, 9),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);
}

#[test]
fn filters_multiple_by_tasks() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::TaskEquals(TaskID(0)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[0]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(0, 20),
            Filter::TaskEquals(TaskID(0)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(
        &result,
        &[COMPANIES[0], COMPANIES[2], COMPANIES[3], COMPANIES[4]],
    );

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(-20, 10),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[2], COMPANIES[4]]);
}

#[test]
fn filters_by_task_after_switches() {
    let mut engine = setup_data();
    assert_true!(engine.set_task_for_company(CompanyID(7), Some(TaskID(2))));
    assert_true!(engine.set_task_for_company(CompanyID(13), Some(TaskID(1))));
    assert_true!(engine.set_task_for_company(CompanyID(35), Some(TaskID(1))));
    assert_true!(engine.set_task_for_company(CompanyID(87151), Some(TaskID(1))));

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::TaskEquals(TaskID(2)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[1]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::TaskEquals(TaskID(1)),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[2], COMPANIES[3], COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &COMPANIES);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(4, 5),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[2], COMPANIES[3], COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(900, 1000),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[0]]);

    assert_true!(engine.set_task_for_company(CompanyID(1), None));
    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::PriorityInRange(i32::MIN, i32::MAX),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(
        &result,
        &[COMPANIES[1], COMPANIES[2], COMPANIES[3], COMPANIES[4]],
    );
}

#[test]
fn randomized_ten_companies() {
    let mut query_tester = QueryTester::new(37, QueryGenerator::new_uniform(), 5);
    query_tester.initialize_data(10, 5, 8);

    for _ in 0..100 {
        query_tester.company_query_with_validation();
    }
}

#[test]
fn randomized_ten_companies_task_queries() {
    let mut query_tester = QueryTester::new(37, QueryGenerator::new_uniform(), 5);
    query_tester.initialize_data(10, 5, 8);

    for _ in 0..100 {
        query_tester.task_query_with_validation();
    }
}

#[test]
fn randomized_ten_companies_pops_tasks() {
    let mut query_tester = QueryTester::new(37, QueryGenerator::new_uniform(), 10);
    query_tester.initialize_data(10, 8, 10);

    for _ in 0..8 {
        for _ in 0..10 {
            query_tester.company_query_with_validation();
            query_tester.task_query_with_validation();
        }
        let remove = query_tester.sample(2) == 1;
        query_tester.pop_task_with_validation(remove);
    }
}

#[test]
fn randomized_ten_companies_with_tasks_and_updates() {
    let mut query_tester = QueryTester::new(37, QueryGenerator::new_uniform(), 100);
    query_tester.initialize_data(10, 8, 10);

    for _ in 0..1000 {
        match query_tester.sample(15) {
            0 => query_tester.add_existing_company(),
            1 => query_tester.add_new_company(),
            2 => query_tester.update_company_valuation(),
            3 => query_tester.remove_company(true),
            4..6 => query_tester.assign_task_randomly(),
            6 => query_tester.unassign_random_task(),
            7 => query_tester.add_new_task(),
            8..11 => query_tester.company_query_with_validation(),
            11 => {
                let remove = query_tester.sample(2) == 1;
                query_tester.pop_task_with_validation(remove);
            }
            _ => query_tester.task_query_with_validation(),
        }
    }
}

#[test]
fn randomized_test_thousand_companies_with_tasks() {
    let mut query_tester = QueryTester::new(37, QueryGenerator::new_uniform(), 500);
    query_tester.initialize_data(1000, 250, 600);

    for _ in 0..1000 {
        match query_tester.sample(15) {
            0 => query_tester.add_existing_company(),
            1 => query_tester.add_new_company(),
            2 => query_tester.update_company_valuation(),
            3 => query_tester.remove_company(true),
            4..6 => query_tester.assign_task_randomly(),
            6 => query_tester.unassign_random_task(),
            7 => query_tester.add_new_task(),
            8..11 => query_tester.company_query_with_validation(),
            11 => {
                let remove = query_tester.sample(2) == 1;
                query_tester.pop_task_with_validation(remove);
            }
            _ => query_tester.task_query_with_validation(),
        }
    }
}
