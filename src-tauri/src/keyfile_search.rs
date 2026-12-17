//! KeePass-style drive-root suggestions. Never read key contents or recurse.

use serde::Serialize;
use std::collections::HashSet;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;

const MAX_ENTRIES_PER_ROOT: usize = 4096;
const MAX_SUGGESTIONS: usize = 128;
const MAX_ROOTS: usize = 128;
const SEARCH_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(target_os = "linux")]
const MAX_MOUNTINFO_BYTES: u64 = 1024 * 1024;
#[cfg(any(target_os = "linux", test))]
const MAX_MOUNTINFO_LINES: usize = 4096;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KeyfileSuggestions {
    pub paths: Vec<String>,
    pub incomplete: bool,
    pub supported: bool,
}

#[derive(Clone, Debug, Default)]
struct RootCandidates {
    roots: Vec<PathBuf>,
    incomplete: bool,
}

#[cfg(any(windows, test))]
fn eligible_drive(kind: u32, removable: bool) -> bool {
    matches!(kind, 0 | 3 | 4 | 6) || (kind == 2 && removable)
}

#[cfg(windows)]
fn drive_roots(removable: bool) -> RootCandidates {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    // Both calls use only valid NUL-terminated drive-root strings. They do not
    // open/read keyfiles. Readiness/access errors are handled by read_dir.
    let drives = unsafe { GetLogicalDrives() };
    if drives == 0 {
        return RootCandidates {
            incomplete: true,
            ..Default::default()
        };
    }
    RootCandidates {
        roots: (0..26)
            .filter(|index| drives & (1 << index) != 0)
            .filter_map(|index| {
                let root = format!("{}:\\", char::from(b'A' + index));
                let wide: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
                eligible_drive(unsafe { GetDriveTypeW(wide.as_ptr()) }, removable)
                    .then(|| PathBuf::from(root))
            })
            .collect(),
        incomplete: false,
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn drive_roots(_: bool) -> RootCandidates {
    RootCandidates::default()
}

#[cfg(any(target_os = "linux", test))]
#[derive(Clone, Debug, Eq, PartialEq)]
struct UnixMount {
    mount_point: String,
    major_minor: String,
    filesystem: String,
}

#[cfg(any(target_os = "linux", test))]
fn unescape_mountinfo(field: &[u8]) -> Option<Vec<u8>> {
    let digit = |byte: u8| match byte {
        b'0'..=b'7' => Some(byte - b'0'),
        _ => None,
    };
    let mut decoded = Vec::with_capacity(field.len());
    let mut index = 0;
    while index < field.len() {
        if field[index] != b'\\' {
            decoded.push(field[index]);
            index += 1;
            continue;
        }
        if index + 3 >= field.len() {
            return None;
        }
        let high = digit(field[index + 1])?;
        if high > 3 {
            return None;
        }
        let middle = digit(field[index + 2])?;
        let low = digit(field[index + 3])?;
        decoded.push((high << 6) | (middle << 3) | low);
        index += 4;
    }
    Some(decoded)
}

#[cfg(any(target_os = "linux", test))]
fn valid_unix_mount_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.contains('\0')
        && path
            .split('/')
            .all(|component| component != "." && component != "..")
}

#[cfg(any(target_os = "linux", test))]
fn parse_linux_mountinfo(text: &[u8]) -> (Vec<UnixMount>, bool) {
    let mut mounts = Vec::new();
    let mut incomplete = text.is_empty();
    for (index, raw_line) in text.split_inclusive(|byte| *byte == b'\n').enumerate() {
        if index >= MAX_MOUNTINFO_LINES {
            incomplete = true;
            break;
        }
        let line = raw_line.strip_suffix(b"\n").unwrap_or(raw_line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        // mountinfo separates fields with ASCII whitespace and escapes path
        // whitespace as octal. Do not split a valid path containing Unicode
        // whitespace such as U+00A0.
        let fields = line
            .split(u8::is_ascii_whitespace)
            .filter(|field| !field.is_empty())
            .collect::<Vec<_>>();
        let Some(separator) = fields
            .iter()
            .position(|field| *field == &b"-"[..])
        else {
            incomplete = true;
            continue;
        };
        if fields.len() < separator + 2 || separator < 6 {
            incomplete = true;
            continue;
        }
        // Bind and subvolume mounts repeat a walkable portion of another
        // filesystem. Only a mount whose superblock root is "/" is a volume root.
        if fields[3] != &b"/"[..] {
            continue;
        }
        let Some(decoded) = unescape_mountinfo(fields[4]) else {
            incomplete = true;
            continue;
        };
        let Ok(mount_point) = String::from_utf8(decoded) else {
            // One arbitrary non-UTF-8 Unix pathname must not prevent other
            // mounted roots from being inspected.
            incomplete = true;
            continue;
        };
        if !valid_unix_mount_path(&mount_point) {
            incomplete = true;
            continue;
        }
        let Ok(major_minor) = std::str::from_utf8(fields[2]) else {
            incomplete = true;
            continue;
        };
        let Ok(filesystem) = std::str::from_utf8(fields[separator + 1]) else {
            incomplete = true;
            continue;
        };
        mounts.push(UnixMount {
            mount_point,
            major_minor: major_minor.to_owned(),
            filesystem: filesystem.to_owned(),
        });
    }
    (mounts, incomplete)
}

#[cfg(any(target_os = "linux", test))]
fn local_unix_filesystem(kind: &str) -> bool {
    matches!(
        kind,
        "ext2"
            | "ext3"
            | "ext4"
            | "xfs"
            | "btrfs"
            | "f2fs"
            | "jfs"
            | "reiserfs"
            | "bcachefs"
            | "zfs"
            | "nilfs2"
            | "vfat"
            | "msdos"
            | "exfat"
            | "ntfs"
            | "ntfs3"
            | "fuseblk"
            | "hfs"
            | "hfsplus"
            | "apfs"
    )
}

#[cfg(any(target_os = "linux", test))]
fn removable_mount_location(mount_point: &str) -> bool {
    mount_point.starts_with("/media/") || mount_point.starts_with("/run/media/")
}

#[cfg(any(target_os = "linux", test))]
fn select_linux_root_strings(
    mounts: &[UnixMount],
    include_removable: bool,
    mut removable_lookup: impl FnMut(&str) -> Option<bool>,
) -> (Vec<String>, bool) {
    let mut roots = vec!["/".to_owned()];
    let mut seen = HashSet::from(["/".to_owned()]);
    let mut incomplete = false;
    for mount in mounts {
        if mount.mount_point == "/"
            || !valid_unix_mount_path(&mount.mount_point)
            || !local_unix_filesystem(&mount.filesystem)
        {
            continue;
        }
        let removable = match removable_lookup(&mount.major_minor) {
            Some(value) => Some(value),
            None if removable_mount_location(&mount.mount_point) => Some(true),
            None if include_removable => Some(true),
            None => None,
        };
        let Some(removable) = removable else {
            // Device-mapper and other virtual block layering may not expose the
            // parent device's removable bit through the mount's major:minor.
            // Fail closed when removable roots are disabled and direct the user
            // to manual browsing instead of silently scanning an unknown root.
            incomplete = true;
            continue;
        };
        if removable && !include_removable {
            continue;
        }
        if !seen.insert(mount.mount_point.clone()) {
            continue;
        }
        if roots.len() >= MAX_ROOTS {
            incomplete = true;
            break;
        }
        roots.push(mount.mount_point.clone());
    }
    roots.sort();
    (roots, incomplete)
}

#[cfg(any(target_os = "linux", test))]
fn block_device_removable_from(device: &Path) -> Option<bool> {
    for ancestor in device.ancestors().take(24) {
        let Ok(value) = std::fs::read_to_string(ancestor.join("removable")) else {
            continue;
        };
        match value.trim() {
            "0" => return Some(false),
            "1" => return Some(true),
            _ => {}
        }
    }
    None
}

#[cfg(any(target_os = "linux", test))]
fn valid_block_device_id(value: &str) -> bool {
    let Some((major, minor)) = value.split_once(':') else {
        return false;
    };
    !major.is_empty()
        && !minor.is_empty()
        && !minor.contains(':')
        && value.len() <= 32
        && value.bytes().all(|byte| byte.is_ascii_digit() || byte == b':')
}

#[cfg(any(target_os = "linux", test))]
fn block_device_removable(sysfs: &Path, major_minor: &str) -> Option<bool> {
    if !valid_block_device_id(major_minor) {
        return None;
    }
    let device = std::fs::canonicalize(sysfs.join("dev").join("block").join(major_minor)).ok()?;
    block_device_removable_from(&device)
}

#[cfg(target_os = "linux")]
fn drive_roots(removable: bool) -> RootCandidates {
    use std::io::Read;

    let mut bytes = Vec::new();
    let read = std::fs::File::open("/proc/self/mountinfo").and_then(|file| {
        file.take(MAX_MOUNTINFO_BYTES + 1).read_to_end(&mut bytes)
    });
    if !read.is_ok_and(|_| bytes.len() as u64 <= MAX_MOUNTINFO_BYTES) {
        return RootCandidates {
            roots: vec![PathBuf::from("/")],
            incomplete: true,
        };
    }
    let (mounts, mut incomplete) = parse_linux_mountinfo(&bytes);
    let (roots, capped) = select_linux_root_strings(&mounts, removable, |major_minor| {
        block_device_removable(Path::new("/sys"), major_minor)
    });
    incomplete |= capped;
    RootCandidates {
        roots: roots.into_iter().map(PathBuf::from).collect(),
        incomplete,
    }
}

#[cfg(any(target_os = "macos", test))]
fn mounted_volume_roots(base: &Path, include_removable: bool) -> RootCandidates {
    if !include_removable {
        return RootCandidates::default();
    }
    let entries = match std::fs::read_dir(base) {
        Ok(entries) => entries,
        Err(_) => {
            return RootCandidates {
                incomplete: true,
                ..Default::default()
            };
        }
    };
    let mut result = RootCandidates::default();
    for (index, entry) in entries.enumerate() {
        if index >= MAX_ENTRIES_PER_ROOT {
            result.incomplete = true;
            break;
        }
        let Ok(entry) = entry else {
            result.incomplete = true;
            continue;
        };
        let Ok(kind) = entry.file_type() else {
            result.incomplete = true;
            continue;
        };
        // file_type does not follow symlinks, aliases or mount junctions.
        if !kind.is_dir() {
            continue;
        }
        // The caller always adds "/", so leave one slot for the fixed root.
        if result.roots.len() >= MAX_ROOTS - 1 {
            result.incomplete = true;
            break;
        }
        result.roots.push(entry.path());
    }
    result.roots.sort();
    result
}

#[cfg(target_os = "macos")]
fn drive_roots(removable: bool) -> RootCandidates {
    let mut result = RootCandidates {
        roots: vec![PathBuf::from("/")],
        incomplete: false,
    };
    if removable {
        let volumes = mounted_volume_roots(Path::new("/Volumes"), true);
        result.roots.extend(volumes.roots);
        result.incomplete |= volumes.incomplete;
    }
    result
}

fn collect(roots: Vec<PathBuf>) -> KeyfileSuggestions {
    let mut result = KeyfileSuggestions {
        supported: true,
        ..Default::default()
    };
    let mut roots = roots;
    if roots.len() > MAX_ROOTS {
        roots.truncate(MAX_ROOTS);
        result.incomplete = true;
    }
    let mut seen = HashSet::new();
    for root in roots {
        let entries = match std::fs::read_dir(root) {
            Ok(entries) => entries,
            Err(_) => {
                result.incomplete = true;
                continue;
            }
        };
        for (index, entry) in entries.enumerate() {
            if index >= MAX_ENTRIES_PER_ROOT || result.paths.len() >= MAX_SUGGESTIONS {
                result.incomplete = true;
                break;
            }
            let Ok(entry) = entry else {
                result.incomplete = true;
                continue;
            };
            let Ok(kind) = entry.file_type() else {
                result.incomplete = true;
                continue;
            };
            // file_type does not follow symlinks, directories or junctions.
            if !kind.is_file() {
                continue;
            }
            let path = entry.path();
            let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
                continue;
            };
            if !extension.eq_ignore_ascii_case("key") && !extension.eq_ignore_ascii_case("keyx") {
                continue;
            }
            let Some(path) = path.to_str() else {
                result.incomplete = true;
                continue;
            };
            if seen.insert(path.to_lowercase()) {
                result.paths.push(path.to_owned());
            }
        }
    }
    result.paths.sort();
    result
}

async fn run_bounded(
    gate: Arc<Semaphore>,
    timeout: Duration,
    job: impl FnOnce() -> KeyfileSuggestions + Send + 'static,
) -> KeyfileSuggestions {
    let incomplete = || KeyfileSuggestions {
        supported: true,
        incomplete: true,
        ..Default::default()
    };
    let Ok(permit) = gate.try_acquire_owned() else {
        return incomplete();
    };
    let work = tokio::task::spawn_blocking(move || {
        // A timed-out filesystem read may keep running. Its permit stays in the
        // worker, preventing repeated prompts from spawning unlimited reads.
        let _permit = permit;
        job()
    });
    match tokio::time::timeout(timeout, work).await {
        Ok(Ok(result)) => result,
        _ => incomplete(),
    }
}

pub(crate) async fn search(enabled: bool, removable: bool) -> KeyfileSuggestions {
    let supported = cfg!(any(windows, target_os = "linux", target_os = "macos"));
    if !enabled || !supported {
        return KeyfileSuggestions {
            supported,
            ..Default::default()
        };
    }
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    let gate = GATE.get_or_init(|| Arc::new(Semaphore::new(1))).clone();
    run_bounded(gate, SEARCH_TIMEOUT, move || {
        let candidates = drive_roots(removable);
        let mut result = collect(candidates.roots);
        result.incomplete |= candidates.incomplete;
        result
    })
    .await
}

#[cfg(test)]
mod tests;
