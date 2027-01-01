use super::*;
use std::{fs, io, path::Path};

fn file() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    if exe.with_extension("taskbar").exists() {
        return Ok(exe.with_extension("position"));
    }
    Ok(intervals::path()?.with_file_name("position.txt"))
}

fn parse(s: &str) -> Option<(i32, i32)> {
    let mut parts = s.split_whitespace();
    let x = parts.next()?.parse::<i32>().ok()?;
    let y = parts.next()?.parse::<i32>().ok()?;
    if parts.next().is_some() || x.unsigned_abs() > 1_000_000 || y.unsigned_abs() > 1_000_000 {
        return None;
    }
    Some((x, y))
}

fn write(path: &Path, center: (i32, i32)) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.position.tmp", std::process::id()));
    fs::write(&tmp, format!("{} {}\n", center.0, center.1))?;
    fs::rename(tmp, path)
}

// The saved point is the visible widget's center in virtual desktop coordinates.
// Clamp the painted bounds, leaving transparent toolbar space outside the work area.
fn fit(center: (i32, i32), work: RECT, g: zoom::Layout) -> (i32, i32) {
    let left = work.left - g.x;
    let top = work.top - g.y;
    (
        (center.0 - g.width / 2).clamp(left, (work.right - g.x - g.w).max(left)),
        (center.1 - g.height / 2).clamp(top, (work.bottom - g.y - g.h).max(top)),
    )
}
pub unsafe fn origin(center: (i32, i32), g: zoom::Layout) -> (i32, i32) {
    match work_area(center.0, center.1) {
        Some(work) => fit(center, work, g),
        None => (center.0 - g.width / 2, center.1 - g.height / 2),
    }
}
unsafe fn work_area(x: i32, y: i32) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
    (GetMonitorInfoW(monitor, &mut info) != 0).then_some(info.rcWork)
}

pub unsafe fn initial(g: zoom::Layout) -> (i32, i32) {
    let point = file()
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| parse(&s));
    let (x, y) = point.unwrap_or((0, 0));
    let work = work_area(x, y).unwrap_or(RECT {
        left: 0,
        top: 0,
        right: GetSystemMetrics(SM_CXSCREEN),
        bottom: GetSystemMetrics(SM_CYSCREEN),
    });
    fit(
        point.unwrap_or(((work.left + work.right) / 2, (work.top + work.bottom) / 2)),
        work,
        g,
    )
}
pub unsafe fn adjust(hw: HWND, save: bool) {
    let mut r = RECT::default();
    if GetWindowRect(hw, &mut r) == 0 || IsIconic(hw) != 0 {
        return;
    }
    let g = STATE.with(|s| {
        let st = s.borrow();
        let a = st.as_ref().unwrap();
        a.layout()
    });
    let half = ((r.right - r.left) / 2, (r.bottom - r.top) / 2);
    let center = (r.left + half.0, r.top + half.1);
    let Some(work) = work_area(center.0, center.1) else {
        return;
    };
    let (left, top) = fit(center, work, g);
    if (left, top) != (r.left, r.top) {
        SetWindowPos(
            hw,
            null_mut(),
            left,
            top,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    if save
        && file()
            .and_then(|p| write(&p, (left + half.0, top + half.1)))
            .is_err()
    {
        MessageBoxW(
            hw,
            w!("本次位置已更新，但未能写入本地配置。"),
            w!("番茄伙伴"),
            MB_OK,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_coordinates_and_bad_values() {
        let path = std::env::temp_dir().join(format!("buddy-pos-{}.txt", std::process::id()));
        write(&path, (-300, 420)).unwrap();
        assert_eq!(
            parse(&fs::read_to_string(&path).unwrap()),
            Some((-300, 420))
        );
        fs::remove_file(path).unwrap();
        for s in ["", "1", "a b", "-2147483648 0", "1 2 3"] {
            assert_eq!(parse(s), None);
        }
    }
    #[test]
    fn position_after_monitor_change() {
        let work = RECT {
            left: -1920,
            top: 10,
            right: 0,
            bottom: 1040,
        };
        for style in Style::ALL {
            for dpi in [1., 1.25, 1.5, 2.] {
                for v in [50, 85, 100, 135, 200, 300] {
                    let g = zoom::Layout::new(style, dpi, v);
                    for center in [(-5000, -5000), (2000, 2500), (-960, 510)] {
                        let (l, t) = fit(center, work, g);
                        assert!(l + g.x >= work.left && l + g.x + g.w <= work.right);
                        assert!(t + g.y >= work.top && t + g.y + g.h <= work.bottom);
                        if center == (-960, 510) {
                            assert_eq!((l + g.width / 2, t + g.height / 2), center);
                        }
                    }
                }
            }
        }
    }
}
