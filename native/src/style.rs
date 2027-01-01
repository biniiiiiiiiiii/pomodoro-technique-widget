use super::*;
use std::{fs, io, path::Path};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum Style {
    #[default]
    Buddy,
    Capsule,
    Minimal,
}
impl Style {
    pub const ALL: [Self; 3] = [Self::Buddy, Self::Capsule, Self::Minimal];
    pub fn label(self) -> &'static str {
        match self {
            Self::Buddy => "伙伴模式",
            Self::Capsule => "胶囊模式",
            Self::Minimal => "极简模式",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::Buddy => "buddy",
            Self::Capsule => "capsule",
            Self::Minimal => "minimal",
        }
    }
    pub fn size(self) -> (i32, i32) {
        match self {
            Self::Buddy => (132, 157),
            Self::Capsule => (191, 62),
            Self::Minimal => (105, 36),
        }
    }
    pub fn avatar(self, x: i32, y: i32) -> bool {
        match self {
            Self::Buddy => y >= 57,
            Self::Capsule => x < 62,
            Self::Minimal => false,
        }
    }
    pub fn button(self, x: i32) -> bool {
        match self {
            Self::Buddy => x >= 81,
            Self::Capsule => x >= 139,
            Self::Minimal => x < 34,
        }
    }
    pub fn path() -> io::Result<PathBuf> {
        let exe = std::env::current_exe()?;
        // Isolate QA runs from the user's selection.
        if exe.with_extension("taskbar").exists() {
            return Ok(exe.with_extension("style"));
        }
        Ok(intervals::path()?.with_file_name("style.txt"))
    }
    pub fn read(p: &Path) -> Self {
        let text = fs::read_to_string(p).unwrap_or_default();
        Self::ALL
            .into_iter()
            .find(|s| s.key() == text.trim())
            .unwrap_or_default()
    }
    pub fn persist(self) -> io::Result<()> {
        Self::path().and_then(|p| self.save(&p))
    }
    pub fn save(self, p: &Path) -> io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension(format!("{}.style.tmp", std::process::id()));
        fs::write(&tmp, self.key())?;
        fs::rename(tmp, p)
    }
}

// Keep the same screen center unless the larger style would leave the monitor.
pub unsafe fn switch(hw: HWND, style: Style) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.toolbar.hide(hw);
        a.style = style;
        if style == Style::Minimal || IsWindowVisible(hw) == 0 {
            KillTimer(hw, 2);
            KillTimer(hw, 3);
            a.frame = 0;
            a.frames = &[];
        } else {
            SetTimer(hw, 3, 7200, None);
        }
    });
    position::adjust(hw, !settings::active());
    InvalidateRect(hw, null(), 0);
    if !settings::active() && style.persist().is_err() {
        MessageBoxW(
            hw,
            w!("本次已切换。无法保存偏好，请检查本地配置目录。"),
            w!("展示样式"),
            MB_OK,
        );
    }
}

#[test]
fn preferences_round_trip() {
    let path = std::env::temp_dir().join(format!("tomato-style-{}.txt", std::process::id()));
    for style in Style::ALL {
        style.save(&path).unwrap();
        assert_eq!(Style::read(&path), style);
    }
    fs::write(&path, "unknown").unwrap();
    assert_eq!(Style::read(&path), Style::Buddy);
    fs::remove_file(&path).unwrap();
    assert_eq!(Style::read(&path), Style::Buddy);
}
#[test]
fn every_style_has_room_for_toolbar_and_stable_center() {
    for style in Style::ALL {
        let g = zoom::Layout::new(style, 1., 100);
        assert!((g.x * 2 + g.w - g.width).abs() <= 1 && (g.y * 2 + g.h - g.height).abs() <= 1);
        assert!(g.y >= 41 && g.height - g.y - g.h >= 41);
    }
}
