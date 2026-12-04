//! Explicit, local, persistent memory for user-approved notes.
//!
//! Memory is opt-in: callers choose the backing file and explicitly add or
//! forget entries. The store never reads arbitrary directories or infers facts.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

/// One user-approved memory entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    pub id: u64,
    pub text: String,
}

/// Append-only local memory with explicit deletion support.
#[derive(Debug, Clone)]
pub struct MemoryStore {
    path: PathBuf,
}

impl MemoryStore {
    /// Opens a store at an explicitly selected file path.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Persists a non-empty user-approved note and returns its stable ID.
    pub fn remember(&self, text: &str) -> io::Result<Memory> {
        let text = text.trim();
        if text.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "memory text cannot be empty",
            ));
        }

        let entries = self.list()?;
        let id = entries
            .iter()
            .map(|entry| entry.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| io::Error::other("memory ID space exhausted"))?;

        self.ensure_parent()?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{id}\t{}", encode_hex(text.as_bytes()))?;
        file.sync_data()?;

        Ok(Memory {
            id,
            text: text.to_owned(),
        })
    }

    /// Loads all persisted entries. Corrupt records are reported, not ignored.
    pub fn list(&self) -> io::Result<Vec<Memory>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }

        let file = File::open(&self.path)?;
        let mut entries = Vec::new();
        for (line_number, line) in BufReader::new(file).lines().enumerate() {
            let line = line?;
            let (id, encoded) = line
                .split_once('\t')
                .ok_or_else(|| invalid_record(line_number + 1, "missing field separator"))?;
            let id = id
                .parse::<u64>()
                .map_err(|_| invalid_record(line_number + 1, "invalid memory ID"))?;
            let bytes =
                decode_hex(encoded).map_err(|message| invalid_record(line_number + 1, message))?;
            let text = String::from_utf8(bytes)
                .map_err(|_| invalid_record(line_number + 1, "memory text is not UTF-8"))?;
            entries.push(Memory { id, text });
        }
        Ok(entries)
    }

    /// Removes one entry. Returns false when its ID does not exist.
    pub fn forget(&self, id: u64) -> io::Result<bool> {
        let entries = self.list()?;
        if !entries.iter().any(|entry| entry.id == id) {
            return Ok(false);
        }

        self.ensure_parent()?;
        let temporary = temporary_path(&self.path);
        let result = (|| {
            let mut file = File::create(&temporary)?;
            for entry in entries.into_iter().filter(|entry| entry.id != id) {
                writeln!(file, "{}\t{}", entry.id, encode_hex(entry.text.as_bytes()))?;
            }
            file.sync_all()?;
            fs::rename(&temporary, &self.path)?;
            Ok::<(), io::Error>(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        Ok(true)
    }

    fn ensure_parent(&self) -> io::Result<()> {
        if let Some(parent) = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        Ok(())
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

fn invalid_record(line: usize, reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid memory record on line {line}: {reason}"),
    )
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn decode_hex(encoded: &str) -> Result<Vec<u8>, &'static str> {
    if !encoded.len().is_multiple_of(2) {
        return Err("hex data has an odd length");
    }
    let mut bytes = Vec::with_capacity(encoded.len() / 2);
    let (pairs, _) = encoded.as_bytes().as_chunks::<2>();
    for pair in pairs {
        let high = hex_value(pair[0]).ok_or("hex data contains an invalid digit")?;
        let low = hex_value(pair[1]).ok_or("hex data contains an invalid digit")?;
        bytes.push((high << 4) | low);
    }
    Ok(bytes)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TestStore(PathBuf);

    impl TestStore {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("jadoo-memory-{}-{id}.db", std::process::id()));
            Self(path)
        }
    }

    impl Drop for TestStore {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            let _ = fs::remove_file(temporary_path(&self.0));
        }
    }

    #[test]
    fn entries_survive_reopening_the_store() {
        let file = TestStore::new();
        let first = MemoryStore::new(&file.0);
        let saved = first.remember("  prefers concise answers  ").unwrap();
        let reopened = MemoryStore::new(&file.0);
        assert_eq!(reopened.list().unwrap(), vec![saved]);
    }

    #[test]
    fn forgetting_removes_only_the_selected_entry() {
        let file = TestStore::new();
        let store = MemoryStore::new(&file.0);
        let first = store.remember("first").unwrap();
        let second = store.remember("second").unwrap();
        assert!(store.forget(first.id).unwrap());
        assert!(!store.forget(first.id).unwrap());
        assert_eq!(store.list().unwrap(), vec![second]);
    }

    #[test]
    fn rejects_empty_memory() {
        let file = TestStore::new();
        let store = MemoryStore::new(&file.0);
        assert_eq!(
            store.remember("  ").unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
}
