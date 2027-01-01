use super::*;
use std::io;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Look {
    character: Character,
    style: Style,
    zoom: i32,
    side: Side,
}
impl Look {
    pub fn current(a: &Widget) -> Self {
        Self {
            character: a.character,
            style: a.style,
            zoom: a.zoom.percent,
            side: a.toolbar.side,
        }
    }
    fn persist(self, old: Self) -> io::Result<()> {
        if self.character != old.character {
            self.character.persist()?;
        }
        if self.style != old.style {
            self.style.persist()?;
        }
        if self.zoom != old.zoom {
            zoom::persist(self.zoom)?;
        }
        if self.side != old.side {
            self.side.persist()?;
        }
        Ok(())
    }
}
pub struct Session {
    pub child: Child,
    pub original: Look,
    pub center: (i32, i32),
    pub saved: bool,
}
pub unsafe fn open(hw: HWND) {
    // Finish a pending wheel gesture before taking the preview snapshot.
    zoom::commit(hw);
    poll(hw);
    STATE.with(|s| s.borrow_mut().as_mut().unwrap().open(hw));
}
pub fn active() -> bool {
    STATE.with(|s| s.borrow().as_ref().unwrap().settings.is_some())
}
pub unsafe fn center(hw: HWND) -> (i32, i32) {
    let mut rect = RECT::default();
    GetWindowRect(hw, &mut rect);
    (
        rect.left + (rect.right - rect.left) / 2,
        rect.top + (rect.bottom - rect.top) / 2,
    )
}
unsafe fn restore(hw: HWND, look: Look, center: (i32, i32)) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let a = st.as_mut().unwrap();
        a.character = look.character;
        a.toolbar.side = look.side;
    });
    style::switch(hw, look.style);
    zoom::apply(hw, look.zoom, false);
    zoom::commit(hw);
    let g = STATE.with(|s| s.borrow().as_ref().unwrap().layout());
    let (x, y) = position::origin(center, g);
    SetWindowPos(
        hw,
        null_mut(),
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
}
pub unsafe fn poll(hw: HWND) {
    let closed = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let session = st.as_mut()?.settings.as_mut()?;
        session
            .child
            .try_wait()
            .ok()
            .flatten()
            .map(|_| (session.original, session.center, session.saved))
    });
    if let Some((look, center, saved)) = closed {
        if !saved {
            restore(hw, look, center);
        } else {
            zoom::commit(hw);
        }
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            let a = st.as_mut().unwrap();
            a.settings = None;
            let prefs = intervals::load();
            a.reminders = prefs.reminders;
            if a.config != prefs.durations {
                a.config = prefs.durations;
                if a.ready {
                    a.clock.configure(a.config[0]);
                }
            }
        });
    }
}
pub unsafe fn message(hw: HWND, pid: usize, code: u32) -> isize {
    let Some((original, look)) = STATE.with(|s| {
        let st = s.try_borrow().ok()?;
        let a = st.as_ref()?;
        let session = a.settings.as_ref()?;
        (session.child.id() as usize == pid && !session.saved)
            .then(|| (session.original, Look::current(a)))
    }) else {
        return 0;
    };
    if let Some((durations, reminders)) = bridge::unpack(code) {
        if look
            .persist(original)
            .and_then(|_| {
                intervals::save(intervals::Preferences {
                    durations,
                    reminders,
                })
            })
            .is_err()
        {
            let _ = original.persist(look);
            return 0;
        }
        STATE.with(|s| {
            s.borrow_mut()
                .as_mut()
                .unwrap()
                .settings
                .as_mut()
                .unwrap()
                .saved = true
        });
        if original.zoom != look.zoom || original.style != look.style {
            position::adjust(hw, true);
        }
        return 1;
    }
    let v = (code & 0xffff) as usize;
    match (code >> 16, v) {
        (0, 0) => {}
        (1, 0..=11) => Character(v).select(hw),
        (2, 0..=2) => style::switch(hw, Style::ALL[v]),
        (3, 50..=300) => zoom::apply(hw, v as i32, false),
        (4, 0..=1) => [Side::Below, Side::Above][v].select(hw),
        _ => return 0,
    }
    STATE.with(|s| {
        let st = s.borrow();
        let a = st.as_ref().unwrap();
        bridge::status([
            a.character.0 as u64,
            a.style as u64,
            a.zoom.percent as u64,
            (a.toolbar.side == Side::Above) as u64,
            a.view.0,
            a.mode() as u64,
        ]) as isize
    })
}
