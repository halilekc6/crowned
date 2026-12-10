//! One helper per computer: a lock on a file in the data directory.
//! The lock disappears automatically when the process stops, even on a crash.
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

/// Some(file) = we hold the lock (keep `file` alive); None = another helper holds it.
pub fn acquire(path: &Path) -> io::Result<Option<File>> {
    let f = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
    match f.try_lock() {
        Ok(()) => Ok(Some(f)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_holder_is_refused_until_first_is_dropped() {
        let dir = std::env::temp_dir().join(format!("crw-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("helper.lock");

        let a = acquire(&path).unwrap();
        assert!(a.is_some(), "first one gets the lock");
        assert!(acquire(&path).unwrap().is_none(), "second one is refused");
        drop(a);
        assert!(acquire(&path).unwrap().is_some(), "after release it works again");
        std::fs::remove_dir_all(&dir).ok();
    }
}
