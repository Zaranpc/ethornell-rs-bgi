use super::read_directory_names;
use std::{
    collections::{HashMap, HashSet},
    ffi::CString,
    fs::File,
    io,
    os::{fd::{AsRawFd, FromRawFd}, unix::ffi::OsStrExt},
    path::{Component, Path},
};

#[derive(Debug, Default)]
struct Names {
    exact: HashSet<Vec<u8>>,
    // None denotes a folded key with several spellings.
    folded: HashMap<Vec<u8>, Option<Vec<u8>>>,
}

impl Names {
    fn read(dir: &File) -> io::Result<Self> {
        let mut names = Self::default();
        for name in read_directory_names(dir)? {
            let name = name.into_bytes();
            let folded = name.to_ascii_lowercase();
            if folded.starts_with(b".ethornell-") {
                continue;
            }
            names.folded.entry(folded).and_modify(|entry| *entry = None)
                .or_insert_with(|| Some(name.clone()));
            names.exact.insert(name);
        }
        Ok(names)
    }

    fn resolve<'a>(&'a self, name: &'a [u8]) -> io::Result<&'a [u8]> {
        if self.exact.contains(name) {
            return Ok(name);
        }
        match self.folded.get(&name.to_ascii_lowercase()) {
            Some(Some(name)) => Ok(name),
            Some(None) => Err(io::Error::new(io::ErrorKind::InvalidInput,
                "ambiguous case-insensitive filename")),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }
}

/// One index per held root, shared by clones of the session policy. Only actual
/// directory entries are stored, never the names of probes that miss.
/// A cached miss does not open, stat or duplicate any file descriptor. A hit
/// merely supplies a spelling; it still needs a descriptor-relative walk.
#[derive(Debug, Default)]
pub(super) struct DirectoryProbeIndex {
    dirs: HashMap<Vec<u8>, Names>,
    entries: usize,
    #[cfg(test)]
    pub(super) listings: usize,
    #[cfg(test)]
    pub(super) walks: usize,
}

impl DirectoryProbeIndex {
    pub(super) fn clear(&mut self) {
        self.dirs.clear();
        self.entries = 0;
    }

    pub(super) fn resolve(&mut self, root: &File, path: &Path) -> io::Result<Vec<CString>> {
        let mut key = Vec::new();
        let mut resolved = Vec::new();
        for part in path.components() {
            let Component::Normal(part) = part else { continue };
            if !self.dirs.contains_key(&key) {
                #[cfg(test)]
                { self.listings += 1; }
                let dir = open_resolved(root, &resolved, true)?;
                let names = Names::read(&dir)?;
                if self.dirs.len() >= 128 || self.entries + names.exact.len() > 200_000 {
                    self.clear();
                }
                self.entries += names.exact.len();
                self.dirs.insert(key.clone(), names);
            }
            let name = self.dirs[&key].resolve(part.as_bytes())?;
            if !key.is_empty() {
                key.push(b'/');
            }
            key.extend_from_slice(name);
            resolved.push(CString::new(name)?);
        }
        Ok(resolved)
    }
}

/// Reopen from the held root, not a cached subdirectory FD: even if a listed
/// entry is replaced, a symlink must never authorize IO through it.
pub(super) fn open_resolved(root: &File, path: &[CString], directory: bool) -> io::Result<File> {
    let mut dir = None;
    for (i, part) in path.iter().enumerate() {
        let parent = dir.as_ref().unwrap_or(root);
        let flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK
            | if i + 1 < path.len() || directory { libc::O_DIRECTORY } else { 0 };
        let fd = unsafe { libc::openat(parent.as_raw_fd(), part.as_ptr(), flags) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        dir = Some(unsafe { File::from_raw_fd(fd) });
    }
    match dir {
        Some(dir) => Ok(dir),
        None if directory => root.try_clone(),
        None => Err(io::ErrorKind::InvalidInput.into()),
    }
}

pub(super) struct InvalidateOnDrop<'a>(pub(super) std::sync::MutexGuard<'a, DirectoryProbeIndex>);
impl Drop for InvalidateOnDrop<'_> {
    fn drop(&mut self) {
        // Also invalidate after failures: creating a parent or a rename may
        // commit before a later operation (e.g. fsync) returns an error.
        self.0.clear();
    }
}
