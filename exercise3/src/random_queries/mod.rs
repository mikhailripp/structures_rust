use std::{cmp::Reverse, collections::BTreeSet};

use rand::{SeedableRng, distr::Distribution, distr::Uniform};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine; // use specific RNG engine for reproducability

use crate::{CompanyID, Ordering, QueryEngine, TaskID, data_queries::TaskData};

mod data_tracking;
mod input_generation;
mod query_generation;

use data_tracking::DataTracker;
use input_generation::InputGenerator;

pub use query_generation::{CompanySelectorKind, FilterKind, OrderingKind, QueryGenerator};

#[derive(Debug, Clone)]
struct WeightedListSelector<T> {
    distribution: Uniform<u32>,
    values_with_weights: Vec<(T, u32)>,
}

impl<T> WeightedListSelector<T> {
    pub fn new(values_with_weights: Vec<(T, u32)>) -> Option<Self> {
        let summed_weight = values_with_weights.iter().map(|(_, w)| w).sum();
        if summed_weight == 0 {
            return None;
        }

        Some(Self {
            distribution: Uniform::new(0, u32::max(summed_weight, 1)).unwrap(),
            values_with_weights,
        })
    }

    pub fn get_random_value(&self, rng: &mut RngEngine) -> &T {
        let mut index = self.distribution.sample(rng);
        for (value, weight) in &self.values_with_weights {
            if index < *weight {
                return value;
            } else {
                index -= weight;
            }
        }
        unreachable!("The distribution doesn't permit values that go out of range.");
    }
}

#[derive(Clone)]
pub struct QueryTester {
    rng: RngEngine,
    data_tracker: DataTracker,
    input_generator: InputGenerator,
    query_generator: QueryGenerator,
    tested_engine: QueryEngine,
    max_num_tasks: usize,
    next_task_id: u32,
}

impl QueryTester {
    pub fn new(seed: u64, query_generator: QueryGenerator, max_num_tasks: usize) -> Self {
        Self {
            rng: RngEngine::seed_from_u64(seed),
            data_tracker: DataTracker::new(),
            input_generator: InputGenerator::new().unwrap(),
            query_generator,
            tested_engine: QueryEngine::new(max_num_tasks),
            max_num_tasks,
            next_task_id: 0,
        }
    }

    pub fn sample(&mut self, upper: u32) -> u32 {
        let distr = Uniform::<u32>::new(0, upper).unwrap();
        distr.sample(&mut self.rng)
    }

    pub fn add_new_company(&mut self) {
        loop {
            let (id, company_name, valuation) =
                self.input_generator.create_company_data(&mut self.rng);
            if !self.data_tracker.company_exists(id) {
                self.data_tracker
                    .add_company(id, company_name.clone(), valuation);
                assert!(self.tested_engine.add_company(id, company_name, valuation));
                return;
            }
        }
    }

    pub fn add_existing_company(&mut self) {
        let (_, company_name, valuation) = self.input_generator.create_company_data(&mut self.rng);
        let id = self.data_tracker.get_random_company(&mut self.rng).0;
        assert!(!self.tested_engine.add_company(id, company_name, valuation));
    }

    pub fn update_company_valuation(&mut self) {
        let valuation = self.input_generator.create_valuation(&mut self.rng);
        let id = self.data_tracker.get_random_company(&mut self.rng).0;
        self.data_tracker.update_company_valuation(id, valuation);
        assert!(self.tested_engine.update_company_valuation(id, valuation));
    }

    pub fn remove_company(&mut self, check_size: bool) {
        if check_size && self.data_tracker.num_companies() <= 1 {
            return;
        }

        let id = self.data_tracker.get_random_company(&mut self.rng).0;
        self.data_tracker.remove_company(id);
        assert!(self.tested_engine.remove_company(id));
    }

    pub fn add_new_task(&mut self) {
        let task_id = TaskID(self.next_task_id);
        self.next_task_id += 1;
        let engine_task_id = self.tested_engine.add_task();
        assert!(!self.data_tracker.task_exists(task_id));
        assert!(task_id == engine_task_id.unwrap());
        self.data_tracker.add_task(task_id);
        self.assign_task(Some(task_id));
    }

