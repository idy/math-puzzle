//! Which levels have been finished, as one `puzzle level` line each in
//! `progress.txt` under `GIZLET_SAVE_DIR` (`./save` when unset).

use std::collections::BTreeSet;
use std::path::PathBuf;

pub struct Progress {
    done: BTreeSet<(String, usize)>,
    path: Option<PathBuf>,
}

impl Progress {
    /// Progress kept in memory only, for captures and tests.
    pub fn memory() -> Progress {
        Progress { done: BTreeSet::new(), path: None }
    }

    pub fn from_env() -> Progress {
        let dir = std::env::var_os("GIZLET_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("save"));
        Progress::in_dir(&dir)
    }

    /// Progress saved in `dir`.
    pub fn in_dir(dir: &std::path::Path) -> Progress {
        let path = dir.join("progress.txt");
        let done = std::fs::read_to_string(&path).map(|text| parse(&text)).unwrap_or_default();
        Progress { done, path: Some(path) }
    }

    pub fn is_done(&self, puzzle: &str, level: usize) -> bool {
        self.done.contains(&(puzzle.to_string(), level))
    }

    pub fn count(&self, puzzle: &str) -> usize {
        self.done.iter().filter(|(p, _)| p == puzzle).count()
    }

    pub fn finish(&mut self, puzzle: &str, level: usize) {
        if self.done.insert((puzzle.to_string(), level)) {
            self.write();
        }
    }

    pub fn draft(&self, level: usize) -> Option<String> {
        let path = self.path.as_ref()?.with_file_name(format!("tiling-{level}.txt"));
        std::fs::read_to_string(path).ok()
    }

    pub fn save_draft(&self, level: usize, draft: &str) {
        if let Some(path) = &self.path {
            write_atomic(&path.with_file_name(format!("tiling-{level}.txt")), draft);
        }
    }

    /// Background music is on unless the player turned it off (`music.txt`).
    pub fn music_on(&self) -> bool {
        let Some(path) = &self.path else { return true };
        std::fs::read_to_string(path.with_file_name("music.txt")).map_or(true, |text| text.trim() != "off")
    }

    pub fn set_music(&self, on: bool) {
        if let Some(path) = &self.path {
            write_atomic(&path.with_file_name("music.txt"), if on { "on\n" } else { "off\n" });
        }
    }

    fn write(&self) {
        let Some(path) = &self.path else { return };
        write_atomic(path, &render(&self.done));
    }
}

fn write_atomic(path: &std::path::Path, text: &str) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn parse(text: &str) -> BTreeSet<(String, usize)> {
    text.lines()
        .filter_map(|line| {
            let (p, l) = line.trim().split_once(' ')?;
            Some((p.to_string(), l.trim().parse().ok()?))
        })
        .collect()
}

fn render(done: &BTreeSet<(String, usize)>) -> String {
    done.iter().map(|(p, l)| format!("{p} {l}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_round_trips_and_ignores_junk() {
        let mut done = BTreeSet::new();
        done.insert(("ruler".to_string(), 0));
        done.insert(("poly".to_string(), 2));
        let text = render(&done) + "garbage\nruler x\n";
        assert_eq!(parse(&text), done);
    }

    #[test]
    fn finishing_writes_to_the_save_dir() {
        let dir = std::env::temp_dir().join(format!("math-puzzle-test-{}", std::process::id()));
        let path = dir.join("progress.txt");
        let mut p = Progress { done: BTreeSet::new(), path: Some(path.clone()) };
        p.finish("ruler", 3);
        p.finish("ruler", 3);
        assert_eq!(p.count("ruler"), 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "ruler 3\n");
        let _ = std::fs::remove_dir_all(dir);
    }
}
