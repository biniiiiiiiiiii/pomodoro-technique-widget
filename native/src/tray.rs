use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::{System::Threading::CreateMutexW, UI::Shell::*};

pub const CALLBACK: u32 = WM_APP + 2;
pub const RESTORE: u32 = WM_APP + 3;
pub const REFRESH: u32 = WM_APP + 4;
pub const RETRY: usize = 5;
static TASKBAR: AtomicU32 = AtomicU32::new(0);

pub fn is_restart(message: u32) -> bool {
    message != 0 && message == TASKBAR.load(Ordering::Relaxed)
}
pub unsafe fn primary(class: *const u16, testing: bool) -> bool {
    // Windows releases this session-local mutex handle at process exit.
    let name = if testing {
        w!("Local\\TomatoBuddy.Tray.Test")
    } else {
        w!("Local\\TomatoBuddy.Tray")
    };
    let handle = CreateMutexW(null(), 0, name);
    if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
        let existing = FindWindowW(class, null());
        if !existing.is_null() {
            PostMessageW(existing, RESTORE, 0, 0);
        }
        CloseHandle(handle);
        return false;
    }
    TASKBAR.store(
        RegisterWindowMessageW(w!("TaskbarCreated")),
        Ordering::Relaxed,
    );
    true
}

pub(super) fn info(hw: HWND) -> NOTIFYICONDATAW {
    let (icon, view, mode) = STATE.with(|s| {
        let state = s.borrow();
        let a = state.as_ref().unwrap();
        (a.icon, a.view, a.mode())
    });
    let label = ["准备专注", "专注中", "已暂停", "短休息", "长休息", "已完成"][mode];
    let tip = wide(&format!(
        "番茄伙伴 · {label} {:02}:{:02}\n单击显示或隐藏，右键打开菜单",
        view.0 / 60,
        view.0 % 60
    ));
    let mut text = [0u16; 128];
    text[..tip.len()].copy_from_slice(&tip);
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hw,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: icon,
        szTip: text,
        ..Default::default()
    }
}
pub unsafe fn remove(hw: HWND) {
    let data = info(hw);
    Shell_NotifyIconW(NIM_DELETE, &data);
}
pub unsafe fn register(hw: HWND) -> bool {
    let data = info(hw);
    let ok = Shell_NotifyIconW(NIM_ADD, &data) != 0 || Shell_NotifyIconW(NIM_MODIFY, &data) != 0;
    if ok {
        KillTimer(hw, RETRY);
    } else {
        SetTimer(hw, RETRY, 4000, None);
        if IsWindowVisible(hw) == 0 {
            show(hw);
        }
    }
    ok
}
pub unsafe fn refresh(hw: HWND) -> bool {
    let mut data = info(hw);
    data.uFlags = NIF_TIP;
    Shell_NotifyIconW(NIM_MODIFY, &data) != 0 || register(hw)
}

pub unsafe fn show(hw: HWND) {
    position::adjust(hw, false);
    ShowWindow(hw, SW_SHOWNORMAL);
    SetForegroundWindow(hw);
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        let a = state.as_mut().unwrap();
        a.update(hw, "read");
        if a.style != Style::Minimal {
            SetTimer(hw, 3, 7200, None);
        }
    });
    InvalidateRect(hw, null(), 0);
}
pub unsafe fn toggle(hw: HWND) {
    if IsWindowVisible(hw) == 0 {
        show(hw);
        return;
    }
    // Always keep a path back to the window when Explorer is unavailable.
    if !refresh(hw) {
        MessageBoxW(
            hw,
            w!("暂时无法连接系统托盘。小组件将保持显示，请稍后重试。"),
            w!("番茄伙伴"),
            MB_OK,
        );
        return;
    }
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.toolbar.hide(hw);
        a.frame = 0;
        a.frames = &[];
    });
    KillTimer(hw, 2);
    KillTimer(hw, 3);
    ShowWindow(hw, SW_HIDE);
}
pub unsafe fn event(hw: HWND, event: u32) {
    match event {
        NIN_BALLOONUSERCLICK => show(hw),
        WM_LBUTTONUP | NIN_SELECT => toggle(hw),
        WM_RBUTTONUP | WM_CONTEXTMENU => menu(hw),
        _ => {}
    }
}

#[test]
#[ignore = "Requires a Windows desktop with Explorer"]
fn shell_icon_lifecycle() {
    unsafe {
        let icon = LoadIconW(null_mut(), IDI_APPLICATION);
        init_state(
            Style::Buddy,
            1.,
            icon,
            PathBuf::new(),
            intervals::Preferences::default(),
        );
        let hw = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            w!("STATIC"),
            w!("Tomato tray check"),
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
        SetLayeredWindowAttributes(hw, 0, 0, LWA_ALPHA);
        ShowWindow(hw, SW_SHOWNOACTIVATE);
        assert!(register(hw));
        let data = info(hw);
        assert_ne!(Shell_NotifyIconW(NIM_MODIFY, &data), 0);
        STATE.with(|s| s.borrow_mut().as_mut().unwrap().update(hw, "toggle"));
        event(hw, WM_LBUTTONUP);
        assert_eq!(IsWindowVisible(hw), 0);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        event(hw, WM_LBUTTONUP);
        assert_ne!(IsWindowVisible(hw), 0);
        STATE.with(|s| assert_eq!(s.borrow().as_ref().unwrap().view, (1499, true)));
        remove(hw);
        assert_eq!(Shell_NotifyIconW(NIM_MODIFY, &data), 0);
        assert!(register(hw));
        remove(hw);
        DestroyWindow(hw);
    }
}
