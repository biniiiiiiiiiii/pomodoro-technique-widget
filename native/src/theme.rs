use super::*;
pub struct Theme {
    pub ink: u32,
    pub paper: u32,
    pub soft: u32,
    pub accent: u32,
    pub label: u32,
    pub light: u32,
}
impl Character {
    pub fn theme(self) -> Theme {
        let data: &[u8; 12 * 18] = include_bytes!("colors.rgb");
        let rgb = |i: usize| {
            let off = self.0 * 18 + i * 3;
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], 0])
        };
        Theme {
            ink: rgb(0),
            paper: rgb(1),
            soft: rgb(2),
            accent: rgb(3),
            label: rgb(4),
            light: rgb(5),
        }
    }
}
impl Theme {
    pub fn dib_paper(&self) -> u32 {
        self.paper.swap_bytes() >> 8
    }
    pub unsafe fn menu(&self, menu: HMENU) -> HBRUSH {
        let brush = CreateSolidBrush(self.paper);
        let info = MENUINFO {
            cbSize: std::mem::size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_APPLYTOSUBMENUS,
            hbrBack: brush,
            ..Default::default()
        };
        SetMenuInfo(menu, &info);
        brush
    }
}
#[test]
fn palettes_are_distinct_and_match_the_capsule_background() {
    let mut colors = std::collections::HashSet::new();
    for i in 0..12 {
        let theme = Character(i).theme();
        assert!(colors.insert(theme.paper));
        assert_ne!(theme.ink, theme.paper);
        let mut frame = [0; 56 * 48];
        Character(i).paint(0, 0, theme.dib_paper(), &mut frame);
        let rgb = frame[0].to_le_bytes();
        assert_eq!(u32::from_le_bytes([rgb[2], rgb[1], rgb[0], 0]), theme.paper);
    }
}
