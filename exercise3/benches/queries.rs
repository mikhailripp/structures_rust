use std::{hint::black_box, time::Duration};

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use meta_mission::{
    CompanyID, TaskID,
    random_queries::{CompanySelectorKind, FilterKind, OrderingKind, QueryGenerator, QueryTester},
};

const DEFAULT_SELECTOR_DISTRIBUTION: [(CompanySelectorKind, u32); 2] = [
    (CompanySelectorKind::Single, 1),
    (CompanySelectorKind::ValuationRange, 1),
];
const DEFAULT_FILTER_DISTRIBUTION: [(FilterKind, u32); 4] = [
    (FilterKind::NameContains, 1),
    (FilterKind::TaskEquals, 1),
    (FilterKind::PriorityInRange, 2),
    (FilterKind::All, 3),
];
const DEFAULT_ORDERING_DISTRIBUTION: [(OrderingKind, u32); 3] = [
    (OrderingKind::CompanyID, 1),
    (OrderingKind::Valuation, 1),
    (OrderingKind::Any, 1),
];

fn default_generator() -> QueryGenerator {
    QueryGenerator::new(
        DEFAULT_SELECTOR_DISTRIBUTION.into(),
        DEFAULT_FILTER_DISTRIBUTION.into(),
        DEFAULT_ORDERING_DISTRIBUTION.into(),
    )
}

fn run_company_query(tester: &mut QueryTester, id_list: &mut Vec<CompanyID>, validate: bool) {
    if validate {
        tester.company_query_with_validation();
    } else {
        id_list.extend(tester.company_query_returning_ids());
    }
}

fn run_company_query_take_first(
    tester: &mut QueryTester,
    id_list: &mut Vec<CompanyID>,
    validate: bool,
) {
    if validate {
        tester.company_query_with_validation();
    } else {
        id_list.extend(tester.company_query_returning_ids().next());
    }
}

fn run_task_query(tester: &mut QueryTester, id_list: &mut Vec<TaskID>, validate: bool) {
    if validate {
        tester.task_query_with_validation();
    } else {
        id_list.extend(tester.task_query_returning_ids());
    }
}

fn pop_task(tester: &mut QueryTester, id_list: &mut Vec<TaskID>, validate: bool) {
    if validate {
        tester.pop_task_with_validation(false);
    } else {
        if let Some(t) = tester.pop_task() {
            id_list.push(t.id);
        }
    }
}

pub fn query_only_companies(c: &mut Criterion) {
    let query_tester = QueryTester::new(
        37,
        default_generator().filters(vec![(FilterKind::NameContains, 1), (FilterKind::All, 2)]),
        0,
    );

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();

        for _ in 0..500 {
            match tester.sample(10) {
                0 => tester.add_new_company(),
                _ => run_company_query(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(100000, 0, 0);
        c.bench_function("queries_company_simple", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();

        for _ in 0..500 {
            match tester.sample(7) {
                0 => tester.add_existing_company(),
                1 => tester.add_new_company(),
                2 => tester.update_company_valuation(),
                3 => tester.remove_company(false),
                _ => run_company_query(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(150000, 0, 0);
        c.bench_function("queries_company_diverse", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }
}

pub fn mixed_company_queries(c: &mut Criterion) {
    let query_tester = QueryTester::new(37, default_generator(), 50000);

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool, queries: usize| {
        let mut id_list = Vec::new();

        for _ in 0..queries {
            match tester.sample(20) {
                0 => tester.add_existing_company(),
                1 => tester.add_new_company(),
                2 => tester.remove_company(false),
                3..8 => tester.assign_task_randomly(),
                8..10 => tester.unassign_random_task(),
                _ => run_company_query(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(5000, 2000, 4000);
        c.bench_function("queries_company_mixed_small", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false, 10000),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true, 10000);
    }

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(100000, 25000, 75000);
        c.bench_function("queries_company_mixed", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false, 1000),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true, 1000);
    }

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool, queries: usize| {
        let mut id_list = Vec::new();

        for _ in 0..queries {
            match tester.sample(20) {
                0 => tester.add_existing_company(),
                1 => tester.add_new_company(),
                2 => tester.remove_company(false),
                3..8 => tester.assign_task_randomly(),
                8..10 => tester.unassign_random_task(),
                _ => run_company_query_take_first(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(100000, 25000, 75000);
        c.bench_function("queries_company_take_first", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false, 1000),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true, 1000);
    }
}

pub fn task_queries(c: &mut Criterion) {
    let query_tester = QueryTester::new(37, default_generator(), 100000);

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();

        for _ in 0..1000 {
            match tester.sample(20) {
                0 => tester.add_new_task(),
                1 => tester.add_new_company(),
                2 => tester.remove_company(false),
                4..5 => tester.update_company_valuation(),
                5..10 => tester.assign_task_randomly(),
                10..12 => tester.unassign_random_task(),
                12..14 => run_task_query(&mut tester, &mut id_list, validate),
                _ => pop_task(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(100000, 50000, 75000);
        c.bench_function("queries_task_mixed", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();

        for _ in 0..2500 {
            match tester.sample(15) {
                0..2 => tester.add_new_task(),
                2..5 => tester.update_company_valuation(),
                5..10 => tester.assign_task_randomly(),
                10..12 => tester.unassign_random_task(),
                _ => pop_task(&mut tester, &mut id_list, validate),
            }
        }
        black_box(id_list)
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(50000, 45000, 45000);
        c.bench_function("queries_task_updates", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }
}

pub fn all_queries(c: &mut Criterion) {
    let query_tester = QueryTester::new(37, default_generator(), 50000);

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();
        let mut task_id_list = Vec::new();

        for _ in 0..1000 {
            match tester.sample(20) {
                0 => tester.add_existing_company(),
                1 => tester.add_new_company(),
                2 => tester.remove_company(false),
                3..6 => tester.assign_task_randomly(),
                6..8 => tester.unassign_random_task(),
                8..10 => tester.add_new_task(),
                10..14 => run_company_query(&mut tester, &mut id_list, validate),
                14..18 => run_task_query(&mut tester, &mut task_id_list, validate),
                _ => pop_task(&mut tester, &mut task_id_list, validate),
            }
        }
        black_box((id_list, task_id_list))
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(100000, 25000, 75000);
        c.bench_function("queries_all_mixed", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }

    let perform_bench_for_tester = |mut tester: QueryTester, validate: bool| {
        let mut id_list = Vec::new();
        let mut task_id_list = Vec::new();

        for _ in 0..100000 {
            match tester.sample(20) {
                0 => tester.add_existing_company(),
                1..7 => tester.add_new_company(),
                7..13 => tester.remove_company(false),
                13..15 => tester.add_new_task(),
                15 => tester.assign_task_randomly(),
                16 => tester.unassign_random_task(),
                17 => run_company_query(&mut tester, &mut id_list, validate),
                18 => run_task_query(&mut tester, &mut task_id_list, validate),
                _ => pop_task(&mut tester, &mut task_id_list, validate),
            }
        }
        black_box((id_list, task_id_list))
    };

    {
        let mut tester = query_tester.clone();
        tester.initialize_data(4000, 2000, 3000);
        c.bench_function("queries_all_high_turnover", |b| {
            b.iter_batched(
                || tester.clone(),
                |tester| perform_bench_for_tester(tester, false),
                BatchSize::PerIteration,
            )
        });
        perform_bench_for_tester(tester.clone(), true);
    }
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = query_only_companies, mixed_company_queries, all_queries, task_queries
);
criterion_main!(benches);
