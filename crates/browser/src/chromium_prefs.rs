//! Lets the Teams page of the app's Chromium profile use third-party cookies, by setting
//! `profile.cookie_controls_mode` to 0 ("allow") in `<profile>/Default/Preferences`.
//!
//! Teams renews its web token every 24 hours in a hidden `login.microsoftonline.com` frame. The
//! frame needs the Microsoft sign-in cookie, a third-party cookie there. Brave and Helium block
//! third-party cookies by default, so the frame gets no cookie, Teams asks to sign in again and the
//! app goes offline every morning.
//!
//! A per-site exception would be narrower, but Brave drops a `shieldsCookiesV3` exception written
//! in Preferences when it starts. The profile-wide setting works and Brave keeps it across
//! launches. This profile only opens Microsoft's Teams and sign-in pages, so allowing the cookies
//! for all of it is acceptable.
//!
//! The browser must not be running: it rewrites Preferences on exit. The app starts it right
//! after this call. Folders and the file it creates are private to the user, as Chromium makes
//! its own.

use std::io::{Error, ErrorKind, Result, Write};
use std::path::Path;

const TEMP_NAME: &str = "Preferences.rustea-tmp";

fn invalid(message: &str) -> Error {
    Error::new(ErrorKind::InvalidData, message)
}

/// Sets `profile.cookie_controls_mode` to 0 in the Preferences of the `Default` profile folder of
/// the user data directory `profile` (the app passes no `--profile-directory`). Every other key
/// stays as it is. A Preferences file that is not a JSON object is left alone and reported.
pub(crate) fn allow_third_party_cookies(profile: &Path) -> Result<()> {
    let folder = profile.join("Default");
    let path = folder.join("Preferences");
    let mut preferences = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)
            .map_err(|error| invalid(&format!("Preferences is not valid JSON: {error}")))?,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            create_folder(&folder)?;
            return replace(&folder, &path, br#"{"profile":{"cookie_controls_mode":0}}"#);
        }
        Err(error) => return Err(error),
    };
    let root = preferences
        .as_object_mut()
        .ok_or_else(|| invalid("Preferences is not a JSON object"))?;
    let section = root
        .entry("profile")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| invalid("Preferences `profile` is not an object"))?;
    if section.get("cookie_controls_mode") == Some(&serde_json::json!(0)) {
        return Ok(());
    }
    section.insert("cookie_controls_mode".into(), 0.into());
    replace(&folder, &path, &serde_json::to_vec(&preferences)?)
}

/// Writes `bytes` beside `path` and renames the result over it, so a crash never leaves half a
/// Preferences file.
fn replace(folder: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = folder.join(TEMP_NAME);
    // A leftover from a crash would keep its own mode: start from a new file.
    match std::fs::remove_file(&temp) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(&temp)?.write_all(bytes)?;
    std::fs::rename(&temp, path)
}

fn create_folder(folder: &Path) -> Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preferences_path(profile: &Path) -> std::path::PathBuf {
        profile.join("Default").join("Preferences")
    }

    fn read(profile: &Path) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(preferences_path(profile)).unwrap()).unwrap()
    }

    fn seed(profile: &Path, content: &str) {
        std::fs::create_dir_all(profile.join("Default")).unwrap();
        std::fs::write(preferences_path(profile), content).unwrap();
    }

    #[test]
    fn a_new_profile_gets_the_file() {
        let dir = tempfile::tempdir().unwrap();
        allow_third_party_cookies(dir.path()).unwrap();
        assert_eq!(
            read(dir.path()),
            serde_json::json!({"profile": {"cookie_controls_mode": 0}})
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_new_profile_is_private_to_the_user() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("profile");
        allow_third_party_cookies(&profile).unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&profile), 0o700);
        assert_eq!(mode(&profile.join("Default")), 0o700);
        assert_eq!(mode(&preferences_path(&profile)), 0o600);
        assert!(!profile.join("Default").join(TEMP_NAME).exists());
    }

    #[test]
    fn an_existing_file_keeps_its_other_keys() {
        let dir = tempfile::tempdir().unwrap();
        seed(
            dir.path(),
            r#"{"a":{"b":[1,2]},"profile":{"name":"Teams"}}"#,
        );
        allow_third_party_cookies(dir.path()).unwrap();
        assert_eq!(
            read(dir.path()),
            serde_json::json!({
                "a": {"b": [1, 2]},
                "profile": {"name": "Teams", "cookie_controls_mode": 0}
            })
        );
        assert!(!dir.path().join("Default").join(TEMP_NAME).exists());
    }

    #[test]
    fn a_file_without_a_profile_section_gets_one() {
        let dir = tempfile::tempdir().unwrap();
        seed(dir.path(), r#"{"a":1}"#);
        allow_third_party_cookies(dir.path()).unwrap();
        assert_eq!(
            read(dir.path()),
            serde_json::json!({"a": 1, "profile": {"cookie_controls_mode": 0}})
        );
    }

    #[test]
    fn a_blocking_value_becomes_allow() {
        let dir = tempfile::tempdir().unwrap();
        seed(dir.path(), r#"{"profile":{"cookie_controls_mode":1}}"#);
        allow_third_party_cookies(dir.path()).unwrap();
        assert_eq!(read(dir.path())["profile"]["cookie_controls_mode"], 0);
    }

    #[test]
    fn an_unparsable_file_is_left_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        seed(dir.path(), "{not json");
        assert!(allow_third_party_cookies(dir.path()).is_err());
        assert_eq!(
            std::fs::read(preferences_path(dir.path())).unwrap(),
            b"{not json"
        );
    }

    #[test]
    fn a_file_that_is_not_an_object_is_left_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        seed(dir.path(), "[1]");
        assert!(allow_third_party_cookies(dir.path()).is_err());
        assert_eq!(std::fs::read(preferences_path(dir.path())).unwrap(), b"[1]");
    }

    #[test]
    fn a_profile_section_that_is_not_an_object_is_left_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        seed(dir.path(), r#"{"profile":3}"#);
        assert!(allow_third_party_cookies(dir.path()).is_err());
        assert_eq!(
            std::fs::read(preferences_path(dir.path())).unwrap(),
            br#"{"profile":3}"#
        );
    }

    #[test]
    fn a_file_that_already_allows_the_cookies_is_not_rewritten() {
        let dir = tempfile::tempdir().unwrap();
        // Odd spacing proves the bytes were not re-serialized.
        let content = "{ \"profile\" : { \"cookie_controls_mode\" : 0 } }";
        seed(dir.path(), content);
        allow_third_party_cookies(dir.path()).unwrap();
        assert_eq!(
            std::fs::read(preferences_path(dir.path())).unwrap(),
            content.as_bytes()
        );
    }
}
