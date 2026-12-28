use super::{DataDir, PersistError};
use std::fs;

const MOST_KEPT_ASIDE: usize = 3;

fn made(copy: &str, prefix: &str) -> Option<(i64, u64)> {
    let numbers = copy.strip_prefix(prefix)?.strip_suffix(".json")?;
    let (at, nth) = numbers.rsplit_once('-')?;
    Some((at.parse().ok()?, nth.parse().ok()?))
}

impl DataDir {
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn keep_newest_aside(&self, name: &str, now: i64) -> Result<(), PersistError> {
        let Some(newest) = self.keep_aside(name, now)? else {
            return Ok(());
        };
        let prefix = format!("{}-unreadable-", name.strip_suffix(".json").unwrap_or(name));
        let mut older: Vec<((i64, u64), String)> = self
            .list(&prefix)
            .into_iter()
            .filter(|copy| *copy != newest)
            .filter_map(|copy| Some((made(&copy, &prefix)?, copy)))
            .collect();
        older.sort();
        let extra = older.len().saturating_sub(MOST_KEPT_ASIDE - 1);
        for (_, copy) in older.drain(..extra) {
            let path = self.path(&copy)?;
            let _ = self.fence().commit(|| fs::remove_file(path));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_copy_leaves_the_three_newest_and_files_that_are_not_copies() {
        let folder = tempfile::tempdir().unwrap();
        let dir = DataDir::new(folder.path());
        for (at, nth) in [(5, 1), (7, 9), (7, 10), (6, 2)] {
            dir.write_atomic(&super::super::aside_name("a.json", at, nth), b"older")
                .unwrap();
        }
        let unrelated = ["a-unreadable-mine.json", "ab-unreadable-1-1.json"];
        for name in unrelated {
            dir.write_atomic(name, b"mine").unwrap();
        }
        dir.write_atomic("a.json", b"damaged").unwrap();
        dir.keep_newest_aside("a.json", 1).unwrap();
        let copies = dir.list("a-unreadable-");
        assert_eq!(copies.len(), 4, "{copies:?}");
        assert!(copies[0].starts_with("a-unreadable-1-"));
        assert_eq!(dir.read(&copies[0], 100).unwrap().unwrap(), b"damaged");
        assert_eq!(
            copies[1..],
            [
                "a-unreadable-7-10.json",
                "a-unreadable-7-9.json",
                unrelated[0]
            ]
        );
        assert!(dir.exists(unrelated[1]));
        assert_eq!(dir.read("a.json", 100).unwrap().unwrap(), b"damaged");
    }
}
