use super::*;
use std::{io, os::windows::ffi::OsStrExt};
use windows_sys::Win32::System::Registry::*;

struct Entry {
    subkey: Vec<u16>,
    name: Vec<u16>,
    command: Vec<u16>,
}
impl Entry {
    fn current() -> io::Result<Self> {
        let exe = std::env::current_exe()?;
        let qa = exe.with_extension("taskbar").exists();
        let mut command = vec![34];
        command.extend(exe.as_os_str().encode_wide());
        command.extend([34, 0]);
        Ok(Self {
            subkey: wide(if qa {
                "Software"
            } else {
                r"Software\Microsoft\Windows\CurrentVersion\Run"
            }),
            name: wide(if qa {
                "TomatoBuddy-Test-Run"
            } else {
                "TomatoBuddy"
            }),
            command,
        })
    }
    fn enabled(&self) -> io::Result<bool> {
        let mut data = [0u16; 32768];
        let mut bytes = std::mem::size_of_val(&data) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                self.subkey.as_ptr(),
                self.name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                data.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        match rc {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(false),
            ERROR_SUCCESS => Ok(data[..bytes as usize / 2] == self.command),
            _ => Err(io::Error::from_raw_os_error(rc as i32)),
        }
    }
    fn set(&self, enabled: bool) -> io::Result<()> {
        if self.enabled()? == enabled {
            return Ok(());
        }
        let rc = unsafe {
            if enabled {
                if self.command.len() > 260 {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "程序路径过长"));
                }
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    self.subkey.as_ptr(),
                    self.name.as_ptr(),
                    REG_SZ,
                    self.command.as_ptr().cast(),
                    (self.command.len() * 2) as u32,
                )
            } else {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, self.subkey.as_ptr(), self.name.as_ptr())
            }
        };
        if rc != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(rc as i32));
        }
        if self.enabled()? != enabled {
            return Err(io::Error::other("未能确认自启动设置"));
        }
        Ok(())
    }
}
pub fn enabled() -> io::Result<bool> {
    Entry::current()?.enabled()
}
pub fn toggle() -> io::Result<()> {
    let entry = Entry::current()?;
    entry.set(!entry.enabled()?)
}

#[test]
fn startup_roundtrip_outside_run_key() {
    let entry = Entry {
        subkey: wide("Software"),
        name: wide(&format!("TomatoBuddy-Test-{}", std::process::id())),
        command: wide(r#""C:\Example Folder\番茄\Buddy.exe""#),
    };
    assert!(!entry.enabled().unwrap());
    entry.set(true).unwrap();
    assert!(entry.enabled().unwrap());
    entry.set(false).unwrap();
    assert!(!entry.enabled().unwrap());
}
