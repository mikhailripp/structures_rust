use rand::{
    Rng, RngExt,
    distr::{Distribution, Uniform},
};

use super::{
    CompanyID,
    data_tracking::DataTracker,
    input_generation::{VALUATION_MAX, VALUATION_MIN},
};
use super::{RngEngine, WeightedListSelector};
use crate::data_queries::{CompanySelector, Filter, Ordering};

#[derive(Debug, Clone, Copy)]
pub enum CompanySelectorKind {
    Single,
    ValuationRange,
}

#[derive(Debug, Clone, Copy)]
pub enum FilterKind {
    NameContains,
    TaskEquals,
    PriorityInRange,
    All,
}

pub type OrderingKind = Ordering;

#[derive(Clone)]
pub struct QueryGenerator {
    range_selector: WeightedListSelector<CompanySelectorKind>,
    filter_selector: WeightedListSelector<FilterKind>,
    ordering_selector: WeightedListSelector<OrderingKind>,
}

impl QueryGenerator {
    pub fn new(
        range_kinds: Vec<(CompanySelectorKind, u32)>,
        filter_kinds: Vec<(FilterKind, u32)>,
        ordering_kinds: Vec<(OrderingKind, u32)>,
    ) -> Self {
        Self {
            range_selector: WeightedListSelector::new(range_kinds).unwrap(),
            filter_selector: WeightedListSelector::new(filter_kinds).unwrap(),
            ordering_selector: WeightedListSelector::new(ordering_kinds).unwrap(),
        }
    }

    pub fn new_uniform() -> Self {
        Self::new(
            vec![
                (CompanySelectorKind::Single, 1),
                (CompanySelectorKind::ValuationRange, 1),
            ],
            vec![
                (FilterKind::NameContains, 1),
                (FilterKind::TaskEquals, 1),
                (FilterKind::PriorityInRange, 1),
                (FilterKind::All, 1),
            ],
            vec![
                (OrderingKind::CompanyID, 1),
                (OrderingKind::Valuation, 1),
                (OrderingKind::Any, 1),
            ],
        )
    }

    pub fn selectors(mut self, range_kinds: Vec<(CompanySelectorKind, u32)>) -> Self {
        self.range_selector = WeightedListSelector::new(range_kinds).unwrap();
        self
    }

    pub fn filters(mut self, filter_kinds: Vec<(FilterKind, u32)>) -> Self {
        self.filter_selector = WeightedListSelector::new(filter_kinds).unwrap();
        self
    }

    pub fn orderings(mut self, ordering_kinds: Vec<(OrderingKind, u32)>) -> Self {
        self.ordering_selector = WeightedListSelector::new(ordering_kinds).unwrap();
        self
    }

    /// for generating random ranges
    fn get_log_distributed_pair(
        &self,
        rng: &mut RngEngine,
        min_pow: u32,
        max_pow: u32,
    ) -> (u64, u64) {
        let random_power = Uniform::<u32>::new_inclusive(min_pow, max_pow)
            .unwrap()
            .sample(rng);
        let sampling_distribution = Uniform::<u64>::new(0, u64::pow(2, random_power)).unwrap();
        (
            sampling_distribution.sample(rng),
            sampling_distribution.sample(rng),
        )
    }

    pub fn create_partial_query<'a>(
        &self,
        rng: &mut RngEngine,
        data: &'a DataTracker,
    ) -> (CompanySelector, Filter<'a>) {
        let p_company_valid = 0.75;
        let p_name_valid = 0.75;
        let p_task_valid = 0.75;

        let gen_i32_range = |rng: &mut RngEngine, min: i32, max: i32| {
            let center = Uniform::<i32>::new(min, max).unwrap().sample(rng);
            let max_pow = (max - min).abs().ilog2().saturating_sub(1); // subtract 1 to halve the range
            let (sub, add) = self.get_log_distributed_pair(rng, 2, max_pow);
            (
                i32::saturating_sub(center, sub.try_into().unwrap()),
                i32::saturating_add(center, add.try_into().unwrap()),
            )
        };

        let mut company = None;
        let selector = match self.range_selector.get_random_value(rng) {
            CompanySelectorKind::Single => {
                let c = data.get_random_company(rng);
                company = Some(c);
                CompanySelector::Single(if rng.random_bool(p_company_valid) {
                    c.0
                } else {
                    CompanyID(rng.next_u64())
                })
            }
            CompanySelectorKind::ValuationRange => {
                let (lower, upper) = gen_i32_range(rng, VALUATION_MIN, VALUATION_MAX);
                CompanySelector::ValuationRange(lower, upper)
            }
        };
        let filter = match self.filter_selector.get_random_value(rng) {
            FilterKind::NameContains => {
                let used_name = if company.is_some() && rng.random_bool(p_name_valid) {
                    company.unwrap().1
                } else {
                    data.get_random_company(rng).1
                };
                assert!(used_name.is_ascii());
                let substring_len =
                    Uniform::<usize>::new_inclusive(1, usize::min(used_name.len(), 5))
                        .unwrap()
                        .sample(rng);
                let substring_start: usize = Uniform::<usize>::new(
                    0,
                    usize::saturating_sub(used_name.len(), substring_len) + 1,
                )
                .unwrap()
                .sample(rng);
                Filter::NameContains(&used_name[substring_start..(substring_start + substring_len)])
            }
            FilterKind::TaskEquals => {
                let task_id =
                    if company.is_some_and(|c| c.2.is_some()) && rng.random_bool(p_task_valid) {
                        company.unwrap().2.unwrap()
                    } else {
                        data.get_random_task(rng)
                    };
                Filter::TaskEquals(task_id)
            }
            FilterKind::PriorityInRange => {
                let (lower, upper) = gen_i32_range(rng, VALUATION_MIN, 2 * VALUATION_MAX);
                Filter::PriorityInRange(lower, upper)
            }
            FilterKind::All => Filter::All,
        };
        (selector, filter)
    }

    pub fn create_query<'a>(
        &self,
        rng: &mut RngEngine,
        data: &'a DataTracker,
    ) -> (CompanySelector, Filter<'a>, Ordering) {
        let (selector, filter) = self.create_partial_query(rng, data);
        let ordering = *self.ordering_selector.get_random_value(rng);
        (selector, filter, ordering)
    }
}
