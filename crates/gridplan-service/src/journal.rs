//! Events in a file: one JSON document per line, only ever added to.
//!
//! The file is all there is. A cursor is the position of a line in it, so a reader that keeps the
//! cursor of its last page gets every later event once and in order, also after a restart of
//! either side.

use serde::Serialize;
use serde_json::Value;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// Most events of one page.
pub const MOST: usize = 500;

/// A file of events, written by one service.
#[derive(Debug)]
pub struct Journal {
    path: PathBuf,
    writing: Mutex<()>,
}

/// Some events and where to go on.
#[derive(Clone, Debug, Serialize)]
pub struct Page {
    /// The events, oldest first.
    pub items: Vec<Value>,
    /// Where the next page starts. On the last page, where the next event will be.
    pub next_cursor: String,
}

/// Why there is no page.
#[derive(Debug)]
pub enum NoPage {
    /// The journal has no such position: start again without a cursor.
    Cursor,
    /// The file cannot be read.
    Unreadable(String),
}

impl Journal {
    /// The journal in this file, which appears with its first event. What a crash left of a line
    /// nobody has read yet is cut off.
    ///
    /// # Errors
    /// The file cannot be read or changed.
    pub fn open(path: &Path) -> std::io::Result<Journal> {
        match std::fs::read(path) {
            Ok(bytes) => {
                let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |at| at + 1);
                if whole < bytes.len() {
                    OpenOptions::new().write(true).open(path)?.set_len(whole as u64)?;
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        Ok(Journal { path: path.into(), writing: Mutex::new(()) })
    }

    /// Adds an event. It is on the disk when this returns.
    ///
    /// # Errors
    /// The file cannot be written. Nobody sees half an event.
    pub fn append(&self, event: &Value) -> std::io::Result<()> {
        let _alone = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        let before = file.metadata()?.len();
        let line = format!("{event}\n");
        file.write_all(line.as_bytes()).and_then(|()| file.sync_data()).inspect_err(|_| {
            let _ = file.set_len(before);
        })
    }

    /// The events from this cursor on, or from the first; at most `limit` and [`MOST`].
    ///
    /// # Errors
    /// An unknown cursor or a file that cannot be read.
    pub fn page(&self, cursor: Option<&str>, limit: usize) -> Result<Page, NoPage> {
        let unreadable = |e: std::io::Error| NoPage::Unreadable(e.to_string());
        let mut at: u64 = cursor.map_or(Ok(0), str::parse).map_err(|_| NoPage::Cursor)?;
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound && at == 0 => {
                return Ok(Page { items: Vec::new(), next_cursor: "0".into() });
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(NoPage::Cursor),
            Err(e) => return Err(unreadable(e)),
        };
        let mut file = BufReader::new(file);
        if at > 0 {
            // A position is one only right after a line.
            file.seek(SeekFrom::Start(at - 1)).map_err(unreadable)?;
            let mut before = [0];
            file.read_exact(&mut before).map_err(|_| NoPage::Cursor)?;
            if before != *b"\n" {
                return Err(NoPage::Cursor);
            }
        }
        let mut items = Vec::new();
        let mut line = Vec::new();
        while items.len() < limit.clamp(1, MOST) {
            line.clear();
            file.read_until(b'\n', &mut line).map_err(unreadable)?;
            // The end, or a line that is being written.
            if line.last() != Some(&b'\n') {
                break;
            }
            items.push(serde_json::from_slice(&line).map_err(|e| NoPage::Unreadable(e.to_string()))?);
            at += line.len() as u64;
        }
        Ok(Page { items, next_cursor: at.to_string() })
    }

    /// Hands over every event, oldest first, one at a time.
    ///
    /// # Errors
    /// What is wrong, with the line that is no event.
    pub fn each(&self, mut take: impl FnMut(Value)) -> Result<(), String> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        let (mut file, mut line) = (BufReader::new(file), Vec::new());
        for number in 1_u64.. {
            line.clear();
            file.read_until(b'\n', &mut line).map_err(|e| e.to_string())?;
            // The end, or a line that is being written.
            if line.last() != Some(&b'\n') {
                break;
            }
            take(serde_json::from_slice(&line).map_err(|e| {
                format!("line {number} is no event ({e}); every line is one JSON document, so repair it or take it out")
            })?);
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("gridplan-journal-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    fn all(journal: &Journal) -> Result<Vec<Value>, String> {
        let mut all = Vec::new();
        journal.each(|event| all.push(event)).map(|()| all)
    }

    #[test]
    fn a_damaged_line_is_named() {
        let path = file("damaged");
        std::fs::write(&path, "{\"id\":1}\n<<<<<<< HEAD\n{\"id\":2}\n").unwrap();
        let wrong = all(&Journal::open(&path).unwrap()).unwrap_err();
        assert!(wrong.starts_with("line 2 is no event"), "{wrong}");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_reader_that_stops_anywhere_misses_nothing() {
        let path = file("reader");
        let journal = Journal::open(&path).unwrap();
        assert_eq!(journal.page(None, 10).unwrap().next_cursor, "0");
        let events: Vec<Value> = (0..7).map(|n| json!({ "id": n, "data": "ü".repeat(n) })).collect();
        for event in &events {
            journal.append(event).unwrap();
        }
        for limit in 1..9 {
            let (mut read, mut cursor) = (Vec::new(), None);
            loop {
                // Reader and service start again for every page.
                let page = Journal::open(&path).unwrap().page(cursor.as_deref(), limit).unwrap();
                assert!(page.items.len() <= limit);
                cursor = Some(page.next_cursor);
                if page.items.is_empty() {
                    break;
                }
                read.extend(page.items);
            }
            assert_eq!(read, events);
        }
        assert_eq!(all(&journal).unwrap(), events);
        for made_up in ["1", "999999", "-1", "x", ""] {
            assert!(matches!(journal.page(Some(made_up), 1), Err(NoPage::Cursor)), "{made_up}");
        }
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(journal.page(Some("5"), 1), Err(NoPage::Cursor)));
    }

    #[test]
    fn half_an_event_is_never_read_and_gone_after_a_restart() {
        let path = file("crash");
        std::fs::write(&path, "{\"id\":1}\n{\"id\":").unwrap();
        let before = Journal { path: path.clone(), writing: Mutex::new(()) };
        assert_eq!(all(&before).unwrap(), [json!({ "id": 1 })]);
        let journal = Journal::open(&path).unwrap();
        journal.append(&json!({ "id": 2 })).unwrap();
        assert_eq!(all(&journal).unwrap(), [json!({ "id": 1 }), json!({ "id": 2 })]);
        std::fs::remove_file(&path).unwrap();
    }
}
