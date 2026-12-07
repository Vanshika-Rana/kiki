use crate::error::Result;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Explanation {
    pub code: String,
    pub title: String,
    pub plain: String,
    pub fix: String,
}

const RAW: &str = include_str!("../data/errors.json");

pub fn load() -> Result<HashMap<String, Explanation>> {
    let list: Vec<Explanation> = serde_json::from_str(RAW)?;
    Ok(list.into_iter().map(|e| (e.code.clone(), e)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_file_is_valid_json() {
        assert!(load().is_ok());
    }

    #[test]
    fn every_entry_is_filled_in() {
        for e in load().unwrap().values() {
            assert!(
                !e.title.is_empty() && !e.plain.is_empty() && !e.fix.is_empty(),
                "{} is incomplete",
                e.code
            );
        }
    }

    #[test]
    fn the_famous_errors_are_there() {
        let all = load().unwrap();
        for code in ["E0382", "E0502", "E0308", "E0597"] {
            assert!(all.contains_key(code), "missing {}", code);
        }
    }
}
