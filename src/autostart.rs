// Local XDG login-entry state. No default startup or desktop-session changes.
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
};

const ENTRY: &str = include_str!("../luna-fox.desktop");
const EXEC: &str = "/usr/lib/luna-fox/luna-fox";

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    hidden: bool,
    hidden_line: Option<(usize, usize)>,
    insert_at: usize,
    newline: &'static str,
}

// Only manage Luna's own ordinary Desktop Entry. Other launch commands and
// desktop-specific conditions remain owned by the system settings.
fn parse(text: &str) -> Option<Entry> {
    let mut in_entry = false;
    let mut insert_at = None;
    let mut hidden_line = None;
    let mut hidden = false;
    let mut exec = None;
    let mut kind = None;
    let mut offset = 0;
    let mut newline = "\n";
    for line in text.split_inclusive('\n') {
        let end = offset + line.len();
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_entry = trimmed == "[Desktop Entry]";
            if in_entry {
                if insert_at.is_some() || !line.ends_with('\n') {
                    return None;
                }
                insert_at = Some(end);
                if line.ends_with("\r\n") {
                    newline = "\r\n";
                }
            }
        } else if in_entry && !trimmed.starts_with('#') {
            if let Some((key, value)) = trimmed.split_once('=') {
                match key.trim() {
                    "Type" => {
                        if kind.replace(value.trim()).is_some() {
                            return None;
                        }
                    }
                    "Exec" => {
                        if exec.replace(value.trim()).is_some() {
                            return None;
                        }
                    }
                    "Hidden" => {
                        if hidden_line.replace((offset, end)).is_some() {
                            return None;
                        }
                        hidden = match value.trim() {
                            "true" => true,
                            "false" => false,
                            _ => return None,
                        };
                    }
                    "OnlyShowIn" | "NotShowIn" | "TryExec" | "X-GNOME-Autostart-enabled"
                    | "X-XFCE-Autostart-RunHook" => return None,
                    _ => {}
                }
            }
        }
        offset = end;
    }
    if kind != Some("Application") || exec != Some(EXEC) {
        return None;
    }
    Some(Entry {
        hidden,
        hidden_line,
        insert_at: insert_at?,
        newline,
    })
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Manage this customized login entry in system settings")
}

fn read(path: &Path) -> io::Result<Option<(String, Entry, fs::Permissions)>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(invalid());
    }
    let text = fs::read_to_string(path)?;
    let entry = parse(&text).ok_or_else(invalid)?;
    Ok(Some((text, entry, meta.permissions())))
}

pub fn label(path: &Path) -> &'static str {
    match read(path) {
        Ok(Some((_, entry, _))) if !entry.hidden => "Disable start at login",
        Ok(_) => "Start at login",
        Err(_) => "Login setting (system settings)",
    }
}

pub fn toggle(path: &Path) -> io::Result<()> {
    if let Some((original, entry, permissions)) = read(path)? {
        let next = format!("Hidden={}", !entry.hidden);
        let mut contents = original.clone();
        if let Some((start, end)) = entry.hidden_line {
            let suffix = if original[start..end].ends_with("\r\n") {
                "\r\n"
            } else if original[start..end].ends_with('\n') {
                "\n"
            } else {
                ""
            };
            contents.replace_range(start..end, &format!("{}{}", next, suffix));
        } else {
            contents.insert_str(entry.insert_at, &format!("{}{}", next, entry.newline));
        }
        // Replace only after the complete new entry has been written. An
        // unexpected external edit is not overwritten during this toggle.
        let temporary = path.with_extension(format!("desktop.luna-{}", std::process::id()));
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
        let result = (|| {
            file.set_permissions(permissions)?;
            file.write_all(contents.as_bytes())?;
            drop(file);
            let current = read(path)?.ok_or_else(invalid)?;
            if current.0 != original {
                return Err(invalid());
            }
            fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        return result;
    }
    fs::create_dir_all(path.parent().ok_or_else(invalid)?)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Err(e) = file.write_all(ENTRY.as_bytes()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, sync::atomic::{AtomicU32, Ordering}};
    static ID: AtomicU32 = AtomicU32::new(0);

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "luna-login-test-{}-{}", std::process::id(), ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
        fn entry(&self) -> PathBuf {
            self.0.join("autostart").join("luna-fox.desktop")
        }
        fn install(&self, text: &str) -> PathBuf {
            let path = self.entry();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            path
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn missing_is_off_then_explicitly_enabled() {
        let f = Fixture::new();
        let path = f.entry();
        assert_eq!(label(&path), "Start at login");
        assert!(!path.exists());
        toggle(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), ENTRY);
        assert_eq!(label(&path), "Disable start at login");
    }
    #[test]
    fn standard_toggle_preserves_entry_even_when_disabled() {
        let f = Fixture::new();
        let path = f.install(ENTRY);
        toggle(&path).unwrap();
        let disabled = fs::read_to_string(&path).unwrap();
        assert!(disabled.contains("Hidden=true\n"));
        assert_eq!(label(&path), "Start at login");
        toggle(&path).unwrap();
        assert_eq!(label(&path), "Disable start at login");
        assert_eq!(fs::read_to_string(&path).unwrap(), disabled.replace("Hidden=true", "Hidden=false"));
    }
    #[test]
    fn xfce_disabled_entry_reenables_without_replacing_custom_fields() {
        let f = Fixture::new();
        let original = format!("{}Hidden=true\nComment[ne]=Luna\nX-Custom=yes\n[Desktop Action Test]\nHidden=true\n", ENTRY);
        let path = f.install(&original);
        assert_eq!(label(&path), "Start at login");
        toggle(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original.replacen("Hidden=true", "Hidden=false", 1));
        toggle(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
    #[test]
    fn customized_command_and_invalid_entries_remain_untouched() {
        for text in [
            ENTRY.replace(EXEC, "/usr/bin/other"),
            format!("{}OnlyShowIn=GNOME;\n", ENTRY),
            format!("{}Hidden=maybe\n", ENTRY),
            format!("{}Hidden=true\nHidden=false\n", ENTRY),
        ] {
            let f = Fixture::new();
            let path = f.install(&text);
            assert_eq!(label(&path), "Login setting (system settings)");
            assert!(toggle(&path).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
    }
    #[test]
    fn symlink_not_modified() {
        let f = Fixture::new();
        let target = f.0.join("other.desktop");
        fs::write(&target, ENTRY).unwrap();
        let path = f.entry();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        assert!(toggle(&path).is_err());
        assert_eq!(fs::read_to_string(target).unwrap(), ENTRY);
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    }
}
