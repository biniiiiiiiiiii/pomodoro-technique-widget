#![cfg_attr(windows, windows_subsystem = "windows")]
use std::sync::Mutex;
use std::time::Instant;
use tauri::Manager;

mod clock;
use clock::Clock;
#[tauri::command]
fn clock(cmd: String, state: tauri::State<'_, Mutex<Clock>>) -> (u64, bool) {
    state.lock().unwrap().update(&cmd, Instant::now())
}

// The visible capsule is 222 x 66 logical pixels at (12,17).
#[cfg(windows)]
fn shape(win: &tauri::WebviewWindow) -> tauri::Result<()> {
    use std::ffi::c_void;
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> *mut c_void;
        fn PtInRegion(rgn: *mut c_void, x: i32, y: i32) -> i32;
        fn DeleteObject(obj: *mut c_void) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowRgn(hwnd: *mut c_void, rgn: *mut c_void, redraw: i32) -> i32;
    }
    let scale = win.scale_factor()?;
    let px = |n: f64| (n * scale).round() as i32;
    let handle = win.hwnd()?.0;
    unsafe {
        let region = CreateRoundRectRgn(
            px(12.),
            px(17.),
            px(234.) + 1,
            px(83.) + 1,
            px(66.),
            px(66.),
        );
        if region.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        // Exercise input boundaries before transferring ownership to Windows.
        debug_assert_eq!(PtInRegion(region, px(3.), px(50.)), 0);
        debug_assert_eq!(PtInRegion(region, px(13.), px(18.)), 0);
        for x in [48., 100., 176., 209.] {
            debug_assert_ne!(PtInRegion(region, px(x), px(50.)), 0);
        }
        if SetWindowRgn(handle, region, 1) == 0 {
            let error = std::io::Error::last_os_error();
            DeleteObject(region);
            return Err(error.into());
        }
    }
    Ok(())
}
#[allow(dead_code)]
mod bridge;
mod intervals;

fn request(code: u32) -> Result<u64, String> {
    #[cfg(windows)]
    if std::env::args().nth(1).as_deref() == Some("--settings") {
        #[link(name = "user32")]
        extern "system" {
            fn SendMessageTimeoutW(
                hwnd: usize,
                msg: u32,
                wp: usize,
                lp: isize,
                flags: u32,
                timeout: u32,
                result: *mut usize,
            ) -> isize;
        }
        if let Some(hw) = std::env::args()
            .nth(2)
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&v| v != 0)
        {
            let mut result = 0;
            let sent = unsafe {
                SendMessageTimeoutW(
                    hw,
                    bridge::MESSAGE,
                    std::process::id() as usize,
                    code as isize,
                    2,
                    1500,
                    &mut result,
                )
            };
            if sent != 0 && result != 0 {
                return Ok(result as u64);
            }
        }
    }
    Err("未能同步，请检查桌面伙伴是否在运行及配置目录是否可写。".to_owned())
}
#[tauri::command]
fn preview(field: u32, value: u32) -> Result<[u64; 6], String> {
    if field > 4 || value > 300 {
        return Err("无效的外观设置".into());
    }
    request((field << 16) | value).map(bridge::decode)
}

fn place_settings(win: &tauri::WebviewWindow) -> tauri::Result<()> {
    let point: Vec<i32> = std::env::args()
        .skip(3)
        .filter_map(|s| s.parse().ok())
        .collect();
    if let [x, y] = point.as_slice() {
        if let Some(m) = win.monitor_from_point(*x as f64, *y as f64)? {
            let area = m.work_area();
            let origin = area.position;
            let size = area.size;
            let scale = m.scale_factor();
            let width = (560. * scale).round() as u32;
            let outer = win.outer_size()?;
            let inner = win.inner_size()?;
            let margin = outer.height.saturating_sub(inner.height);
            let height =
                ((690. * scale).round() as u32).min(size.height.saturating_sub(margin + 16));
            win.set_size(tauri::PhysicalSize::new(
                width.min(size.width.saturating_sub(24)),
                height,
            ))?;
            let outer = win.outer_size()?;
            let right = origin.x + size.width as i32 - outer.width as i32;
            let bottom = origin.y + size.height as i32 - outer.height as i32;
            let gap = (300. * scale) as i32;
            let left = if *x - origin.x > (origin.x + size.width as i32 - *x) {
                *x - gap - outer.width as i32
            } else {
                *x + gap
            };
            win.set_position(tauri::PhysicalPosition::new(
                left.clamp(origin.x, right.max(origin.x)),
                (*y - outer.height as i32 / 2).clamp(origin.y, bottom.max(origin.y)),
            ))?;
        }
    }
    Ok(())
}
#[tauri::command]
fn save_intervals(
    app: tauri::AppHandle,
    values: [u64; 4],
    reminders: [bool; 4],
) -> Result<(), String> {
    if std::env::args().nth(1).as_deref() != Some("--settings") {
        return Err("请从伙伴窗口打开设置".into());
    }
    let code = bridge::pack(values, reminders).ok_or("请检查时间范围")?;
    if std::env::args().nth(2).is_some() {
        request(code)?;
    } else {
        intervals::save(intervals::Preferences {
            durations: values,
            reminders,
        })
        .map_err(|_| "保存失败，请检查配置目录")?;
    }
    app.exit(0);
    Ok(())
}
fn main() {
    let mut context = tauri::generate_context!();
    let settings = std::env::args().nth(1).as_deref() == Some("--settings");
    if settings {
        let win = &mut context.config_mut().app.windows[0];
        win.title = "番茄伙伴 · 设置".into();
        win.width = 560.;
        win.height = 690.;
        win.visible = false;
        win.transparent = false;
        win.decorations = true;
        win.skip_taskbar = false;
        win.always_on_top = true;
        let prefs = intervals::load();
        let config = prefs.durations.map(|x| x.to_string()).join("-")
            + "-"
            + &prefs.reminders.map(|x| u8::from(x).to_string()).join("-");
        let link = if std::env::args().nth(2).is_some() {
            "-live"
        } else {
            ""
        };
        win.url = tauri::WebviewUrl::App(format!("index.html#settings-{config}{link}").into());
    }
    tauri::Builder::default()
        .manage(Mutex::new({
            let mut c = Clock::default();
            c.update("reset", Instant::now());
            c
        }))
        .invoke_handler(tauri::generate_handler![clock, preview, save_intervals])
        .setup(move |app| {
            if settings {
                let win = app.get_webview_window("main").unwrap();
                let _ = place_settings(&win);
                win.show()?;
                win.set_focus()?;
                return Ok(());
            }
            let win = app.get_webview_window("main").unwrap();
            #[cfg(windows)]
            {
                shape(&win)?;
                let copy = win.clone();
                win.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::ScaleFactorChanged { .. }) {
                        if let Err(e) = shape(&copy) {
                            eprintln!("{e}");
                        }
                    }
                });
            }
            #[cfg(not(windows))]
            let _ = win;
            Ok(())
        })
        .run(context)
        .expect("Failed to launch Tomato Buddy");
}
