use super::*;
use windows_sys::Win32::{
    Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_SYSTEM},
    UI::Shell::{
        Shell_NotifyIconW, NIF_INFO, NIIF_INFO, NIIF_NOSOUND, NIM_MODIFY, NOTIFYICONDATAW,
    },
};

pub const FINISHED: u32 = WM_APP + 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reminder {
    phase: usize,
    next: usize,
    minutes: u64,
    notify: bool,
    sound: bool,
}
impl Reminder {
    pub fn completion(a: &Widget, view: (u64, bool)) -> Option<Self> {
        if !a.view.1 || a.view.0 == 0 || view != (0, false) {
            return None;
        }
        let offset = if a.phase == 0 { 0 } else { 2 };
        let [notify, sound] = [a.reminders[offset], a.reminders[offset + 1]];
        if !notify && !sound {
            return None;
        }
        let mut round = a.round;
        let next = next_phase("toggle", a.phase, &mut round, a.config[3] as usize);
        Some(Self {
            phase: a.phase,
            next,
            minutes: a.config[next],
            notify,
            sound,
        })
    }
    fn message(self) -> (&'static str, String) {
        let title = match self.phase {
            0 => "专注结束",
            1 => "短休息结束",
            _ => "长休息结束",
        };
        let next = match self.next {
            1 => format!("该放松一下了，短休息 {} 分钟。", self.minutes),
            2 => format!("这一组专注已完成，长休息 {} 分钟。", self.minutes),
            _ => format!("准备好后，开始下一轮 {} 分钟的专注。", self.minutes),
        };
        (title, next)
    }
    unsafe fn notification(self, hw: HWND) -> NOTIFYICONDATAW {
        let mut data = tray::info(hw);
        let (title, body) = self.message();
        let mut caption = [0u16; 64];
        let mut text = [0u16; 256];
        for (d, c) in caption.iter_mut().take(63).zip(title.encode_utf16()) {
            *d = c;
        }
        for (d, c) in text.iter_mut().take(255).zip(body.encode_utf16()) {
            *d = c;
        }
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
        data.szInfoTitle = caption;
        data.szInfo = text;
        data
    }
    unsafe fn notify(self, hw: HWND) -> bool {
        let data = self.notification(hw);
        Shell_NotifyIconW(NIM_MODIFY, &data) != 0
            || (tray::register(hw) && Shell_NotifyIconW(NIM_MODIFY, &data) != 0)
    }
    unsafe fn play(self) -> bool {
        let alias = if self.phase == 0 {
            w!("SystemAsterisk")
        } else {
            w!("SystemExclamation")
        };
        PlaySoundW(alias, null_mut(), SND_ALIAS | SND_SYSTEM | SND_ASYNC) != 0
    }
    pub unsafe fn deliver(self, hw: HWND) {
        if self.notify {
            self.notify(hw);
        }
        if self.sound {
            self.play();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn independent_channels_for_every_phase() {
        init_state(
            Style::Buddy,
            1.,
            null_mut(),
            PathBuf::new(),
            intervals::Preferences::default(),
        );
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            let a = st.as_mut().unwrap();
            a.view = (1, true);
            for phase in 0..3 {
                a.phase = phase;
                for mask in 0..16 {
                    a.reminders = std::array::from_fn(|i| mask & (1 << i) != 0);
                    let flags = if phase == 0 { mask & 3 } else { mask >> 2 };
                    let result = Reminder::completion(a, (0, false));
                    assert_eq!(
                        result.map(|r| (r.notify, r.sound)),
                        (flags != 0).then_some((flags & 1 != 0, flags & 2 != 0))
                    );
                    for other in [(1, false), (60, true), (60, false)] {
                        assert!(Reminder::completion(a, other).is_none());
                    }
                }
            }
            a.phase = 0;
            a.round = 3;
            let alert = Reminder::completion(a, (0, false)).unwrap();
            assert_eq!((alert.next, alert.minutes, a.round), (2, 15, 3));
            a.view = (0, false);
            assert!(Reminder::completion(a, (0, false)).is_none());
        });
    }
    unsafe fn hidden() -> HWND {
        init_state(
            Style::Buddy,
            1.,
            LoadIconW(null_mut(), IDI_APPLICATION),
            PathBuf::new(),
            intervals::Preferences::default(),
        );
        let hw = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("番茄伙伴"),
            WS_POPUP,
            200,
            200,
            zoom::Layout::new(Style::Buddy, 1., 100).width,
            zoom::Layout::new(Style::Buddy, 1., 100).height,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!hw.is_null());
        assert_eq!(IsWindowVisible(hw), 0);
        hw
    }
    #[test]
    fn hidden_window_only_alerts_once_at_expiry() {
        unsafe {
            let hw = hidden();
            let t = Instant::now();
            let mut msg = MSG::default();
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let a = st.as_mut().unwrap();
                for (cmd, elapsed) in [("focus", 1500), ("short", 300), ("long", 900)] {
                    a.update_at(hw, cmd, t);
                    a.update_at(hw, "read", t + Duration::from_secs(elapsed - 1));
                    assert!(a.pending.is_none());
                    a.update_at(hw, "read", t + Duration::from_secs(elapsed));
                    assert!(a.pending.take().is_some());
                    a.update_at(hw, "read", t + Duration::from_secs(elapsed + 1));
                    assert!(a.pending.is_none());
                    assert_ne!(PeekMessageW(&mut msg, hw, FINISHED, FINISHED, PM_REMOVE), 0);
                    assert_eq!(PeekMessageW(&mut msg, hw, FINISHED, FINISHED, PM_REMOVE), 0);
                }
                a.update_at(hw, "focus", t);
                a.update_at(hw, "toggle", t + Duration::from_secs(5));
                a.update_at(hw, "read", t + Duration::from_secs(2000));
                a.update_at(hw, "reset", t + Duration::from_secs(2001));
                assert!(a.pending.is_none());
                a.update_at(hw, "short", t);
                a.update_at(hw, "toggle", t + Duration::from_secs(300));
                assert_eq!(a.view, (0, false));
                assert!(a.pending.take().is_some());
            });
            assert_eq!(IsWindowVisible(hw), 0);
            DestroyWindow(hw);
        }
    }
    #[test]
    #[ignore = "Submits a real Windows notification and plays a system sound"]
    fn hidden_shell_delivery() {
        unsafe {
            let hw = hidden();
            assert!(tray::register(hw));
            let alert = Reminder {
                phase: 1,
                next: 0,
                minutes: 25,
                notify: true,
                sound: true,
            };
            assert_ne!(alert.notification(hw).dwInfoFlags & NIIF_NOSOUND, 0);
            assert!(alert.notify(hw));
            assert!(alert.play());
            std::thread::sleep(Duration::from_millis(1600));
            assert_eq!(IsWindowVisible(hw), 0);
            tray::remove(hw);
            DestroyWindow(hw);
        }
    }
}
