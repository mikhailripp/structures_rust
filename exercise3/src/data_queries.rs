use crate::HeapId;
use crate::priority_queue::AddressableHeap;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub struct CompanyID(pub u64);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub struct TaskID(pub u32);

impl From<HeapId> for TaskID {
    fn from(value: HeapId) -> Self {
        TaskID(value.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CompanySelector {
    /// only the company with the specified id
    Single(CompanyID),
    /// only companies whose valuation is in the specified range (inclusive min, exclusive max)
    ValuationRange(i32, i32),
}

#[derive(Debug, Clone, Copy)]
pub enum Filter<'a> {
    /// only companies whose name contains the specified string as substring
    NameContains(&'a str),
    /// only companies whose task is equal to the specified task
    TaskEquals(TaskID),
    /// only companies whose task priority is in the specified range (inclusive min, exclusive max)
    PriorityInRange(i32, i32),
    /// all companies
    All,
}

#[derive(Debug, Clone, Copy)]
pub enum Ordering {
    /// sort ascending by company ID
    CompanyID,
    /// sort ascending by valuation (order for equal valuation is unspecified)
    Valuation,
    /// any ordering is allowed
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CompanyData<'a> {
    pub id: CompanyID,
    pub name: &'a str,
    pub valuation: i32,
}

#[derive(Debug, Clone)]
struct NotPubCompanyData {
    name: String,
    task_id: Option<TaskID>,
    valuation: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskData {
    pub priority: i32,
    pub id: TaskID,
}

/// Must implement the `Clone` trait.
#[derive(Debug, Clone)]
pub struct QueryEngine {
    companies: HashMap<CompanyID, NotPubCompanyData>,
    valuation_to_companies: BTreeMap<i32, HashSet<CompanyID>>,
    tasks: AddressableHeap<i32>,
    task_to_companies: HashMap<TaskID, HashSet<CompanyID>>,
    next_id: u32,
    max_tasks: u32,
}

impl QueryEngine {
    pub fn new(max_num_tasks: usize) -> Self {
        assert!(max_num_tasks <= u32::MAX as usize);
        Self {
            companies: HashMap::new(),
            valuation_to_companies: BTreeMap::new(),
            task_to_companies: HashMap::new(),
            tasks: AddressableHeap::new(max_num_tasks),
            next_id: 0,
            max_tasks: max_num_tasks as u32,
        }
    }

    /// Adds a company. Returns false if a company with this ID already exists and true otherwise.
    pub fn add_company(&mut self, id: CompanyID, company_name: String, valuation: i32) -> bool {
        if self.companies.contains_key(&id) {
            return false;
        }
        self.companies.insert(
            id,
            NotPubCompanyData {
                name: company_name,
                valuation,
                task_id: None,
            },
        );
        self.valuation_to_companies
            .entry(valuation)
            .or_default()
            .insert(id);
        true
    }

    /// Updates the valuation of a company. Returns false if a company with this ID does not exist and true otherwise.
    pub fn update_company_valuation(&mut self, id: CompanyID, valuation: i32) -> bool {
        if let Some(company) = self.companies.get_mut(&id) {
            if valuation == company.valuation {
                return true;
            }
            if let Some(moment_set) = self.valuation_to_companies.get_mut(&company.valuation) {
                moment_set.remove(&id);
                if moment_set.is_empty() {
                    self.valuation_to_companies.remove(&company.valuation);
                }
            }
            if let Some(task_id) = company.task_id {
                let new_task_priority = self.tasks.get_priority(HeapId(task_id.0)).unwrap()
                    - company.valuation
                    + valuation;
                self.tasks
                    .update_priority(HeapId(task_id.0), new_task_priority);
            }
            company.valuation = valuation;
            self.valuation_to_companies
                .entry(valuation)
                .or_default()
                .insert(id);
            return true;
        }
        false
    }

    /// Removes a company. Returns whether a company with this ID was present.
    pub fn remove_company(&mut self, id: CompanyID) -> bool {
        if let Some(company) = self.companies.remove(&id) {
            if let Some(task_id) = company.task_id {
                let new_task_priority =
                    self.tasks.get_priority(HeapId(task_id.0)).unwrap() - company.valuation;
                self.tasks
                    .update_priority(HeapId(task_id.0), new_task_priority);
                if let Some(moment_set) = self.task_to_companies.get_mut(&task_id) {
                    moment_set.remove(&id);
                }
            }
            if let Some(moment_set) = self.valuation_to_companies.get_mut(&company.valuation) {
                moment_set.remove(&id);
                if moment_set.is_empty() {
                    self.valuation_to_companies.remove(&company.valuation);
                }
            }
            return true;
        }
        false
    }

    /// Creates a new task.
    /// The task ID starts at zero for the first task and is then incremented for each new task.
    /// Returns the new ID, or None the maximum number of tasks has already been created.
    pub fn add_task(&mut self) -> Option<TaskID> {
        if self.max_tasks <= self.tasks.len() as u32 {
            return None;
        }
        let new_index = TaskID(self.next_id);
        self.next_id += 1;
        self.tasks.insert(HeapId(new_index.0), 0);
        Some(new_index)
    }

    /// Sets or removes the task for a company.
    /// Returns false if the company or the task does not exist.
    /// Otherwise, returns true.
    pub fn set_task_for_company(&mut self, id: CompanyID, task_id: Option<TaskID>) -> bool {
        if !self.companies.contains_key(&id) {
            return false;
        }
        // if task_id.is_none() {
        //     return false;
        // }
        if task_id.is_some() && !self.tasks.contains(HeapId(task_id.unwrap().0)) {
            return false;
        }
        let company = self.companies.get_mut(&id).unwrap();
        if company.task_id == task_id {
            return true;
        }
        if company.task_id.is_some() {
            let old_priority = self
                .tasks
                .get_priority(HeapId(company.task_id.unwrap().0))
                .unwrap();
            self.tasks.update_priority(
                HeapId(company.task_id.unwrap().0),
                old_priority - company.valuation,
            );
            if let Some(moment_set) = self.task_to_companies.get_mut(&company.task_id.unwrap()) {
                moment_set.remove(&id);
            }
        }
        company.task_id = task_id;
        if let Some(index) = task_id {
            let old_priority = self.tasks.get_priority(HeapId(index.0)).unwrap();
            self.task_to_companies.entry(index).or_default().insert(id);
            self.tasks
                .update_priority(HeapId(index.0), old_priority + company.valuation);
        }
        true
    }

    /// Returns the task which has currently the highest priority. The priority of a task is the sum of the
    /// valuations of the associated companies.
    ///
    /// Returns None if no task exists.
    pub fn get_highest_priority_task(&self) -> Option<TaskData> {
        // match self.heap.top() {
        //     Some((id, p)) => Some(TaskData { priority: p, id: TaskID(id.0) }),
        //     None => None,
        // }
        self.tasks.top().map(|tuple| TaskData {
            priority: tuple.1,
            id: TaskID(tuple.0.0),
        })
        // match self.tasks.top() {
        //     Some(tuple) => Some(TaskData {
        //         priority: tuple.1,
        //         id: TaskID(tuple.0.0),
        //     }),
        //     None => None,
        // }
    }

    fn check_for_filter(
        filter: &Filter,
        not_pub: &NotPubCompanyData,
        tasks: &AddressableHeap<i32>,
    ) -> bool {
        match filter {
            Filter::All => true,
            Filter::NameContains(substring) => not_pub.name.contains(substring),
            Filter::TaskEquals(task_index) => not_pub.task_id == Some(*task_index),
            Filter::PriorityInRange(min, max) => {
                if not_pub.task_id.is_some() {
                    return if let Some(priority) =
                        tasks.get_priority(HeapId(not_pub.task_id.unwrap().0))
                    {
                        *min <= priority && priority < *max
                    } else {
                        false
                    };
                }
                false
            }
        }
    }

    /// Returns the company data for the companies specified by combining `selector` and `filter`.
    /// If `ordering` is not `Ordering::Any`, the returned data must be sorted accordingly.
    pub fn query_companies<'a>(
        &'a mut self,
        selector: CompanySelector,
        filter: Filter<'a>,
        ordering: Ordering,
    ) -> impl Iterator<Item = CompanyData<'a>> + 'a {
        let mut result: Vec<CompanyData<'a>> = Vec::new();
        match selector {
            CompanySelector::Single(id) => {
                if let Some(not_pub) = self.companies.get(&id)
                    && Self::check_for_filter(&filter, not_pub, &self.tasks)
                {
                    result.push(CompanyData {
                        id,
                        name: &not_pub.name,
                        valuation: not_pub.valuation,
                    });
                }
            }
            // CompanySelector::Single(id) => {
            //     if let Some(not_pub) = self.companies.get(&id) {
            //         if Self::check_filter(&filter, not_pub, &self.tasks) {
            //             if let Some(t_id) = not_pub.task_id {
            //                 unique_tasks.insert(t_id);
            //             }
            //         }
            //     }
            // }
            CompanySelector::ValuationRange(minimum, maximum) => {
                for (_, companies) in self.valuation_to_companies.range(minimum..maximum) {
                    for id in companies {
                        if let Some(not_pub) = self.companies.get(id)
                            && Self::check_for_filter(&filter, not_pub, &self.tasks)
                        {
                            result.push(CompanyData {
                                id: *id,
                                name: &not_pub.name,
                                valuation: not_pub.valuation,
                            });
                        }
                    }
                }
            }
        }
        match ordering {
            Ordering::Valuation => result.sort_unstable_by_key(|company| company.valuation),
            Ordering::CompanyID => result.sort_unstable_by_key(|company| company.id),
            Ordering::Any => {}
        }
        result.into_iter()
    }

    /// Returns the associated tasks for the companies specified by combining `selector` and `filter`.
    /// The tasks must be sorted in *descending* order of priority and ID (reversed default order of TaskData)
    /// and each task must be contained exactly once (i.e., the tasks must be deduplicated).
    pub fn query_company_tasks<'a>(
        &'a mut self,
        selector: CompanySelector,
        filter: Filter<'a>,
    ) -> impl Iterator<Item = TaskData> + 'a {
        let mut tasks: HashSet<TaskID> = HashSet::new();
        match selector {
            CompanySelector::ValuationRange(minimum, max) => {
                for (_, companies) in self.valuation_to_companies.range(minimum..max) {
                    for id in companies {
                        if let Some(not_pub) = self.companies.get(id)
                            && Self::check_for_filter(&filter, not_pub, &self.tasks)
                            && not_pub.task_id.is_some()
                        {
                            tasks.insert(not_pub.task_id.unwrap());
                        }
                    }
                }
            }
            CompanySelector::Single(id) => {
                if let Some(not_pub) = self.companies.get(&id)
                    && Self::check_for_filter(&filter, not_pub, &self.tasks)
                    && not_pub.task_id.is_some()
                {
                    tasks.insert(not_pub.task_id.unwrap());
                }
            }
        }
        let mut result: Vec<TaskData> = Vec::with_capacity(tasks.len());
        for id in tasks {
            if let Some(prior) = self.tasks.get_priority(HeapId(id.0)) {
                result.push(TaskData {
                    priority: prior,
                    id,
                });
            }
        }
        result.sort_unstable_by(|first, second| {
            second
                .priority
                .cmp(&first.priority)
                .then_with(|| second.id.cmp(&first.id))
        });
        result.into_iter()
    }

    /// Returns the task which has currently the highest priority and removes it from the data.
    /// The priority of a task is the sum of the valuations of the associated companies.
    ///
    /// Returns None if no task exists.
    pub fn pop_highest_priority_task(&mut self) -> Option<TaskData> {
        let (heap_id, prior) = self.tasks.pop()?;
        // self.companies.get_mut(&cid).unwrap().task_id = None;
        if let Some(company_id) = self.task_to_companies.remove(&TaskID(heap_id.0)) {
            for id in company_id {
                if let Some(company) = self.companies.get_mut(&id) {
                    company.task_id = None;
                }
            }
        }
        Some(TaskData {
            priority: prior,
            id: TaskID(heap_id.0),
        })
    }
}
