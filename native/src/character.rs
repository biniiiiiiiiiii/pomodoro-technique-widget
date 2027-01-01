use super::*;
use std::{fs, io, path::Path};

const ROLES: [(&str, &str); 12] = [
    ("tomato", "番茄"),
    ("carrot", "胡萝卜"),
    ("broccoli", "西兰花"),
    ("pumpkin", "南瓜"),
    ("eggplant", "茄子"),
    ("corn", "玉米"),
    ("strawberry", "草莓"),
    ("orange", "橙子"),
    ("blueberry", "蓝莓"),
    ("watermelon", "西瓜"),
    ("pear", "梨"),
    ("pineapple", "菠萝"),
];
const PIXELS: usize = 56 * 48;
const ATLAS: &[u8; 1024 + ROLES.len() * 36 * PIXELS] = include_bytes!("buddy.idx");
const FIRST: i32 = 100;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Character(pub(super) usize);

fn path() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    if exe.with_extension("taskbar").exists() {
        return Ok(exe.with_extension("character"));
    }
    Ok(intervals::path()?.with_file_name("character.txt"))
}
impl Character {
    fn read(p: &Path) -> Self {
        let value = fs::read_to_string(p).unwrap_or_default();
        Self(
            ROLES
                .iter()
                .position(|r| r.0 == value.trim())
                .unwrap_or_default(),
        )
    }
    pub fn load() -> Self {
        path().map(|p| Self::read(&p)).unwrap_or_default()
    }
    fn save(self, p: &Path) -> io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension(format!("{}.character.tmp", std::process::id()));
        fs::write(&tmp, ROLES[self.0].0)?;
        fs::rename(tmp, p)
    }
    pub fn command(id: i32) -> Option<Self> {
        (FIRST..FIRST + ROLES.len() as i32)
            .contains(&id)
            .then(|| Self((id - FIRST) as usize))
    }
    pub fn persist(self) -> io::Result<()> {
        path().and_then(|p| self.save(&p))
    }
    pub unsafe fn select(self, hw: HWND) {
        STATE.with(|s| s.borrow_mut().as_mut().unwrap().character = self);
        InvalidateRect(hw, null(), 0);
        if !settings::active() && self.persist().is_err() {
            MessageBoxW(
                hw,
                w!("角色已切换，但未能保存到本地配置。"),
                w!("切换角色"),
                MB_OK,
            );
        }
    }
    fn frame(self, mode: usize, frame: usize) -> &'static [u8] {
        let start = 1024 + (self.0 * 36 + mode * 6 + frame) * PIXELS;
        &ATLAS[start..start + PIXELS]
    }
    fn color(index: u8) -> u32 {
        let at = index as usize * 4;
        u32::from_le_bytes(ATLAS[at..at + 4].try_into().unwrap())
    }
    pub fn paint(self, mode: usize, frame: usize, background: u32, out: &mut [u32; PIXELS]) {
        for (pixel, &index) in out.iter_mut().zip(self.frame(mode, frame)) {
            *pixel = if index == 0 {
                background
            } else {
                Self::color(index)
            };
        }
    }
    unsafe fn thumbnail(self, dpi: f64) -> HBITMAP {
        let w = (28. * dpi).round() as i32;
        let h = (24. * dpi).round() as i32;
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return bitmap;
        }
        let dest = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (w * h) as usize);
        let src = self.frame(0, 0);
        for y in 0..h {
            for x in 0..w {
                let index = src[(((2 * y + 1) * 24 / h) * 56 + (2 * x + 1) * 28 / w) as usize];
                dest[(y * w + x) as usize] = if index == 0 {
                    0
                } else {
                    0xff000000 | Self::color(index)
                };
            }
        }
        bitmap
    }
    pub unsafe fn submenu(self, parent: HMENU, dpi: f64) -> Thumbnails {
        let menu = CreatePopupMenu();
        let mut icons = Thumbnails(Vec::new());
        for (i, (_, name)) in ROLES.iter().enumerate() {
            if i == 6 {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            let id = FIRST as usize + i;
            // Windows highlights the bitmap instead of drawing the native tick.
            let label = if self.0 == i {
                wide(&format!("{name}\t✓"))
            } else {
                wide(name)
            };
            AppendMenuW(
                menu,
                MF_STRING | if self.0 == i { MF_CHECKED } else { 0 },
                id,
                label.as_ptr(),
            );
            let bitmap = Self(i).thumbnail(dpi);
            if !bitmap.is_null() {
                icons.0.push(bitmap);
                let info = MENUITEMINFOW {
                    cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_BITMAP,
                    hbmpItem: bitmap,
                    ..Default::default()
                };
                SetMenuItemInfoW(menu, id as u32, 0, &info);
            }
        }
        AppendMenuW(
            parent,
            MF_POPUP,
            menu as usize,
            wide(&format!("切换角色 · {}", ROLES[self.0].1)).as_ptr(),
        );
        icons
    }
}
// Win32 borrows these bitmaps for the lifetime of the popup.
pub struct Thumbnails(Vec<HBITMAP>);
impl Drop for Thumbnails {
    fn drop(&mut self) {
        for bitmap in self.0.drain(..) {
            unsafe {
                DeleteObject(bitmap);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_and_commands() {
        let p = std::env::temp_dir().join(format!("buddy-character-{}.txt", std::process::id()));
        assert_eq!(Character::read(&p), Character::default());
        for i in 0..ROLES.len() {
            let role = Character::command(FIRST + i as i32).unwrap();
            assert_eq!(role, Character(i));
            role.save(&p).unwrap();
            assert_eq!(Character::read(&p), role);
        }
        for cmd in [0, FIRST - 1, FIRST + 12] {
            assert_eq!(Character::command(cmd), None);
        }
        fs::write(&p, "unknown").unwrap();
        assert_eq!(Character::read(&p), Character::default());
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn all_characters_and_states() {
        for mode in 0..6 {
            for f in 0..6 {
                let mut seen = std::collections::HashSet::new();
                for i in 0..ROLES.len() {
                    let role = Character(i);
                    assert!(seen.insert(role.frame(mode, f)));
                    let mut a = [0; PIXELS];
                    let mut b = [0; PIXELS];
                    role.paint(mode, f, 0xff00ff, &mut a);
                    role.paint(mode, f, 0xfff9e9, &mut b);
                    assert!(a.contains(&0xff00ff));
                    assert!(a.iter().any(|&v| v != 0xff00ff));
                    for (x, y) in a.into_iter().zip(b) {
                        assert_eq!(if x == 0xff00ff { 0xfff9e9 } else { x }, y);
                    }
                }
            }
        }
    }
}
