use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const DEFAULT: [u64; 4] = [25, 5, 15, 4];

pub fn path() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    if exe.with_extension("taskbar").exists() {
        return Ok(exe.with_file_name("test-intervals.txt"));
    }
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No local settings directory"))?;
    Ok(root.join("TomatoBuddy").join("intervals.txt"))
}
fn valid(v: [u64; 4]) -> bool {
    v[..3].iter().all(|n| (1..=99).contains(n)) && (1..=12).contains(&v[3])
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferences {
    pub durations: [u64; 4],
    // Focus notification, focus sound, break notification, break sound.
    pub reminders: [bool; 4],
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            durations: DEFAULT,
            reminders: [true; 4],
        }
    }
}
fn parse(s: &str) -> Option<Preferences> {
    let mut parts = s.split_whitespace();
    let mut durations = [0; 4];
    for value in &mut durations {
        *value = parts.next()?.parse().ok()?;
    }
    if !valid(durations) {
        return None;
    }
    let mut reminders = [true; 4];
    // Files from versions without reminders contain exactly four numbers.
    if parts.clone().next().is_some() {
        for flag in &mut reminders {
            *flag = match parts.next()? {
                "1" => true,
                "0" => false,
                _ => return None,
            };
        }
    }
    if parts.next().is_some() {
        return None;
    }
    Some(Preferences {
        durations,
        reminders,
    })
}
pub fn load() -> Preferences {
    path()
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| parse(&s))
        .unwrap_or_default()
}
fn write(p: &Path, prefs: Preferences) -> io::Result<()> {
    let v = prefs.durations;
    if !valid(v) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
    let flags = prefs.reminders.map(|x| u8::from(x).to_string()).join(" ");
    fs::write(
        &tmp,
        format!("{} {} {} {}\n{}\n", v[0], v[1], v[2], v[3], flags),
    )?;
    fs::rename(tmp, p)
}
pub fn save(prefs: Preferences) -> io::Result<()> {
    write(&path()?, prefs)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_legacy_and_rejects_bad_values() {
        assert_eq!(
            parse("50 10 15 4"),
            Some(Preferences {
                durations: [50, 10, 15, 4],
                reminders: [true; 4]
            })
        );
        for bad in [
            "1 0 4 1",
            "100 5 15 4",
            "25 5 15 13",
            "25 2",
            "a 1 2 3",
            "25 5 15 4 6",
            "25 5 15 4 1 1 2 0",
        ] {
            assert_eq!(parse(bad), None)
        }
    }
    #[test]
    fn replacing_settings_survives_reload() {
        let p = std::env::temp_dir().join(format!("tomato-{}-test.txt", std::process::id()));
        write(&p, Preferences::default()).unwrap();
        for mask in 0..16 {
            let prefs = Preferences {
                durations: [40, 7, 26, 3],
                reminders: std::array::from_fn(|i| mask & (1 << i) != 0),
            };
            write(&p, prefs).unwrap();
            assert!(write(
                &p,
                Preferences {
                    durations: [0, 1, 1, 1],
                    ..prefs
                }
            )
            .is_err());
            assert_eq!(parse(&fs::read_to_string(&p).unwrap()), Some(prefs));
        }
        fs::remove_file(p).unwrap();
    }
}
