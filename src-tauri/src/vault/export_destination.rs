//! Export destinations must not replace an open database or its local mirror.
use std::path::{Path, PathBuf};

const INVALID: &str = "EXPORT_DESTINATION_INVALID";
const SOURCE: &str = "EXPORT_DESTINATION_IS_OPEN_DATABASE";

/// Resolve an existing parent without reading any file contents. Replacing a
/// symbolic target is refused instead of silently replacing the link itself.
pub(crate) fn resolve_destination(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() || super::file_io::is_document_uri(path) {
        return Err(INVALID.into());
    }
    let filename = path.file_name().ok_or(INVALID)?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let name: Vec<_> = filename.encode_wide().collect();
        if name.contains(&(b':' as u16)) || matches!(name.last(), Some(32 | 46)) {
            return Err(INVALID.into());
        }
    }
    match std::fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() || meta.file_type().is_symlink() => return Err(INVALID.into()),
        Ok(_) => return path.canonicalize().map_err(|_| INVALID.into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(INVALID.into()),
    }
    let parent = path
        .parent()
        .ok_or(INVALID)?
        .canonicalize()
        .map_err(|_| INVALID)?;
    if !parent.is_dir() {
        return Err(INVALID.into());
    }
    Ok(parent.join(filename))
}

pub(crate) fn refuse_open_sources(destination: &Path, sources: &[PathBuf]) -> Result<(), String> {
    for source in sources {
        let file_uri;
        let source = if super::file_io::is_document_uri(source) {
            let uri = url::Url::parse(source.to_str().ok_or(INVALID)?).map_err(|_| INVALID)?;
            if uri.scheme() == "content" {
                continue;
            }
            file_uri = uri.to_file_path().map_err(|_| INVALID)?;
            file_uri.as_path()
        } else {
            source.as_path()
        };
        // Missing/deleted source files still reserve their original location.
        // Resolve the nearest surviving ancestor, so an unrelated removed
        // source directory does not disable every encrypted export.
        let location = reserved_location(source)?;
        if same_location(destination, &location)? {
            return Err(SOURCE.into());
        }
    }
    Ok(())
}

/// Mobile document destinations reserve all open local URIs too. SAF document
/// IDs are opaque: compare decoded IDs and authority, including tree grants.
#[cfg(mobile)]
pub(crate) fn refuse_document_sources(
    destination: &Path,
    sources: &[PathBuf],
) -> Result<(), String> {
    let destination = url::Url::parse(destination.to_str().ok_or(INVALID)?).map_err(|_| INVALID)?;
    if destination.scheme() == "file" {
        let path = destination.to_file_path().map_err(|_| INVALID)?;
        let path = resolve_destination(&path)?;
        return refuse_open_sources(&path, sources);
    }
    if destination.scheme() != "content" || destination.host_str().is_none() {
        return Err(INVALID.into());
    }
    let identity = document_identity(&destination)?;
    for source in sources {
        if !super::file_io::is_document_uri(source) {
            continue;
        }
        let source = url::Url::parse(source.to_str().ok_or(INVALID)?).map_err(|_| INVALID)?;
        if source.scheme() == "content" && document_identity(&source)? == identity {
            return Err(SOURCE.into());
        }
    }
    Ok(())
}

#[cfg(mobile)]
fn document_identity(uri: &url::Url) -> Result<(String, Option<u16>, Vec<u8>), String> {
    let path = uri
        .path()
        .split_once("/document/")
        .map_or(uri.path(), |(_, document)| document);
    let mut decoded = Vec::with_capacity(path.len());
    let mut input = path.bytes();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = char::from(input.next().ok_or(INVALID)?)
                .to_digit(16)
                .ok_or(INVALID)?;
            let low = char::from(input.next().ok_or(INVALID)?)
                .to_digit(16)
                .ok_or(INVALID)?;
            decoded.push((high * 16 + low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    Ok((
        uri.host_str().ok_or(INVALID)?.to_owned(),
        uri.port(),
        decoded,
    ))
}

#[cfg(windows)]
fn same_location(left: &Path, right: &Path) -> Result<bool, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Globalization::{CompareStringOrdinal, CSTR_EQUAL};
    let left: Vec<_> = left.as_os_str().encode_wide().collect();
    let right: Vec<_> = right.as_os_str().encode_wide().collect();
    let left_len = i32::try_from(left.len()).map_err(|_| INVALID)?;
    let right_len = i32::try_from(right.len()).map_err(|_| INVALID)?;
    // Explicit UTF-16 lengths preserve Unicode/8.3 names without lossy ASCII
    // comparison; both buffers remain owned through the readonly native call.
    let comparison =
        unsafe { CompareStringOrdinal(left.as_ptr(), left_len, right.as_ptr(), right_len, 1) };
    if comparison == 0 {
        return Err(INVALID.into());
    }
    Ok(comparison == CSTR_EQUAL)
}

#[cfg(not(windows))]
fn same_location(left: &Path, right: &Path) -> Result<bool, String> {
    Ok(left == right)
}

fn reserved_location(source: &Path) -> Result<PathBuf, String> {
    if !source.is_absolute() {
        return Err(INVALID.into());
    }
    let mut ancestor = source;
    let mut suffix = Vec::new();
    loop {
        match ancestor.canonicalize() {
            Ok(mut location) => {
                for component in suffix.into_iter().rev() {
                    location.push(component);
                }
                return Ok(location);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                suffix.push(ancestor.file_name().ok_or(INVALID)?.to_owned());
                ancestor = ancestor.parent().ok_or(INVALID)?;
            }
            Err(_) => return Err(INVALID.into()),
        }
    }
}