    pub fn assign_task_randomly(&mut self) {
        let task_id = self.data_tracker.get_random_task(&mut self.rng);
        self.assign_task(Some(task_id));
    }

    pub fn unassign_random_task(&mut self) {
        self.assign_task(None);
    }

    fn assign_task(&mut self, task_id: Option<TaskID>) {
        let company_id = self.data_tracker.get_random_company(&mut self.rng).0;
        assert!(self.tested_engine.set_task_for_company(company_id, task_id));
        self.data_tracker.set_task(company_id, task_id);
    }

    pub fn company_query_with_validation(&mut self) {
        let (selector, filter, ordering) = self
            .query_generator
            .create_query(&mut self.rng, &self.data_tracker);
        let result = self
            .tested_engine
            .query_companies(selector, filter, ordering)
            .collect::<Vec<_>>();
        let result_set = result.iter().cloned().collect::<BTreeSet<_>>();
        let expected_result_set = self
            .data_tracker
            .query_companies_unordered(selector, filter)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            result.len(),
            result_set.len(),
            "query={:?}, result={:?}",
            (selector, filter, ordering),
            result
        );
        assert_eq!(
            result_set,
            expected_result_set,
            "query={:?}",
            (selector, filter, ordering)
        );

        // check ordering
        let mut iter = result.iter().peekable();
        while let (Some(first), Some(second)) = (iter.next(), iter.peek()) {
            match ordering {
                Ordering::CompanyID => assert!(first.id <= second.id),
                Ordering::Valuation => assert!(first.valuation <= second.valuation),
                Ordering::Any => {}
            }
        }
    }

    pub fn company_query_returning_ids(&mut self) -> impl Iterator<Item = CompanyID> {
        let (selector, filter, ordering) = self
            .query_generator
            .create_query(&mut self.rng, &self.data_tracker);
        self.tested_engine
            .query_companies(selector, filter, ordering)
            .map(|c_data| c_data.id)
    }

    pub fn task_query_with_validation(&mut self) {
        let (selector, filter) = self
            .query_generator
            .create_partial_query(&mut self.rng, &self.data_tracker);
        let result = self
            .tested_engine
            .query_company_tasks(selector, filter)
            .collect::<Vec<_>>();
        let mut expected_result = self
            .data_tracker
            .query_tasks_unordered(selector, filter)
            .collect::<Vec<_>>();
        expected_result.sort_unstable_by_key(|&t| Reverse(t));
        expected_result.dedup();
        assert_eq!(result, expected_result, "query={:?}", (selector, filter));
    }

    pub fn task_query_returning_ids(&mut self) -> impl Iterator<Item = TaskID> {
        let (selector, filter) = self
            .query_generator
            .create_partial_query(&mut self.rng, &self.data_tracker);
        self.tested_engine
            .query_company_tasks(selector, filter)
            .map(|t_data| t_data.id)
    }

    pub fn pop_task_with_validation(&mut self, check_size: bool) {
        if check_size
            && self.data_tracker.num_companies() <= 50  // heuristic value
            && self.data_tracker.companies_have_same_task()
        {
            return;
        }

        let result = self.tested_engine.pop_highest_priority_task();
        let expected = self
            .data_tracker
            .highest_priority_task(result.map(|t| t.id));
        assert_eq!(result, expected);
        if let Some(task) = expected {
            self.data_tracker.remove_task(task.id);
        }
    }

    pub fn pop_task(&mut self) -> Option<TaskData> {
        let result = self.tested_engine.pop_highest_priority_task();
        if let Some(task) = result {
            self.data_tracker.remove_task(task.id);
        }
        result
    }

    pub fn initialize_data(
        &mut self,
        num_companies: usize,
        num_tasks: usize,
        num_assigned_tasks: usize,
    ) {
        assert!(
            num_companies > 0 && num_tasks <= self.max_num_tasks && num_assigned_tasks >= num_tasks
        );
        for _ in 0..num_companies {
            self.add_new_company();
        }
        for _ in 0..num_tasks {
            self.add_new_task();
        }

        let additional_assignments = num_assigned_tasks - num_tasks;
        for _ in 0..additional_assignments {
            self.assign_task_randomly();
        }
    }
}
