use crate::Editor;
use plist::Value;
use std::{
    fs, io,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};

impl Editor {
    pub(super) fn data_dir(&self) -> PathBuf {
        #[cfg(test)]
        let root = self.data_root.path().to_owned();
        #[cfg(not(test))]
        let root = std::env::home_dir()
            .unwrap_or_default()
            .join("Library/Application Support/Homefolio");
        root.join(self.connection.storage_key())
    }
}

pub(super) fn save(path: &Path, value: &Value, overwrite: bool) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    value
        .to_writer_binary(&mut temp)
        .map_err(io::Error::other)?;
    temp.as_file().sync_all()?;
    if overwrite {
        temp.persist(path)?;
    } else {
        temp.persist_noclobber(path)?;
    }
    Ok(())
}
