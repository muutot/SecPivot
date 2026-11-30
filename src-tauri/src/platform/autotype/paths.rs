//! Native path placeholders. Paths are terminal text, never commands or I/O targets.

use super::AutotypeError;
use zeroize::Zeroizing;

fn valid_path(value: &str) -> Result<(), AutotypeError> {
    if value.len() > 64 * 1024 || value.chars().any(char::is_control) {
        return Err(AutotypeError::Policy("AUTOTYPE_PATH_INVALID".into()));
    }
    Ok(())
}

/// Match UrlUtil's lexical rules, including trailing separators, dot files,
/// Windows drive roots and dots in parent directories. No path normalization.
pub(crate) fn database_path_value(
    path: &str,
    name: &str,
    windows: bool,
) -> Result<Option<String>, AutotypeError> {
    if !matches!(
        name,
        "DB_PATH" | "DB_DIR" | "DOCDIR" | "DB_NAME" | "DB_BASENAME" | "DB_EXT"
    ) {
        return Ok(None);
    }
    valid_path(path)?;
    let separator = path.rfind(|ch| ch == '/' || (windows && ch == '\\'));
    let file = &path[separator.map_or(0, |offset| offset + 1)..];
    let value = match name {
        "DB_PATH" => path,
        "DB_DIR" | "DOCDIR" => &path[..separator.unwrap_or(0)],
        "DB_NAME" => file,
        "DB_BASENAME" => &file[..file.rfind('.').unwrap_or(file.len())],
        "DB_EXT" => file.rsplit_once('.').map_or("", |(_, extension)| extension),
        _ => unreachable!("checked path component"),
    };
    Ok(Some(value.to_owned()))
}

#[derive(Default)]
pub(crate) struct SequencePaths {
    app_dir: Option<Zeroizing<String>>,
    program_files_x86: Option<Zeroizing<String>>,
}

impl SequencePaths {
    /// Capture each process/system path lazily once per compilation. This
    /// never enumerates environment variables or resolves a user-selected file.
    pub(crate) fn resolve(&mut self, name: &str) -> Result<Option<String>, AutotypeError> {
        let value = match name {
            "ENV_DIRSEP" => return Ok(Some(std::path::MAIN_SEPARATOR.to_string())),
            "APPDIR" => {
                if self.app_dir.is_none() {
                    let exe = std::env::current_exe()
                        .map_err(|_| AutotypeError::Policy("AUTOTYPE_PATH_UNAVAILABLE".into()))?;
                    let path = exe
                        .to_str()
                        .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_PATH_INVALID".into()))?;
                    let directory =
                        database_path_value(path, "DB_DIR", cfg!(target_os = "windows"))?
                            .expect("known directory projection");
                    self.app_dir = Some(Zeroizing::new(directory));
                }
                self.app_dir
                    .as_ref()
                    .expect("captured executable directory")
            }
            "ENV_PROGRAMFILES_X86" => {
                if self.program_files_x86.is_none() {
                    self.program_files_x86 = Some(Zeroizing::new(program_files_x86()?));
                }
                self.program_files_x86
                    .as_ref()
                    .expect("captured program directory")
            }
            _ => return Ok(None),
        };
        valid_path(value)?;
        Ok(Some(value.to_string()))
    }
}

#[cfg(target_os = "windows")]
fn program_files_x86() -> Result<String, AutotypeError> {
    if let Some(value) = std::env::var_os("ProgramFiles(x86)").filter(|value| !value.is_empty()) {
        let value = value
            .into_string()
            .map_err(|_| AutotypeError::Policy("AUTOTYPE_PATH_INVALID".into()))?;
        valid_path(&value)?;
        return Ok(value);
    }
    // KeePass falls back to SpecialFolder.ProgramFiles, rather than inventing
    // a drive path or trusting a second environment variable.
    use windows_sys::Win32::UI::Shell::{SHGetFolderPathW, CSIDL_PROGRAM_FILES};
    let mut buffer = [0u16; 260];
    // SAFETY: the Shell API writes at most MAX_PATH UTF-16 units to this owned
    // buffer. Null window/token select the current process's known folder.
    let result = unsafe {
        SHGetFolderPathW(
            std::ptr::null_mut(),
            CSIDL_PROGRAM_FILES as i32,
            std::ptr::null_mut(),
            0,
            buffer.as_mut_ptr(),
        )
    };
    if result < 0 {
        return Err(AutotypeError::Policy("AUTOTYPE_PATH_UNAVAILABLE".into()));
    }
    let length = buffer
        .iter()
        .position(|unit| *unit == 0)
        .filter(|length| *length > 0)
        .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_PATH_INVALID".into()))?;
    let value = String::from_utf16(&buffer[..length])
        .map_err(|_| AutotypeError::Policy("AUTOTYPE_PATH_INVALID".into()))?;
    valid_path(&value)?;
    Ok(value)
}

#[cfg(not(target_os = "windows"))]
fn program_files_x86() -> Result<String, AutotypeError> {
    Err(AutotypeError::Policy("AUTOTYPE_PATH_UNAVAILABLE".into()))
}
