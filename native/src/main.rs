#![windows_subsystem = "windows"]
#[path = "../../src-tauri/src/bridge.rs"]
#[allow(dead_code)]
mod bridge;
mod character;
#[path = "../../src-tauri/src/clock.rs"]
mod clock;
#[path = "../../src-tauri/src/intervals.rs"]
#[allow(dead_code)]
mod intervals;
mod position;
mod reminder;
mod settings;
mod startup;
mod style;
mod theme;
mod toolbar;
mod tray;
mod zoom;
use character::Character;
use clock::Clock;
use std::{
    cell::RefCell,
    path::PathBuf,
    process::{Child, Command},
    ptr::{null, null_mut},
    time::Instant,
};
use style::Style;
use toolbar::{Side, Toolbar};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};

struct Widget {
    character: Character,
    style: Style,
    phase: usize,
    round: usize,
    ready: bool,
    frames: &'static [usize],
    frame: usize,
    clock: Clock,
    config: [u64; 4],
    reminders: [bool; 4],
    pending: Option<reminder::Reminder>,
    toolbar: Toolbar,
    zoom: zoom::Zoom,
    dragging: bool,
    view: (u64, bool),
    settings: Option<settings::Session>,
    pinned: bool,
    icon: HICON,
    scale: f64,
    folder: PathBuf,
}
thread_local! {static STATE:RefCell<Option<Widget>>=const {RefCell::new(None)};}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
// Manual jumps do not count as completed focus sessions.
fn next_phase(cmd: &str, phase: usize, round: &mut usize, interval: usize) -> usize {
    match cmd {
        "short" => 1,
        "long" => 2,
        "focus" => 0,
        _ if phase != 0 => 0,
        _ if *round + 1 >= interval => {
            *round = 0;
            2
        }
        _ => {
            *round += 1;
            1
        }
    }
}
const SETTINGS_ERROR: u32 = WM_APP + 1;
impl Widget {
    fn mode(&self) -> usize {
        if self.view.0 == 0 {
            5
        } else if self.view.1 {
            if self.phase == 0 {
                1
            } else {
                self.phase + 2
            }
        } else if self.ready {
            0
        } else {
            2
        }
    }
    unsafe fn animate(&mut self, hw: HWND, frames: &'static [usize]) {
        if self.style == Style::Minimal || IsWindowVisible(hw) == 0 {
            return;
        }
        KillTimer(hw, 2);
        self.frames = frames;
        self.step(hw);
    }
    unsafe fn step(&mut self, hw: HWND) {
        KillTimer(hw, 2);
        if let Some((&frame, tail)) = self.frames.split_first() {
            self.frame = frame;
            self.frames = tail;
            InvalidateRect(hw, null(), 0);
            if !tail.is_empty() {
                SetTimer(hw, 2, if frame == 1 { 120 } else { 85 }, None);
            }
        }
    }
    unsafe fn update(&mut self, hw: HWND, cmd: &str) {
        self.update_at(hw, cmd, Instant::now());
    }
    unsafe fn update_at(&mut self, hw: HWND, cmd: &str, now: Instant) {
        let old = self.mode();
        let mut command = cmd;
        if cmd == "reset" {
            self.phase = 0;
            self.ready = true;
            self.clock.configure(self.config[0]);
        } else if cmd == "short" || cmd == "long" || cmd == "focus" || (cmd == "toggle" && old == 5)
        {
            self.phase = next_phase(cmd, self.phase, &mut self.round, self.config[3] as usize);
            self.clock.configure(self.config[self.phase]);
            self.clock.update("reset", now);
            command = "toggle";
        }
        if command == "toggle" {
            self.ready = false;
        }
        // A click during the final timer tick must not restart an expired timer.
        let view = if command == "toggle"
            && self.view.1
            && cmd == "toggle"
            && self.clock.update("read", now).0 == 0
        {
            (0, false)
        } else {
            self.clock.update(command, now)
        };
        if let Some(alert) = reminder::Reminder::completion(self, view) {
            self.pending = Some(alert);
            PostMessageW(hw, reminder::FINISHED, 0, 0);
        }
        if self.view != view || cmd != "read" {
            PostMessageW(hw, tray::REFRESH, 0, 0);
            InvalidateRect(hw, null(), 0);
        }
        self.view = view;
        let mode = self.mode();
        if mode != old || cmd != "read" {
            self.animate(
                hw,
                match mode {
                    1 => &[2, 3, 0],
                    3 | 4 => &[1, 2, 0],
                    5 => &[2, 3, 4, 4, 3, 0, 2, 0],
                    _ => &[2, 0],
                },
            );
        }
        if self.view.1 || self.settings.is_some() {
            SetTimer(hw, 1, 250, None);
        } else {
            KillTimer(hw, 1);
        }
    }
    unsafe fn open(&mut self, hw: HWND) {
        self.toolbar.hide(hw);
        if self.settings.is_none() {
            let center = settings::center(hw);
            match Command::new(self.folder.join("Settings.exe"))
                .arg("--settings")
                .arg((hw as usize).to_string())
                .arg(center.0.to_string())
                .arg(center.1.to_string())
                .spawn()
            {
                Ok(child) => {
                    self.settings = Some(settings::Session {
                        child,
                        original: settings::Look::current(self),
                        center,
                        saved: false,
                    })
                }
                Err(_) => {
                    PostMessageW(hw, SETTINGS_ERROR, 0, 0);
                }
            }
        }
        self.update(hw, "read");
    }
    unsafe fn draw(&self, hw: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let target = BeginPaint(hw, &mut ps);
        let g = self.layout();
        let p = |v: i32| (v as f64 * g.scale).round() as i32;
        let dc = CreateCompatibleDC(target);
        let bitmap = CreateCompatibleBitmap(target, g.width, g.height);
        let old = SelectObject(dc, bitmap);
        let rect = RECT {
            left: 0,
            top: 0,
            right: g.width,
            bottom: g.height,
        };
        let brush = GetStockObject(DC_BRUSH);
        let old_brush = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        SetDCBrushColor(dc, 0xff00ff);
        FillRect(dc, &rect, brush);
        let (width, height) = self.style.size();
        let (left, top) = (g.x, g.y);
        SetViewportOrgEx(dc, left, top, null_mut());
        let theme = self.character.theme();
        let minimal = self.style == Style::Minimal;
        let buddy = self.style == Style::Buddy;
        if buddy {
            for (inset, color, lower) in [
                (0, theme.ink, 52),
                (2, theme.soft, 50),
                (2, theme.paper, 47),
            ] {
                SetDCBrushColor(dc, color);
                RoundRect(
                    dc,
                    p(inset),
                    p(inset),
                    p(width - inset),
                    p(lower),
                    p(33),
                    p(33),
                );
            }
            for (size, color) in [(10, theme.ink), (7, theme.paper)] {
                SetDCBrushColor(dc, color);
                let pts = [
                    POINT {
                        x: p(66 - size),
                        y: p(48),
                    },
                    POINT {
                        x: p(66 + size),
                        y: p(48),
                    },
                    POINT {
                        x: p(66),
                        y: p(48 + size),
                    },
                ];
                Polygon(dc, pts.as_ptr(), 3);
            }
        } else {
            let colors = if minimal {
                [0x221b16, theme.ink]
            } else {
                [theme.ink, theme.paper]
            };
            for (inset, color) in colors.into_iter().enumerate() {
                let d = inset as i32;
                SetDCBrushColor(dc, color);
                RoundRect(
                    dc,
                    p(d),
                    p(d),
                    p(width - d),
                    p(height - d),
                    p(height),
                    p(height),
                );
            }
        }
        SetBkMode(dc, 1);
        SetTextAlign(dc, TA_CENTER);
        let text = |s: &str, x, y, size, weight, color, font| {
            let f = CreateFontW(-p(size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, font);
            let prev = SelectObject(dc, f);
            SetTextColor(dc, color);
            let data = wide(s);
            TextOutW(dc, p(x), p(y), data.as_ptr(), data.len() as i32 - 1);
            SelectObject(dc, prev);
            DeleteObject(f);
        };
        let (n, running) = self.view;
        let label = [
            "准备专注",
            "专注中",
            "已暂停",
            "短休息",
            "长休息",
            if self.phase == 0 {
                "专注完成"
            } else {
                "休息结束"
            },
        ][self.mode()];
        let rest = self.phase != 0;
        let (tx, ty, cx, cy) = match self.style {
            Style::Buddy => (44, 19, 102, 26),
            Style::Capsule => (99, 24, 159, 31),
            Style::Minimal => (63, 6, 20, 18),
        };
        if !minimal {
            text(
                label,
                tx,
                ty - 14,
                11,
                600,
                if rest { 0x537322 } else { theme.label },
                w!("Microsoft YaHei UI"),
            );
        }
        text(
            &format!("{:02}:{:02}", n / 60, n % 60),
            tx,
            ty,
            if minimal { 21 } else { 23 },
            700,
            if minimal { 0xffffff } else { theme.ink },
            w!("Consolas"),
        );
        if minimal {
            SetDCBrushColor(dc, if rest { 0xa6e39b } else { theme.light });
        } else {
            SetDCBrushColor(dc, if rest { 0x547820 } else { theme.accent });
            Ellipse(dc, p(cx - 16), p(cy - 16), p(cx + 16), p(cy + 16));
            SetDCBrushColor(dc, 0xffffff);
        }
        if running {
            for x in [cx - 6, cx + 2] {
                Rectangle(dc, p(x), p(cy - 7), p(x + 4), p(cy + 7));
            }
        } else {
            let pts = [
                POINT {
                    x: p(cx - 4),
                    y: p(cy - 8),
                },
                POINT {
                    x: p(cx + 7),
                    y: p(cy),
                },
                POINT {
                    x: p(cx - 4),
                    y: p(cy + 8),
                },
            ];
            Polygon(dc, pts.as_ptr(), 3);
        }
        SetViewportOrgEx(dc, 0, 0, null_mut());
        self.toolbar.paint(dc, self);
        SelectObject(dc, old_brush);
        SelectObject(dc, pen);
        if !minimal {
            let mut info = BITMAPINFO::default();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 56,
                biHeight: -48,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            };
            let mut pixels = [0u32; 56 * 48];
            self.character.paint(
                self.mode(),
                self.frame,
                if buddy { 0xff00ff } else { theme.dib_paper() },
                &mut pixels,
            );
            let (sx, sy, sw, sh) = if buddy {
                (10, 61, 112, 96)
            } else {
                (8, 7, 56, 48)
            };
            if !buddy {
                // Clip the sprite background to the interior so it never covers the rim.
                let inside = CreateRoundRectRgn(
                    left + p(1),
                    top + p(1),
                    left + p(width - 1),
                    top + p(height - 1),
                    p(height),
                    p(height),
                );
                SelectClipRgn(dc, inside);
                DeleteObject(inside);
            }
            SetStretchBltMode(dc, COLORONCOLOR);
            StretchDIBits(
                dc,
                left + p(sx),
                top + p(sy),
                p(sw),
                p(sh),
                0,
                0,
                56,
                48,
                pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }

        SelectClipRgn(dc, null_mut());
        BitBlt(target, 0, 0, g.width, g.height, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(hw, &ps);
    }
}
unsafe fn menu(hw: HWND) {
    let m = CreatePopupMenu();
    let pinned = STATE.with(|s| s.borrow().as_ref().unwrap().pinned);
    let config = STATE.with(|s| s.borrow().as_ref().unwrap().config);
    let (current, side, character, dpi) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.toolbar.hide(hw);
        (a.style, a.toolbar.side, a.character, a.scale)
    });
    let (n, running) = STATE.with(|s| s.borrow().as_ref().unwrap().view);
    let visible = IsWindowVisible(hw) != 0;
    AppendMenuW(
        m,
        MF_STRING,
        20,
        if visible {
            w!("隐藏小组件")
        } else {
            w!("显示小组件")
        },
    );
    let action = if running {
        "暂停"
    } else if n == 0 {
        "下一阶段"
    } else {
        "开始 / 继续"
    };
    AppendMenuW(
        m,
        MF_STRING,
        21,
        wide(&format!("{action}    {:02}:{:02}", n / 60, n % 60)).as_ptr(),
    );
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    let icons = character.submenu(m, dpi);
    let styles = CreatePopupMenu();
    for (i, style) in Style::ALL.into_iter().enumerate() {
        AppendMenuW(
            styles,
            MF_STRING | if current == style { MF_CHECKED } else { 0 },
            10 + i,
            wide(style.label()).as_ptr(),
        );
    }
    AppendMenuW(m, MF_POPUP, styles as usize, w!("展示样式"));
    zoom::submenu(m);
    let sides = CreatePopupMenu();
    for (id, placement, label) in [(42, Side::Above, w!("上方")), (43, Side::Below, w!("下方"))]
    {
        AppendMenuW(
            sides,
            MF_STRING | if side == placement { MF_CHECKED } else { 0 },
            id,
            label,
        );
    }
    AppendMenuW(m, MF_POPUP, sides as usize, w!("工具条位置"));
    AppendMenuW(m, MF_STRING, 1, w!("设置…"));
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(
        m,
        MF_STRING,
        5,
        wide(&format!("专注 · {} 分钟", config[0])).as_ptr(),
    );
    AppendMenuW(
        m,
        MF_STRING,
        6,
        wide(&format!("短休息 · {} 分钟", config[1])).as_ptr(),
    );
    AppendMenuW(
        m,
        MF_STRING,
        7,
        wide(&format!("长休息 · {} 分钟", config[2])).as_ptr(),
    );
    AppendMenuW(m, MF_STRING, 2, w!("重置到待机"));
    AppendMenuW(
        m,
        MF_STRING,
        3,
        if pinned {
            w!("取消置顶")
        } else {
            w!("置顶")
        },
    );
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    let flags = match startup::enabled() {
        Ok(true) => MF_CHECKED,
        Ok(false) => 0,
        Err(_) => MF_GRAYED,
    };
    AppendMenuW(m, MF_STRING | flags, 22, w!("开机自启动"));
    AppendMenuW(m, MF_STRING, 4, w!("退出番茄伙伴"));
    let menu_brush = character.theme().menu(m);
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hw);
    let id = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hw,
        null(),
    );
    DestroyMenu(m);
    DeleteObject(menu_brush);
    drop(icons);
    PostMessageW(hw, WM_NULL, 0, 0);
    if let Some(character) = Character::command(id) {
        character.select(hw);
        return;
    }
    match id {
        42 => Side::Above.select(hw),
        43 => Side::Below.select(hw),
        30..=38 | 40 | 41 => {
            let current = STATE.with(|s| s.borrow().as_ref().unwrap().zoom.percent);
            let value = match id {
                40 => current + 5,
                41 => current - 5,
                _ => zoom::PRESETS[(id - 30) as usize],
            };
            zoom::apply(hw, value, false);
            zoom::commit(hw);
        }
        20 => tray::toggle(hw),
        21 => STATE.with(|s| s.borrow_mut().as_mut().unwrap().update(hw, "toggle")),
        22 => {
            if let Err(error) = startup::toggle() {
                MessageBoxW(
                    hw,
                    wide(&format!("未能修改开机自启动。{error}")).as_ptr(),
                    w!("番茄伙伴"),
                    MB_OK,
                );
            }
        }
        10..=12 => style::switch(hw, Style::ALL[(id - 10) as usize]),
        1 => settings::open(hw),
        2 => STATE.with(|s| s.borrow_mut().as_mut().unwrap().update(hw, "reset")),
        3 => {
            let top = STATE.with(|s| {
                let mut st = s.borrow_mut();
                let a = st.as_mut().unwrap();
                a.pinned = !a.pinned;
                a.pinned
            });
            SetWindowPos(
                hw,
                if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE,
            );
        }
        5..=7 => STATE.with(|s| {
            s.borrow_mut()
                .as_mut()
                .unwrap()
                .update(hw, ["focus", "short", "long"][(id - 5) as usize])
        }),
        4 => {
            DestroyWindow(hw);
        }
        _ => {}
    }
}
unsafe extern "system" fn proc(hw: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if tray::is_restart(msg) {
        tray::register(hw);
        return 0;
    }
    if msg == WM_TIMER && wp == 1 {
        settings::poll(hw);
    }
    match msg {
        bridge::MESSAGE => return settings::message(hw, wp, lp as u32),
        tray::CALLBACK => tray::event(hw, lp as u32),
        tray::RESTORE => tray::show(hw),
        reminder::FINISHED => {
            let pending = STATE.with(|s| s.borrow_mut().as_mut().unwrap().pending.take());
            if let Some(alert) = pending {
                alert.deliver(hw);
            }
        }
        tray::REFRESH => {
            tray::refresh(hw);
        }
        WM_TIMER if wp == tray::RETRY => {
            tray::register(hw);
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            position::adjust(hw, false);
        }
        SETTINGS_ERROR => {
            MessageBoxW(
                hw,
                w!("请检查 Settings.exe 是否与主程序在同一目录。"),
                w!("无法打开设置"),
                MB_OK,
            );
        }
        WM_SETCURSOR => {
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            ScreenToClient(hw, &mut pt);
            if STATE.with(|s| {
                s.borrow()
                    .as_ref()
                    .is_some_and(|a| a.zoom.drag.is_some() || a.toolbar.hit(pt.x, pt.y) == Some(3))
            }) {
                SetCursor(LoadCursorW(null_mut(), IDC_SIZEWE));
                return 1;
            }
            return DefWindowProcW(hw, msg, wp, lp);
        }
        WM_MOUSEWHEEL if wp & 8 != 0 => zoom::wheel(hw, (wp >> 16) as i16 as i32),
        WM_LBUTTONUP => {
            zoom::moving(hw);
            zoom::finish(hw, false)
        }
        WM_CAPTURECHANGED => zoom::finish(hw, false),
        WM_CANCELMODE => zoom::finish(hw, true),
        WM_KEYDOWN if wp == 27 => zoom::finish(hw, true),
        WM_TIMER if wp == zoom::SAVE_TIMER => zoom::commit(hw),
        WM_MOUSEMOVE if zoom::moving(hw) => {}
        WM_MOUSEMOVE => STATE.with(|s| {
            let mut st = s.borrow_mut();
            let a = st.as_mut().unwrap();
            if !a.dragging {
                a.toolbar.track(hw, a.layout(), a.zoom.drag.is_some());
            }
        }),
        WM_TIMER => STATE.with(|s| {
            let mut st = s.borrow_mut();
            let a = st.as_mut().unwrap();
            match wp {
                1 => a.update(hw, "read"),
                2 => a.step(hw),
                4 if a.toolbar.visible => a.toolbar.track(hw, a.layout(), a.zoom.drag.is_some()),
                3 if a.mode() < 3 && a.frames.is_empty() => a.animate(hw, &[1, 0]),
                _ => {}
            }
        }),
        WM_PAINT => STATE.with(|s| s.borrow().as_ref().unwrap().draw(hw)),
        WM_LBUTTONDOWN => {
            let (x, y, hit, style) = STATE.with(|s| {
                let st = s.borrow();
                let a = st.as_ref().unwrap();
                let raw_x = lp as u16 as i16 as i32;
                let raw_y = (lp >> 16) as i16 as i32;
                let (x, y) = a.layout().local(raw_x, raw_y);
                (x, y, a.toolbar.hit(raw_x, raw_y), a.style)
            });
            if let Some(index) = hit {
                if index == 2 {
                    settings::open(hw);
                    return 0;
                }
                if index == 3 {
                    zoom::begin(hw);
                    return 0;
                }
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let a = st.as_mut().unwrap();
                    let cmd = match index {
                        0 if a.view.0 == 0 => "toggle",
                        0 if a.phase == 0 => "short",
                        0 => "focus",
                        1 if a.toolbar.ask_reset(hw) => "reset",
                        1 => return,
                        _ => return,
                    };
                    a.toolbar.hide(hw);
                    a.update(hw, cmd);
                });
            } else if !(0..style.size().0).contains(&x) || !(0..style.size().1).contains(&y) {
                return 0;
            } else if !style.button(x) || style.avatar(x, y) {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let a = st.as_mut().unwrap();
                    a.toolbar.hide(hw);
                    a.dragging = true;
                });
                let mut before = RECT::default();
                GetWindowRect(hw, &mut before);
                SendMessageW(hw, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                STATE.with(|s| s.borrow_mut().as_mut().unwrap().dragging = false);
                let mut after = RECT::default();
                GetWindowRect(hw, &mut after);
                if before.left != after.left || before.top != after.top {
                    position::adjust(hw, true);
                    STATE.with(|s| {
                        if let Some(session) = s.borrow_mut().as_mut().unwrap().settings.as_mut() {
                            session.center = settings::center(hw);
                        }
                    });
                } else {
                    if !style.avatar(x, y) {
                        STATE.with(|s| s.borrow_mut().as_mut().unwrap().update(hw, "toggle"));
                        return 0;
                    }
                    STATE.with(|s| {
                        s.borrow_mut()
                            .as_mut()
                            .unwrap()
                            .animate(hw, &[2, 3, 5, 5, 0])
                    });
                }
            } else {
                STATE.with(|s| s.borrow_mut().as_mut().unwrap().update(hw, "toggle"));
            }
        }
        WM_RBUTTONUP => menu(hw),
        WM_DESTROY => {
            zoom::commit(hw);
            tray::remove(hw);
            STATE.with(|s| {
                let mut state = s.borrow_mut();
                let a = state.as_mut().unwrap();
                if let Some(child) = a.settings.as_mut() {
                    let _ = child.child.kill();
                    let _ = child.child.wait();
                }
                DestroyIcon(a.icon);
            });
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hw, msg, wp, lp),
    }
    0
}
fn init_state(
    style: Style,
    scale: f64,
    icon: HICON,
    folder: PathBuf,
    prefs: intervals::Preferences,
) {
    let config = prefs.durations;
    let mut clock = Clock::default();

    clock.configure(config[0]);
    let view = clock.update("reset", Instant::now());
    STATE.with(|s| {
        *s.borrow_mut() = Some(Widget {
            character: Character::default(),
            style,
            clock,
            phase: 0,
            round: 0,
            ready: true,
            frames: &[],
            frame: 0,
            config,
            reminders: prefs.reminders,
            pending: None,
            toolbar: Toolbar::default(),
            zoom: zoom::Zoom::default(),
            dragging: false,
            view,
            settings: None,
            pinned: true,
            icon,
            scale,
            folder,
        })
    });
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let instance = GetModuleHandleW(null());
        let testing = std::env::current_exe()
            .unwrap()
            .with_extension("taskbar")
            .exists();
        let class = if testing {
            w!("TomatoBuddyTrayTest")
        } else {
            w!("TomatoBuddyTray")
        };
        if !tray::primary(class, testing) {
            return;
        }
        let folder = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned();
        let scale = GetDpiForSystem() as f64 / 96.;

        let icon = LoadImageW(
            null_mut(),
            wide(&folder.join("icon.ico").to_string_lossy()).as_ptr(),
            IMAGE_ICON,
            (48. * scale).round() as i32,
            (48. * scale).round() as i32,
            LR_LOADFROMFILE,
        );
        let icon = if icon.is_null() {
            CopyIcon(LoadIconW(null_mut(), IDI_APPLICATION))
        } else {
            icon
        };
        let wc = WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let style = Style::path().map(|p| Style::read(&p)).unwrap_or_default();
        init_state(style, scale, icon, folder, intervals::load());
        let g = STATE.with(|s| {
            let mut st = s.borrow_mut();
            let a = st.as_mut().unwrap();
            a.character = Character::load();
            a.zoom = zoom::Zoom::load();
            a.toolbar.side = Side::load();
            a.layout()
        });
        let (left, top) = position::initial(g);
        let hw = CreateWindowExW(
            WS_EX_LAYERED
                | WS_EX_TOPMOST
                | if testing {
                    WS_EX_APPWINDOW
                } else {
                    WS_EX_TOOLWINDOW
                },
            class,
            w!("番茄伙伴 · 原生计时"),
            WS_POPUP,
            left,
            top,
            g.width,
            g.height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        assert!(!hw.is_null());
        SetLayeredWindowAttributes(hw, 0xff00ff, 255, LWA_COLORKEY);
        if style != Style::Minimal {
            SetTimer(hw, 3, 7200, None);
        }
        ShowWindow(hw, SW_SHOW);
        tray::register(hw);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
#[test]
fn long_break_frequency_and_skips() {
    let mut round = 0;
    assert_eq!(next_phase("toggle", 0, &mut round, 3), 1);
    assert_eq!(next_phase("toggle", 1, &mut round, 3), 0);
    assert_eq!(next_phase("short", 0, &mut round, 3), 1);
    assert_eq!(round, 1);
    assert_eq!(next_phase("toggle", 0, &mut round, 3), 1);
    assert_eq!(next_phase("toggle", 0, &mut round, 3), 2);
    assert_eq!(round, 0);
    assert_eq!(next_phase("toggle", 0, &mut round, 1), 2);
    assert_eq!(next_phase("toggle", 2, &mut round, 1), 0);
}
