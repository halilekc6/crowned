//! Eén helper per computer: een lock op een bestand in de datamap.
//! De lock verdwijnt vanzelf zodra het proces stopt, ook bij een crash.
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

/// Some(file) = wij hebben de lock (houd `file` in leven); None = een andere helper heeft hem.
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
        assert!(a.is_some(), "eerste krijgt de lock");
        assert!(acquire(&path).unwrap().is_none(), "tweede wordt geweigerd");
        drop(a);
        assert!(acquire(&path).unwrap().is_some(), "na het loslaten kan het weer");
        std::fs::remove_dir_all(&dir).ok();
    }
}
