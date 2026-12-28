//! Receive the Shell's asynchronous selection before dispatching --open to
//! either a new window or the existing instance. Never guess from timestamps.
use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Component, Path, PathBuf, Prefix},
    time::Duration,
};

unsafe extern "C" {
    fn fm_shell_select(folder: *const u16, result: *mut u16, wait_ms: u32);
}

pub fn receive(folder: &Path) -> Option<PathBuf> {
    // Avoid network namespace resolution and leave explicit file opens alone.
    let Component::Prefix(prefix) = folder.components().next()? else {
        return None;
    };
    if !matches!(prefix.kind(), Prefix::Disk(_)) || !folder.is_dir() {
        return None;
    }
    let path: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    // The Shell requires an STA with a message pump. Keep it separate from
    // the application's COM apartment and bound the wait if Explorer hangs.
    std::thread::Builder::new()
        .name("shell-select".into())
        .spawn(move || {
            let mut result = [0u16; 256];
            // SAFETY: path is NUL terminated and the synchronous native receiver
            // copies at most 256 UTF-16 units without retaining either pointer.
            unsafe { fm_shell_select(path.as_ptr(), result.as_mut_ptr(), 250) };
            let _ = tx.send(result);
        })
        .ok()?;
    let result = rx.recv_timeout(Duration::from_millis(750)).ok()?;
    let leaf = OsString::from_wide(&result[..result.iter().position(|&c| c == 0)?]);
    let child = direct_child(folder, Path::new(&leaf))?;
    child.is_file().then_some(child)
}

fn direct_child(folder: &Path, leaf: &Path) -> Option<PathBuf> {
    let Component::Normal(name) = leaf.components().next()? else {
        return None;
    };
    (name == leaf.as_os_str() && !name.as_encoded_bytes().contains(&b':'))
        .then(|| folder.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_selection_only_accepts_a_literal_child() {
        let folder = Path::new(r"C:\Downloads");
        for invalid in ["", ".", "..", r"..\a", r"C:\other", "a/b", "a:stream", "a/"] {
            assert!(direct_child(folder, Path::new(invalid)).is_none());
        }
        let name = Path::new("下载 (2) %TEMP%.run");
        assert_eq!(direct_child(folder, name), Some(folder.join(name)));
    }
}
