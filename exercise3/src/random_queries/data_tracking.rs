use std::mem;

use hashbrown::HashMap;
use rand::distr::{Distribution, Uniform};

use super::{CompanyID, RngEngine, TaskID};
use crate::data_queries::{CompanyData, CompanySelector, Filter, TaskData};

#[derive(Default, Debug, Clone)]
pub struct DataTracker {
    companies: Vec<(CompanyID, String, i32, Option<TaskID>)>,
    company_id_to_index: HashMap<CompanyID, usize>,
    tasks: Vec<Option<TaskData>>,
    task_id_to_index: HashMap<TaskID, usize>,
    tasks_idx_to_companies: Vec<Vec<CompanyID>>,
}

impl DataTracker {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn add_company(&mut self, id: CompanyID, company_name: String, valuation: i32) {
        assert!(!self.company_id_to_index.contains_key(&id));
        self.company_id_to_index.insert(id, self.companies.len());
        self.companies.push((id, company_name, valuation, None));
    }

    pub fn update_company_valuation(&mut self, id: CompanyID, valuation: i32) {
        let idx = self.company_id_to_index[&id];
        let old_valuation = mem::replace(&mut self.companies[idx].2, valuation);
        let task_id = self.companies[idx].3;
        if let Some(t) = task_id {
            if let Some(&t) = self.task_id_to_index.get(&t) {
                self.tasks[t].as_mut().unwrap().priority += valuation - old_valuation;
            }
        }
    }

    pub fn remove_company(&mut self, id: CompanyID) {
        let idx = self.company_id_to_index.remove(&id).unwrap();
        let (removed_id, _, valuation, task_id) = self.companies.swap_remove(idx);
        assert!(id == removed_id);
        if let Some(swapped_company) = self.companies.get(idx) {
            self.company_id_to_index
                .entry(swapped_company.0)
                .insert(idx);
        }
        if let Some(t) = task_id {
            if let Some(&t) = self.task_id_to_index.get(&t) {
                self.tasks[t].as_mut().unwrap().priority -= valuation;
            }
        }
    }

    pub fn company_exists(&self, id: CompanyID) -> bool {
        self.company_id_to_index.contains_key(&id)
    }

    pub fn num_companies(&self) -> usize {
        self.companies.len()
    }

    pub fn companies_have_same_task(&self) -> bool {
        let mut task = None;
        for c in self.companies.iter() {
            if let Some(task_id) = c.3 {
                if task.is_some_and(|id| id != task_id) {
                    return false;
                } else {
                    task = Some(task_id);
                }
            } else {
                return false;
            }
        }
        true
    }

    pub fn get_random_company(&self, rng: &mut RngEngine) -> (CompanyID, &str, Option<TaskID>) {
        let c_index = Uniform::<usize>::new(0, self.companies.len())
            .unwrap()
            .sample(rng);
        let (id, name, _, task_id) = &self.companies[c_index];
        (*id, name, *task_id)
    }

    pub fn add_task(&mut self, id: TaskID) {
        assert!(!self.task_id_to_index.contains_key(&id));
        self.task_id_to_index.insert(id, self.tasks.len());
        self.tasks.push(Some(TaskData { priority: 0, id }));
        self.tasks_idx_to_companies.push(Vec::new());
    }

    pub fn task_exists(&self, id: TaskID) -> bool {
        self.task_id_to_index.contains_key(&id)
    }

    pub fn get_random_task(&self, rng: &mut RngEngine) -> TaskID {
        assert!(!self.task_id_to_index.is_empty());
        loop {
            let t_index = Uniform::<usize>::new(0, self.tasks.len())
                .unwrap()
                .sample(rng);
            if let Some(task) = self.tasks[t_index] {
                return task.id;
            }
        }
    }

    pub fn set_task(&mut self, company_id: CompanyID, task_id: Option<TaskID>) {
        let company_idx: usize = self.company_id_to_index[&company_id];
        let valuation = self.companies[company_idx].2;
        let old_task = mem::replace(&mut self.companies[company_idx].3, task_id);
        if let Some(t) = task_id {
            let task_idx = self.task_id_to_index[&t];
            self.tasks_idx_to_companies[task_idx].push(company_id);
            self.tasks[task_idx].as_mut().unwrap().priority += valuation;
        }
        if let Some(t) = old_task {
            if let Some(&t) = self.task_id_to_index.get(&t) {
                self.tasks[t].as_mut().unwrap().priority -= valuation;
            }
        }
    }

    pub fn remove_task(&mut self, task_id: TaskID) {
        let task_idx = self.task_id_to_index.remove(&task_id).unwrap();
        self.tasks[task_idx] = None;
    }

    pub fn highest_priority_task(&self, preferred_id: Option<TaskID>) -> Option<TaskData> {
        self.tasks
            .iter()
            .filter_map(|t| t.filter(|t| self.task_id_to_index.contains_key(&t.id)))
            .max_by_key(|t| {
                if Some(t.id) == preferred_id {
                    (t.priority, TaskID(u32::MAX))
                } else {
                    (t.priority, t.id)
                }
            })
    }

    fn query_unordered<'a>(
        &'a self,
        selector: CompanySelector,
        filter: Filter<'a>,
    ) -> impl Iterator<Item = (CompanyID, &'a str, i32, Option<TaskID>)> + 'a {
        let range_fn = move |&(company_id, _, valuation, _)| match selector {
            CompanySelector::Single(id) => id == company_id,
            CompanySelector::ValuationRange(min, max) => (min..max).contains(&valuation),
        };
        let filter_fn = move |company: &(_, String, _, Option<TaskID>)| match filter {
            Filter::NameContains(substr) => company.1.contains(substr),
            Filter::TaskEquals(task_id) => company
                .3
                .is_some_and(|id| id == task_id && self.task_id_to_index.contains_key(&task_id)),
            Filter::PriorityInRange(min, max) => company.3.is_some_and(|task_id| {
                self.task_id_to_index
                    .get(&task_id)
                    .is_some_and(|&task_idx| {
                        (min..max).contains(&self.tasks[task_idx].unwrap().priority)
                    })
            }),
            Filter::All => true,
        };

        self.companies
            .iter()
            .filter(move |&company| range_fn(company) && filter_fn(company))
            .map(|c| self.company_filtered(c))
    }

    pub fn query_companies_unordered<'a>(
        &'a self,
        selector: CompanySelector,
        filter: Filter<'a>,
    ) -> impl Iterator<Item = CompanyData<'a>> + 'a {
        self.query_unordered(selector, filter)
            .map(|(id, company_name, valuation, _)| CompanyData {
                id,
                name: company_name,
                valuation,
            })
    }

    pub fn query_tasks_unordered<'a>(
        &'a self,
        selector: CompanySelector,
        filter: Filter<'a>,
    ) -> impl Iterator<Item = TaskData> + 'a {
        self.query_unordered(selector, filter)
            .filter_map(|(_, _, _, task_id)| {
                task_id.map(|id| self.tasks[self.task_id_to_index[&id]].unwrap())
            })
    }

    fn company_filtered<'a>(
        &self,
        (id, name, valuation, task_id): &'a (CompanyID, String, i32, Option<TaskID>),
    ) -> (CompanyID, &'a str, i32, Option<TaskID>) {
        (
            *id,
            name,
            *valuation,
            task_id.filter(|t| self.task_id_to_index.contains_key(t)),
        )
    }
}
