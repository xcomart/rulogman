//! A directory that exists only in a test: what a session that has come up
//! hands the file panel when the listing, not the filesystem, is the subject.

use std::path::PathBuf;

use futures::channel::mpsc::UnboundedSender;

use crate::files::{FileEntry, FileError, FileSource};

/// Where the shelf stands, and where a session on it starts.
pub(crate) const SHELF: &str = "/srv/shelf";

/// A source whose every directory holds the same numbered files.
pub(crate) struct Shelf {
    files: usize,
}

impl Shelf {
    /// `files` files, from `file-0000` up.
    pub(crate) fn of(files: usize) -> Self {
        Self { files }
    }
}

/// The failure every call that is not a listing answers with.
fn unused(call: &str) -> FileError {
    FileError::Backend(format!("a shelf has no {call}"))
}

#[async_trait::async_trait(?Send)]
impl FileSource for Shelf {
    async fn home(&self) -> Result<String, FileError> {
        Ok(SHELF.to_owned())
    }

    async fn realpath(&self, path: &str) -> Result<String, FileError> {
        Ok(path.to_owned())
    }

    async fn read_dir(&self, _path: &str) -> Result<Vec<FileEntry>, FileError> {
        Ok((0..self.files)
            .map(|index| FileEntry {
                name: format!("file-{index:04}"),
                is_dir: false,
                is_symlink: false,
                size: 0,
            })
            .collect())
    }

    async fn mkdir(&self, _path: &str) -> Result<(), FileError> {
        Err(unused("mkdir"))
    }

    async fn remove_file(&self, _path: &str) -> Result<(), FileError> {
        Err(unused("remove_file"))
    }

    async fn remove_dir(&self, _path: &str) -> Result<(), FileError> {
        Err(unused("remove_dir"))
    }

    async fn rename(&self, _old: &str, _new: &str) -> Result<(), FileError> {
        Err(unused("rename"))
    }

    async fn copy_in(
        &self,
        _local: PathBuf,
        _dir: &str,
        _progress: Option<UnboundedSender<u64>>,
    ) -> Result<String, FileError> {
        Err(unused("copy_in"))
    }

    async fn copy_out(
        &self,
        _path: &str,
        _local: PathBuf,
        _progress: Option<UnboundedSender<u64>>,
    ) -> Result<(), FileError> {
        Err(unused("copy_out"))
    }

    async fn writable(&self, _path: &str) -> bool {
        false
    }

    fn is_local(&self) -> bool {
        false
    }
}
