use std::{collections::BTreeSet, i32, mem};

use meta_mission::{
    CompanyData, CompanyID, CompanySelector, Filter, Ordering, QueryEngine,
    random_queries::{FilterKind, QueryGenerator, QueryTester},
};
mod tests_common;
use ntest::{assert_false, assert_true};
use tests_common::assert_company_matches;

#[test]
fn inserts_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);
}

#[test]
fn handles_duplicate_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_false!(engine.add_company(CompanyID(7), String::from("Company X"), 13));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);
}

#[test]
fn updates_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_true!(engine.update_company_valuation(CompanyID(7), 42));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 42);
}

#[test]
fn updates_company_with_query() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_true!(engine.update_company_valuation(CompanyID(7), 42));

    let mut result = engine.query_companies(
        CompanySelector::ValuationRange(0, 42),
        Filter::All,
        Ordering::Any,
    );
    assert_true!(result.next().is_none());
    mem::drop(result);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(42, 43),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 42);
}

#[test]
fn updates_invalid_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_false!(engine.update_company_valuation(CompanyID(13), 42));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);
}

#[test]
fn queries_non_existing_company() {
    let mut engine = QueryEngine::new(0);
    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(0)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_eq!(result, None);
}

#[test]
fn removes_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_true!(engine.remove_company(CompanyID(7)));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_eq!(result, None);
}

#[test]
fn removes_invalid_company() {
    let mut engine = QueryEngine::new(0);
    assert_true!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));
    assert_false!(engine.remove_company(CompanyID(13)));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);
}

#[test]
fn inserts_company_after_query() {
    let mut engine = QueryEngine::new(0);
    assert!(engine.add_company(CompanyID(7), String::from("Company 7"), 10));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);

    assert!(engine.add_company(CompanyID(1), String::from("Company 1"), 1));
    assert!(engine.add_company(CompanyID(2), String::from("Company 2"), 2));

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(7)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 7, "Company 7", 10);
    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(1)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 1, "Company 1", 1);
    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(2)),
            Filter::All,
            Ordering::Any,
        )
        .next();
    assert_company_matches(result, 2, "Company 2", 2);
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
    let mut engine = QueryEngine::new(0);
    for c in COMPANIES {
        engine.add_company(c.id, c.name.to_owned(), c.valuation);
    }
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
fn company_query_selector() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(13)),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[2]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(87151)),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(9876)),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &COMPANIES);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(9, 11),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[1], COMPANIES[3], COMPANIES[4]]);
    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(9, 9),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(9, 10),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(9, 11),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[1], COMPANIES[3], COMPANIES[4]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(100, 900),
            Filter::All,
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);
}

#[test]
fn company_query_filter() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::NameContains("13"),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[COMPANIES[2]]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::NameContains("X"),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &[]);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::NameContains("Company"),
            Ordering::Any,
        )
        .collect();
    assert_set_equals(&result, &COMPANIES);
}

#[test]
fn company_query_order() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::All,
            Ordering::CompanyID,
        )
        .collect::<Vec<_>>();
    assert_eq!(result, COMPANIES);

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(i32::MIN, i32::MAX),
            Filter::All,
            Ordering::Valuation,
        )
        .collect::<Vec<_>>();

    let expected1 = [
        COMPANIES[2],
        COMPANIES[4],
        COMPANIES[1],
        COMPANIES[3],
        COMPANIES[0],
    ];
    let expected2 = [
        COMPANIES[2],
        COMPANIES[4],
        COMPANIES[3],
        COMPANIES[1],
        COMPANIES[0],
    ];
    let success = (result == expected1) || (result == expected2);
    assert!(
        success,
        "Result does not match expectation:\nresult={result:?}\nexpected1={expected1:?}\nexpected2={expected2:?}"
    );
}

#[test]
fn company_queries_combined() {
    let mut engine = setup_data();

    let result = engine
        .query_companies(
            CompanySelector::ValuationRange(-15, 100),
            Filter::NameContains("3"),
            Ordering::Valuation,
        )
        .collect::<Vec<_>>();
    assert_eq!(result, [COMPANIES[2], COMPANIES[3]]);

    let result = engine
        .query_companies(
            CompanySelector::Single(CompanyID(1)),
            Filter::NameContains("3"),
            Ordering::CompanyID,
        )
        .collect::<Vec<_>>();
    assert_eq!(result, []);
}

#[test]
fn randomized_ten_companies() {
    let mut query_tester = QueryTester::new(
        37,
        QueryGenerator::new_uniform()
            .filters(vec![(FilterKind::NameContains, 1), (FilterKind::All, 1)]),
        0,
    );
    query_tester.initialize_data(10, 0, 0);

    for _ in 0..100 {
        query_tester.company_query_with_validation();
    }
}

#[test]
fn randomized_ten_companies_with_updates() {
    let mut query_tester = QueryTester::new(
        37,
        QueryGenerator::new_uniform()
            .filters(vec![(FilterKind::NameContains, 1), (FilterKind::All, 1)]),
        0,
    );
    query_tester.initialize_data(10, 0, 0);

    for _ in 0..1000 {
        match query_tester.sample(10) {
            0 => query_tester.add_existing_company(),
            1 => query_tester.add_new_company(),
            2 => query_tester.update_company_valuation(),
            3 => query_tester.remove_company(true),
            _ => query_tester.company_query_with_validation(),
        }
    }
}

#[test]
fn randomized_thousand_companies() {
    let mut query_tester = QueryTester::new(
        37,
        QueryGenerator::new_uniform()
            .filters(vec![(FilterKind::NameContains, 1), (FilterKind::All, 1)]),
        0,
    );
    query_tester.initialize_data(1000, 0, 0);

    for _ in 0..5000 {
        match query_tester.sample(10) {
            0 => query_tester.add_existing_company(),
            1 => query_tester.add_new_company(),
            2 => query_tester.update_company_valuation(),
            3 => query_tester.remove_company(true),
            _ => query_tester.company_query_with_validation(),
        }
    }
}
