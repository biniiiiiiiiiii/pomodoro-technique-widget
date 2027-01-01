use super::*;
use std::{fs, io, path::Path};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};

pub const MIN: i32 = 50;
pub const MAX: i32 = 300;
pub const PRESETS: [i32; 9] = [50, 75, 100, 125, 150, 175, 200, 250, 300];
pub const SAVE_TIMER: usize = 6;

#[derive(Clone, Copy)]
pub struct Layout {
    pub toolbar: toolbar::Metrics,
    pub scale: f64,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Layout {
    pub fn new(style: Style, dpi: f64, percent: i32) -> Self {
        let scale = dpi * percent as f64 / 100.;
        let px = |n: f64| (n * scale).round() as i32;
        let (bw, bh) = style.size();
        let toolbar = toolbar::Metrics::new(dpi, percent);
        // Keep one window size across styles. Allow either edge of the
        // narrowest widget to align with the corresponding toolbar edge.
        let width = 2 * toolbar.width() - px(Style::Minimal.size().0 as f64);
        let height = px(Style::Buddy.size().1 as f64) + 2 * toolbar.clearance();
        let (w, h) = (px(bw as f64), px(bh as f64));
        Self {
            toolbar,
            scale,
            width,
            height,
            x: (width - w) / 2,
            y: (height - h) / 2,
            w,
            h,
        }
    }
    pub fn local(self, x: i32, y: i32) -> (i32, i32) {
        (
            (((x - self.x) as f64 + 0.5) / self.scale).floor() as i32,
            (((y - self.y) as f64 + 0.5) / self.scale).floor() as i32,
        )
    }
}

#[derive(Clone, Copy)]
pub struct Drag {
    start: i32,
    percent: i32,
}
pub struct Zoom {
    pub percent: i32,
    pub drag: Option<Drag>,
    wheel: i32,
    dirty: bool,
}
impl Default for Zoom {
    fn default() -> Self {
        Self {
            percent: 100,
            drag: None,
            wheel: 0,
            dirty: false,
        }
    }
}
fn path() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    if exe.with_extension("taskbar").exists() {
        return Ok(exe.with_extension("zoom"));
    }
    Ok(intervals::path()?.with_file_name("zoom.txt"))
}
fn read(p: &Path) -> i32 {
    fs::read_to_string(p)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .filter(|v| (MIN..=MAX).contains(v))
        .unwrap_or(100)
}
fn save(p: &Path, v: i32) -> io::Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension(format!("{}.zoom.tmp", std::process::id()));
    fs::write(&tmp, v.to_string())?;
    fs::rename(tmp, p)
}
impl Zoom {
    pub fn load() -> Self {
        Self {
            percent: path().map(|p| read(&p)).unwrap_or(100),
            ..Default::default()
        }
    }
    fn scroll(&mut self, delta: i32) -> i32 {
        self.wheel += delta;
        let steps = self.wheel / 120;
        self.wheel %= 120;
        (self.percent + steps * 5).clamp(MIN, MAX)
    }
}
impl Widget {
    pub(super) fn layout(&self) -> Layout {
        Layout::new(self.style, self.scale, self.zoom.percent)
    }
}
pub fn persist(v: i32) -> io::Result<()> {
    path().and_then(|p| save(&p, v))
}
pub unsafe fn commit(hw: HWND) {
    KillTimer(hw, SAVE_TIMER);
    let value = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let z = &mut st.as_mut().unwrap().zoom;
        std::mem::take(&mut z.dirty).then_some(z.percent)
    });
    if let Some(v) = value {
        if settings::active() {
            return;
        }
        position::adjust(hw, true);
        if persist(v).is_err() {
            MessageBoxW(
                hw,
                w!("本次缩放已生效，无法保存到配置目录。"),
                w!("组件大小"),
                MB_OK,
            );
        }
    }
}
pub unsafe fn apply(hw: HWND, value: i32, feedback: bool) {
    let value = value.clamp(MIN, MAX);
    let mut rect = RECT::default();
    if GetWindowRect(hw, &mut rect) == 0 {
        return;
    }
    let (g, old, drag) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        let old = a.zoom.percent;
        a.zoom.percent = value;
        (a.layout(), old, a.zoom.drag.is_some())
    });
    if old == value {
        return;
    }
    let center = (
        rect.left + (rect.right - rect.left) / 2,
        rect.top + (rect.bottom - rect.top) / 2,
    );
    let (x, y) = position::origin(center, g);
    if SetWindowPos(
        hw,
        null_mut(),
        x,
        y,
        g.width,
        g.height,
        SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
    ) == 0
    {
        STATE.with(|s| s.borrow_mut().as_mut().unwrap().zoom.percent = old);
        return;
    }
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.zoom.dirty = true;
        if feedback {
            a.toolbar.track(hw, g, drag);
        }
    });
    InvalidateRect(hw, null(), 0);
    if !drag {
        SetTimer(hw, SAVE_TIMER, 350, None);
    }
}
pub unsafe fn wheel(hw: HWND, delta: i32) {
    let value = STATE.with(|s| s.borrow_mut().as_mut().unwrap().zoom.scroll(delta));
    apply(hw, value, true)
}
pub unsafe fn begin(hw: HWND) {
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetCapture(hw);
    if GetCapture() != hw {
        return;
    }
    KillTimer(hw, SAVE_TIMER);
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.zoom.drag = Some(Drag {
            start: pt.x,
            percent: a.zoom.percent,
        });
        a.zoom.wheel = 0;
    });
    SetCursor(LoadCursorW(null_mut(), IDC_SIZEWE));
    InvalidateRect(hw, null(), 0);
}
pub unsafe fn moving(hw: HWND) -> bool {
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    let target = STATE.with(|s| {
        let st = s.borrow();
        let a = st.as_ref().unwrap();
        a.zoom
            .drag
            .map(|d| d.percent + ((pt.x - d.start) as f64 / a.scale).round() as i32)
    });
    if let Some(v) = target {
        apply(hw, v, true);
        true
    } else {
        false
    }
}
pub unsafe fn finish(hw: HWND, cancel: bool) {
    let drag = STATE.with(|s| s.borrow_mut().as_mut().unwrap().zoom.drag.take());
    if let Some(d) = drag {
        if GetCapture() == hw {
            ReleaseCapture();
        }
        if cancel {
            apply(hw, d.percent, true);
        }
        commit(hw);
        InvalidateRect(hw, null(), 0);
    }
}
pub unsafe fn submenu(parent: HMENU) {
    let current = STATE.with(|s| s.borrow().as_ref().unwrap().zoom.percent);
    let m = CreatePopupMenu();
    AppendMenuW(m, MF_STRING, 40, w!("放大 5%\tCtrl + 滚轮上"));
    AppendMenuW(m, MF_STRING, 41, w!("缩小 5%\tCtrl + 滚轮下"));
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    for (i, v) in PRESETS.iter().enumerate() {
        let label = if *v == 100 {
            "100%（原始大小）".to_string()
        } else {
            format!("{v}%")
        };
        AppendMenuW(
            m,
            MF_STRING | if *v == current { MF_CHECKED } else { 0 },
            30 + i,
            wide(&label).as_ptr(),
        );
    }
    AppendMenuW(
        parent,
        MF_POPUP,
        m as usize,
        wide(&format!("组件大小 · {current}%")).as_ptr(),
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_resolution_scroll_and_limits() {
        let mut z = Zoom::default();
        assert_eq!(z.scroll(60), 100);
        assert_eq!(z.scroll(60), 105);
        assert_eq!(z.scroll(-240), 90);
        assert_eq!(z.scroll(-12000), 50);
        assert_eq!(z.scroll(12000), 300);
    }
    #[test]
    fn ctrl_wheel_resizes_window_without_resetting_timer() {
        unsafe {
            let g = Layout::new(Style::Buddy, 1., 100);
            init_state(
                Style::Buddy,
                1.,
                null_mut(),
                PathBuf::new(),
                intervals::Preferences::default(),
            );
            let hw = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("zoom test"),
                WS_POPUP,
                200,
                200,
                g.width,
                g.height,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!hw.is_null());
            let view = STATE.with(|s| {
                let mut st = s.borrow_mut();
                let a = st.as_mut().unwrap();
                a.update(hw, "focus");
                a.view
            });
            assert!(view.1);
            for (delta, expected) in [(120i16, 105), (-240, 95), (120, 100)] {
                proc(hw, WM_MOUSEWHEEL, ((delta as u16 as usize) << 16) | 8, 0);
                let mut rect = RECT::default();
                assert_ne!(GetWindowRect(hw, &mut rect), 0);
                let layout = Layout::new(Style::Buddy, 1., expected);
                assert_eq!(
                    (rect.right - rect.left, rect.bottom - rect.top),
                    (layout.width, layout.height)
                );
                STATE.with(|s| {
                    let st = s.borrow();
                    let a = st.as_ref().unwrap();
                    assert_eq!(a.zoom.percent, expected);
                    assert_eq!(a.view, view);
                });
            }
            DestroyWindow(hw);
        }
    }
    #[test]
    fn zoom_roundtrip() {
        let p = std::env::temp_dir().join(format!("buddy-zoom-{}.txt", std::process::id()));
        for n in [50, 137, 300] {
            save(&p, n).unwrap();
            assert_eq!(read(&p), n);
        }
        fs::write(&p, "0").unwrap();
        assert_eq!(read(&p), 100);
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn scaled_hit_testing() {
        for dpi in [1., 1.25, 1.5, 2.] {
            for style in Style::ALL {
                for v in MIN..=MAX {
                    let g = Layout::new(style, dpi, v);
                    let (w, h) = style.size();
                    for (u, v) in [(w / 2, h / 2), (w / 4, h / 3), (w - 10, h / 2)] {
                        let pixel = |n: i32| (n as f64 * g.scale).round() as i32;
                        let (x, y) = g.local(g.x + pixel(u), g.y + pixel(v));
                        assert!(
                            (pixel(x) - pixel(u)).abs() <= 1 && (pixel(y) - pixel(v)).abs() <= 1
                        );
                        assert_eq!(style.button(x), style.button(u));
                        assert_eq!(style.avatar(x, y), style.avatar(u, v));
                    }
                    assert!(g.y >= g.toolbar.clearance());
                }
            }
        }
    }
}
