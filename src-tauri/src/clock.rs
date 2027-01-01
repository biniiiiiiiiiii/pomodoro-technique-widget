use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Clock {
    remaining: Duration,
    minutes: u64,
    started: Option<Instant>,
}
impl Clock {
    fn duration(&self) -> u64 {
        if self.minutes == 0 {
            1500
        } else {
            self.minutes * 60
        }
    }
    pub fn configure(&mut self, minutes: u64) {
        if (1..=99).contains(&minutes) {
            let ready = self.started.is_none() && self.remaining.as_secs() == self.duration();
            self.minutes = minutes;
            if ready {
                self.remaining = Duration::from_secs(self.duration());
            }
        }
    }
    pub fn update(&mut self, cmd: &str, now: Instant) -> (u64, bool) {
        if let Some(start) = self.started {
            self.remaining = self
                .remaining
                .saturating_sub(now.saturating_duration_since(start));
            self.started = if self.remaining.is_zero() {
                None
            } else {
                Some(now)
            };
        }
        match cmd {
            "toggle" if self.started.is_some() => self.started = None,
            "toggle" => {
                if self.remaining.is_zero() {
                    self.remaining = Duration::from_secs(self.duration());
                }
                self.started = Some(now)
            }
            "reset" => {
                self.started = None;
                self.remaining = Duration::from_secs(self.duration());
            }
            _ => {}
        }
        (
            self.remaining.as_secs() + u64::from(self.remaining.subsec_nanos() > 0),
            self.started.is_some(),
        )
    }
}
#[test]
fn check_clock() {
    let mut c = Clock::default();
    let t = Instant::now();
    assert_eq!(c.update("toggle", t), (1500, true));
    assert_eq!(
        c.update("toggle", t + Duration::from_millis(3200)),
        (1497, false)
    );
    assert_eq!(
        c.update("toggle", t + Duration::from_secs(50)),
        (1497, true)
    );
    assert_eq!(c.update("read", t + Duration::from_secs(1600)), (0, false));
    assert_eq!(c.update("reset", t), (1500, false));
}
#[test]
fn configuring_minutes_preserves_current_session() {
    let t = Instant::now();
    let mut c = Clock::default();
    c.update("reset", t);
    c.configure(10);
    assert_eq!(c.update("toggle", t), (600, true));
    c.configure(15);
    assert_eq!(c.update("toggle", t + Duration::from_secs(3)), (597, false));
    c.configure(20);
    assert_eq!(c.update("read", t + Duration::from_secs(4)), (597, false));
    assert_eq!(c.update("reset", t + Duration::from_secs(5)), (1200, false));
}
