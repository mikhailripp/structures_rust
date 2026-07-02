use std::{
    fs::File,
    io::{self, BufRead, BufReader},
    path::Path,
};

use rand::{
    Rng,
    distr::{Distribution, Uniform},
};

use super::CompanyID;
use super::{RngEngine, WeightedListSelector};

pub const VALUATION_MIN: i32 = -10;
pub const VALUATION_MAX: i32 = 1000;

#[derive(Clone)]
pub struct InputGenerator {
    company_generator: NameGenerator,
}

impl InputGenerator {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            company_generator: NameGenerator::new(
                read_lines("benches/test_data/company_names")?,
                vec![],
                vec![
                    ("", 8),
                    ("Ltd.", 4),
                    ("Inc.", 3),
                    ("Plc.", 2),
                    ("Group", 2),
                    ("& Co.", 2),
                    ("Industries", 1),
                ],
            ),
        })
    }

    pub fn create_valuation(&self, rng: &mut RngEngine) -> i32 {
        Uniform::<i32>::new_inclusive(VALUATION_MIN, VALUATION_MAX)
            .unwrap()
            .sample(rng)
    }

    pub fn create_company_data(&self, rng: &mut RngEngine) -> (CompanyID, String, i32) {
        let id = CompanyID(rng.next_u64());
        let name = self.company_generator.next_name(rng);
        let valuation = self.create_valuation(rng);
        (id, name, valuation)
    }
}

fn read_lines<P>(filename: P) -> io::Result<Vec<String>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    BufReader::new(file).lines().collect()
}

#[derive(Clone)]
struct NameGenerator {
    name_distribution: Uniform<usize>,
    base_names: Vec<String>,
    prefix_selector: Option<WeightedListSelector<&'static str>>,
    suffix_selector: Option<WeightedListSelector<&'static str>>,
}

impl NameGenerator {
    fn new(
        base_names: Vec<String>,
        prefixes: Vec<(&'static str, u32)>,
        suffixes: Vec<(&'static str, u32)>,
    ) -> Self {
        Self {
            name_distribution: Uniform::new(0, base_names.len()).unwrap(),
            base_names,
            prefix_selector: WeightedListSelector::new(prefixes),
            suffix_selector: WeightedListSelector::new(suffixes),
        }
    }

    fn next_name(&self, rng: &mut RngEngine) -> String {
        let name = &self.base_names[self.name_distribution.sample(rng)];
        let mut choose_pre_or_suffix = |selector: &Option<WeightedListSelector<&'static str>>| {
            selector
                .as_ref()
                .map(|s| *s.get_random_value(rng))
                .filter(|val| !val.is_empty())
        };

        let prefix = choose_pre_or_suffix(&self.prefix_selector);
        let suffix = choose_pre_or_suffix(&self.suffix_selector);
        match (prefix, suffix) {
            (Some(p), Some(s)) => format!("{p} {name} {s}"),
            (Some(p), None) => format!("{p} {name}"),
            (None, Some(s)) => format!("{name} {s}"),
            (None, None) => name.clone(),
        }
    }
}
