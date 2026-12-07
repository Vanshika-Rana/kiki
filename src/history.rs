use crate::error::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn file_path() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".kiki").join("history.json"))
}

pub type Counts = HashMap<String, u32>;

pub fn load() -> Result<Counts> {
    let Some(path) = file_path() else {
        return Ok(Counts::new());
    };
    if !path.exists() {
        return Ok(Counts::new());
    }
    let text = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

pub fn record(codes: &[String]) -> Result<()> {
    let Some(path) = file_path() else {
        return Ok(());
    };
    let mut counts = load()?;
    for code in codes {
        *counts.entry(code.clone()).or_insert(0) += 1;
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, serde_json::to_string_pretty(&counts)?)?;
    Ok(())
}

pub fn top(counts: &Counts, n: usize) -> Vec<(String, u32)> {
    let mut list: Vec<(String, u32)> = counts.iter().map(|(c, n)| (c.clone(), *n)).collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_sorts_biggest_first() {
        let mut counts = Counts::new();
        counts.insert("E0382".into(), 5);
        counts.insert("E0502".into(), 9);
        counts.insert("E0308".into(), 5);
        let best = top(&counts, 2);
        assert_eq!(
            best,
            vec![("E0502".to_string(), 9), ("E0308".to_string(), 5)]
        );
    }
}
