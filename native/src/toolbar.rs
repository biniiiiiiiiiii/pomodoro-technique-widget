use super::*;
use std::{fs, io, path::Path};

const BAR: i32 = 234;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Above,
    #[default]
    Below,
}

impl Side {
    fn path() -> io::Result<PathBuf> {
        let exe = std::env::current_exe()?;
        if exe.with_extension("taskbar").exists() {
            return Ok(exe.with_extension("toolbar"));
        }
        Ok(intervals::path()?.with_file_name("toolbar.txt"))
    }
    fn read(path: &Path) -> Self {
        match fs::read_to_string(path).unwrap_or_default().trim() {
            "above" => Self::Above,
            _ => Self::Below,
        }
    }
    pub fn load() -> Self {
        Self::path().map(|p| Self::read(&p)).unwrap_or_default()
    }
    fn save(self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.toolbar.tmp", std::process::id()));
        fs::write(
            &tmp,
            match self {
                Self::Above => "above",
                Self::Below => "below",
            },
        )?;
        fs::rename(tmp, path)
    }
    pub fn persist(self) -> io::Result<()> {
        Self::path().and_then(|p| self.save(&p))
    }
    pub unsafe fn select(self, hw: HWND) {
        STATE.with(|s| s.borrow_mut().as_mut().unwrap().toolbar.side = self);
        if !settings::active() && self.persist().is_err() {
            MessageBoxW(
                hw,
                w!("工具条位置已更新，但未能保存到本地配置。"),
                w!("工具条位置"),
                MB_OK,
            );
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Metrics(f64);
impl Metrics {
    pub fn new(dpi: f64, percent: i32) -> Self {
        Self(dpi * percent.max(90) as f64 / 100.)
    }
    fn px(self, n: i32) -> i32 {
        (n as f64 * self.0).round() as i32
    }
    pub fn width(self) -> i32 {
        self.px(BAR)
    }
    fn height(self) -> i32 {
        self.px(36)
    }
    pub fn clearance(self) -> i32 {
        self.height() + self.px(5)
    }
}

#[derive(Default)]
pub struct Toolbar {
    pub visible: bool,
    pub side: Side,
    metrics: Metrics,
    top: i32,
    left: i32,
    hot: Option<usize>,
    outside: Option<Instant>,
    confirm: Option<Instant>,
}
impl Toolbar {
    pub fn hit(&self, x: i32, y: i32) -> Option<usize> {
        let m = self.metrics;
        if !self.visible
            || !(0..m.height()).contains(&(y - self.top))
            || !(0..m.width()).contains(&(x - self.left))
        {
            return None;
        }
        Some(
            [58, 116, 174]
                .into_iter()
                .filter(|&edge| x - self.left >= m.px(edge))
                .count(),
        )
    }
    // Both the work area and the widget are in physical client pixels.
    fn place(&mut self, g: zoom::Layout, work: RECT) {
        let m = g.toolbar;
        self.metrics = m;
        let min = work.left.max(0);
        let max = work.right.min(g.width) - m.width();
        self.left = ((g.width - m.width()) / 2).clamp(min, max.max(min));
        let above = g.y - m.clearance();
        let below = g.y + g.h + m.px(5);
        // An edge can override the displayed side, never the saved preference.
        self.top = match (above >= work.top, below + m.height() <= work.bottom) {
            (true, true) if self.side == Side::Above => above,
            (_, true) => below,
            (true, false) => above,
            (false, false) if g.y - work.top >= work.bottom - g.y - g.h => work.top,
            (false, false) => work.bottom - m.height(),
        };
    }
    pub unsafe fn hide(&mut self, hw: HWND) {
        KillTimer(hw, 4);
        *self = Self {
            side: self.side,
            ..Self::default()
        };
        InvalidateRect(hw, null(), 0);
    }
    pub unsafe fn ask_reset(&mut self, hw: HWND) -> bool {
        if self
            .confirm
            .take()
            .is_some_and(|t| t.elapsed().as_millis() < 2500)
        {
            return true;
        }
        self.confirm = Some(Instant::now());
        InvalidateRect(hw, null(), 0);
        false
    }
    pub unsafe fn track(&mut self, hw: HWND, g: zoom::Layout, resizing: bool) {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let mut rect = RECT::default();
        GetWindowRect(hw, &mut rect);
        let (x, y) = (pt.x - rect.left, pt.y - rect.top);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(MonitorFromWindow(hw, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return;
        }
        let mut work = info.rcWork;
        OffsetRect(&mut work, -rect.left, -rect.top);
        let previous = (self.left, self.top);
        self.place(g, work);
        if !self.visible || previous != (self.left, self.top) {
            InvalidateRect(hw, null(), 0);
        }
        if !self.visible {
            self.visible = true;
            SetTimer(hw, 4, 60, None);
        }
        let inside = (g.x..g.x + g.w).contains(&x) && (g.y..g.y + g.h).contains(&y);
        let m = self.metrics;
        let near_bar = (self.left..self.left + m.width()).contains(&x)
            && (self.top - m.px(6)..self.top + m.height() + m.px(6)).contains(&y);
        if inside || near_bar || resizing {
            self.outside = None
        } else if self
            .outside
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_millis()
            >= 240
        {
            self.hide(hw);
            return;
        }
        if self
            .confirm
            .is_some_and(|t| t.elapsed().as_millis() >= 2500)
        {
            self.confirm = None;
            InvalidateRect(hw, null(), 0);
        }
        let hot = self.hit(x, y);
        if hot != self.hot {
            self.hot = hot;
            InvalidateRect(hw, null(), 0);
        }
    }
    pub unsafe fn paint(&self, dc: HDC, w: &Widget) {
        if !self.visible {
            return;
        }
        let theme = w.character.theme();
        let p = |n| self.metrics.px(n);
        SetViewportOrgEx(dc, self.left, self.top, null_mut());
        for (d, color) in [(0, theme.ink), (2, theme.paper)] {
            SetDCBrushColor(dc, color);
            RoundRect(dc, p(d), p(d), p(BAR - d), p(36 - d), p(30), p(30));
        }
        let font = CreateFontW(
            -p(12),
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            w!("Microsoft YaHei UI"),
        );
        let prev = SelectObject(dc, font);
        let shortcut = if w.view.0 == 0 && w.phase == 0 && w.round + 1 >= w.config[3] as usize {
            "去长休"
        } else if w.phase == 0 {
            "去休息"
        } else {
            "去专注"
        };
        let labels = [
            shortcut,
            if self.confirm.is_some() {
                "确认重置"
            } else {
                "重置"
            },
            "设置",
        ];
        for (i, label) in labels.iter().enumerate() {
            let cx = 29 + i as i32 * 58;
            let warning = i == 1 && self.confirm.is_some();
            if self.hot == Some(i) || warning {
                SetDCBrushColor(dc, if warning { 0x3444cf } else { theme.soft });
                RoundRect(dc, p(cx - 26), p(4), p(cx + 26), p(32), p(24), p(24));
            }
            SetTextColor(dc, if warning { 0xffffff } else { theme.ink });
            let text = wide(label);
            TextOutW(dc, p(cx), p(9), text.as_ptr(), text.len() as i32 - 1);
        }
        let active = w.zoom.drag.is_some() || self.hot == Some(3);
        if active {
            SetDCBrushColor(dc, theme.ink);
            RoundRect(dc, p(174), p(4), p(BAR - 4), p(32), p(24), p(24));
        } else {
            SetDCBrushColor(dc, theme.soft);
            Rectangle(dc, p(172), p(9), p(174), p(27));
        }
        let color = if active { theme.paper } else { theme.label };
        SetTextColor(dc, color);
        let label = wide(&format!("{}%", w.zoom.percent));
        TextOutW(dc, p(202), p(9), label.as_ptr(), label.len() as i32 - 1);
        SetDCBrushColor(dc, color);
        for (x, sign) in [(177, 1), (227, -1)] {
            let tri = [
                POINT { x: p(x), y: p(18) },
                POINT {
                    x: p(x + 4 * sign),
                    y: p(14),
                },
                POINT {
                    x: p(x + 4 * sign),
                    y: p(22),
                },
            ];
            Polygon(dc, tri.as_ptr(), 3);
        }
        SelectObject(dc, prev);
        DeleteObject(font);
        SetViewportOrgEx(dc, 0, 0, null_mut());
    }
}
#[test]
fn toolbar_side_roundtrip() {
    let path = std::env::temp_dir().join(format!("buddy-toolbar-{}.txt", std::process::id()));
    assert_eq!(Side::default(), Side::Below);
    for side in [Side::Above, Side::Below] {
        side.save(&path).unwrap();
        assert_eq!(Side::read(&path), side);
    }
    fs::write(&path, "bad").unwrap();
    assert_eq!(Side::read(&path), Side::Below);
    fs::remove_file(&path).unwrap();
    assert_eq!(Side::read(&path), Side::Below);
}
#[test]
fn toolbar_returns_to_preferred_side_after_edge_fallback() {
    for style in Style::ALL {
        for percent in [50, 90, 100, 175, 300] {
            let g = zoom::Layout::new(style, 1.25, percent);
            let work = RECT {
                left: 0,
                top: 0,
                right: g.width,
                bottom: g.height,
            };
            let mut bar = Toolbar::default();
            let above = g.y - g.toolbar.clearance();
            let below = g.y + g.h + g.toolbar.px(5);
            bar.place(g, work);
            assert_eq!(bar.top, below);
            bar.place(
                g,
                RECT {
                    bottom: g.y + g.h,
                    ..work
                },
            );
            assert_eq!(bar.top, above);
            bar.place(g, work);
            assert_eq!(bar.top, below);
            bar.side = Side::Above;
            bar.place(g, RECT { top: g.y, ..work });
            assert_eq!(bar.top, below);
            bar.place(g, work);
            assert_eq!(bar.top, above);
        }
    }
}
#[test]
fn toolbar_buttons_and_clearance() {
    let mut t = Toolbar {
        metrics: Metrics::new(1., 100),
        left: 27,
        top: 3,
        ..Default::default()
    };
    assert_eq!(t.hit(112, 12), None);
    t.visible = true;
    for top in [3, 206] {
        t.top = top;
        for i in 0..3 {
            assert_eq!(t.hit(56 + i * 58, top + 18), Some(i as usize));
        }
        assert_eq!(t.hit(56, top + 36), None);
        assert_eq!(t.hit(201, top), Some(3));
        assert_eq!(t.hit(261, top), None);
        assert_eq!(t.hit(56, 43), None);
    }
}
#[test]
fn scaled_toolbar_hits_and_corner_placement() {
    let mut bar = Toolbar {
        visible: true,
        ..Default::default()
    };
    for dpi in [1., 1.25, 1.5, 2.] {
        for style in Style::ALL {
            for percent in zoom::MIN..=zoom::MAX {
                let g = zoom::Layout::new(style, dpi, percent);
                let scale = (percent as f64 / 100.).max(0.90) * dpi;
                assert_eq!(g.toolbar.width(), (234. * scale).round() as i32);
                assert_eq!(g.toolbar.height(), (36. * scale).round() as i32);
                for left in [g.x, g.x + g.w - 2400] {
                    for top in [g.y, g.y + g.h - 1600] {
                        let work = RECT {
                            left,
                            top,
                            right: left + 2400,
                            bottom: top + 1600,
                        };
                        bar.place(g, work);
                        assert!(
                            bar.left >= left.max(0)
                                && bar.left + g.toolbar.width() <= work.right.min(g.width)
                        );
                        assert!(
                            bar.top >= top.max(0)
                                && bar.top + g.toolbar.height() <= work.bottom.min(g.height)
                        );
                        assert!(bar.top >= g.y + g.h || bar.top + g.toolbar.height() <= g.y);
                        for (i, cx) in [29, 87, 145, 202].into_iter().enumerate() {
                            assert_eq!(
                                bar.hit(bar.left + g.toolbar.px(cx), bar.top + g.toolbar.px(18)),
                                Some(i)
                            );
                        }
                        assert_eq!(bar.hit(bar.left + g.toolbar.width(), bar.top), None);
                    }
                }
            }
        }
    }
}
