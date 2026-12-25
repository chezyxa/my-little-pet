//! Helper: quiet mode, tea timer and rest reminder. Pure logic, time is in unix seconds.

use crate::pet::Nudge;

/// How long to work in a row before the pet suggests a break, and how often to repeat.
const WORK: f64 = 50.0 * 60.0;
const AGAIN: f64 = 15.0 * 60.0;
/// This long without input counts as rest.
const REST: f64 = 5.0 * 60.0;
/// The microphone must run for a while to count as a call, and stay silent for the call to end.
const CALL_ON: u32 = 3;
const CALL_OFF: u32 = 20;
/// How long to wait for the pet to be free to react.
const PATIENCE: f64 = 40.0;

#[derive(Default)]
pub struct Aide {
    /// Quiet until this time; 0 means no.
    pub quiet_until: i64,
    /// When the tea is ready; 0 means no timer.
    pub tea_at: i64,
    /// The tea is ready, but the pet has not brought it yet.
    pub ready: bool,
    pub auto_quiet: bool,
    pub remind: bool,
    call: bool,
    mic_for: u32,
    worked: f64,
    queue: Vec<(Nudge, f64)>,
    trash: Option<u32>,
    grumbled: f64,
    phones: Option<bool>,
}

/// What the system shows once a second.
#[derive(Clone, Copy, Default)]
pub struct Signs {
    pub idle: f64,
    pub mic: bool,
    pub phones: Option<bool>,
    pub trash: Option<u32>,
}

impl Aide {
    pub fn new(quiet_until: i64, tea_at: i64) -> Aide {
        Aide { quiet_until, tea_at, ..Default::default() }
    }

    pub fn quiet(&self, now: i64) -> bool {
        now < self.quiet_until || self.auto_quiet && self.call
    }

    pub fn on_call(&self) -> bool {
        self.auto_quiet && self.call
    }

    /// Once a second. `clock` is the steady program time, `now` is wall time.
    pub fn second(&mut self, clock: f64, now: i64, s: Signs) {
        if self.tea_at != 0 && now >= self.tea_at {
            self.tea_at = 0;
            self.ready = true;
        }
        if self.quiet_until != 0 && now >= self.quiet_until {
            self.quiet_until = 0;
        }

        if s.mic == self.call {
            self.mic_for = 0;
        } else {
            self.mic_for += 1;
            if self.mic_for >= if self.call { CALL_OFF } else { CALL_ON } {
                (self.call, self.mic_for) = (s.mic, 0);
            }
        }

        if s.idle >= REST {
            self.worked = 0.0;
        } else {
            self.worked += 1.0;
        }
        if self.worked >= WORK {
            self.worked = WORK - AGAIN;
            if self.remind {
                self.add(Nudge::Stretch, clock);
            }
        }

        // The first poll is not an event.
        if self.phones == Some(false) && s.phones == Some(true) {
            self.add(Nudge::Phones, clock);
        }
        self.phones = s.phones.or(self.phones);
        if let (Some(a), Some(b)) = (self.trash, s.trash) {
            if b > a && clock >= self.grumbled {
                self.grumbled = clock + 300.0;
                self.add(Nudge::Grumble, clock);
            } else if b == 0 && a > 0 {
                self.add(Nudge::Clean, clock);
            }
        }
        self.trash = s.trash.or(self.trash);
        self.queue.retain(|q| clock < q.1);
        if self.quiet(now) {
            self.queue.clear();
        }
    }

    pub fn add(&mut self, n: Nudge, clock: f64) {
        if self.queue.iter().all(|q| q.0 != n) {
            self.queue.push((n, clock + PATIENCE));
        }
    }

    /// Hand over the first reaction if the pet is ready to play it.
    pub fn deliver(&mut self, mut play: impl FnMut(Nudge) -> bool) {
        if self.queue.first().is_some_and(|q| play(q.0)) {
            self.queue.remove(0);
        }
    }

    /// Minutes left on the timer, rounded up.
    pub fn minutes(&self, now: i64) -> Option<i64> {
        (self.tea_at != 0).then(|| (((self.tea_at - now).max(0) + 59) / 60).max(1))
    }
}

/// The nearest moment when local time becomes `hour`:00.
pub fn next_hour(now: i64, hour: i32) -> i64 {
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&(now as libc::time_t), &mut tm);
        if tm.tm_hour >= hour {
            tm.tm_mday += 1;
        }
        (tm.tm_hour, tm.tm_min, tm.tm_sec, tm.tm_isdst) = (hour, 0, 0, -1);
        libc::mktime(&mut tm) as i64
    }
}

/// "14:05" in local time.
pub fn hhmm(t: i64) -> String {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&(t as libc::time_t), &mut tm) };
    format!("{}:{:02}", tm.tm_hour, tm.tm_min)
}

/// "2026-12-25 14.05" in local time, good for a folder name.
pub fn stamp(t: i64) -> String {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&(t as libc::time_t), &mut tm) };
    format!("{}-{:02}-{:02} {:02}.{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min)
}

/// Sign text: one line, no control characters, at most 120 characters.
pub fn tidy(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_800_000_000;

    fn queued(a: &mut Aide) -> Vec<Nudge> {
        let mut v = vec![];
        for _ in 0..5 {
            a.deliver(|n| {
                v.push(n);
                true
            });
        }
        v
    }

    #[test]
    fn tea_rings_once_even_after_sleep() {
        let mut a = Aide { tea_at: T + 300, ..Default::default() };
        assert_eq!(a.minutes(T), Some(5));
        assert_eq!(a.minutes(T + 299), Some(1));
        a.second(0.0, T + 299, Signs::default());
        assert!(!a.ready);
        // The Mac slept for half an hour.
        a.second(1.0, T + 2100, Signs::default());
        assert!(a.ready && a.minutes(T + 2100).is_none());
        a.ready = false;
        a.second(2.0, T + 2101, Signs::default());
        assert!(!a.ready);
    }

    #[test]
    fn call_needs_steady_microphone_and_can_be_disabled() {
        let mut a = Aide { auto_quiet: true, ..Default::default() };
        let on = Signs { mic: true, ..Default::default() };
        a.second(0.0, T, on);
        a.second(1.0, T, Signs::default());
        a.second(2.0, T, on);
        a.second(3.0, T, on);
        assert!(!a.quiet(T));
        a.second(4.0, T, on);
        assert!(a.quiet(T));
        for i in 0..19 {
            a.second(5.0 + i as f64, T, Signs::default());
        }
        assert!(a.quiet(T));
        a.second(30.0, T, Signs::default());
        assert!(!a.quiet(T));
        a.call = true;
        a.auto_quiet = false;
        assert!(!a.quiet(T));
    }

    #[test]
    fn quiet_expires_and_swallows_reactions() {
        let mut a = Aide { quiet_until: T + 2, ..Default::default() };
        a.add(Nudge::Parcel, 0.0);
        a.second(0.0, T, Signs::default());
        assert!(a.quiet(T) && queued(&mut a).is_empty());
        a.second(2.0, T + 2, Signs::default());
        assert!(!a.quiet(T + 2) && a.quiet_until == 0);
    }

    #[test]
    fn rest_is_offered_after_long_work_only() {
        let mut a = Aide { remind: true, ..Default::default() };
        let mut n = 0;
        for i in 0..(80 * 60) {
            a.second(i as f64, T, Signs::default());
            n += queued(&mut a).len();
        }
        assert_eq!(n, 3, "at minutes 50, 65 and 80");
        a.second(0.0, T, Signs { idle: 400.0, ..Default::default() });
        for i in 0..(49 * 60) {
            a.second(i as f64, T, Signs::default());
        }
        assert!(queued(&mut a).is_empty());
    }

    #[test]
    fn mac_events_fire_on_change_not_on_start() {
        let mut a = Aide::default();
        let s = |phones, trash| Signs { phones: Some(phones), trash: Some(trash), ..Default::default() };
        a.second(0.0, T, s(true, 5));
        assert!(queued(&mut a).is_empty());
        a.second(1.0, T, s(false, 5));
        a.second(2.0, T, s(true, 6));
        assert_eq!(queued(&mut a), [Nudge::Phones, Nudge::Grumble]);
        a.second(3.0, T, s(true, 7));
        assert!(queued(&mut a).is_empty(), "does not grumble twice in a row");
        a.second(4.0, T, s(true, 0));
        assert_eq!(queued(&mut a), [Nudge::Clean]);
        // A failed poll does not look like an event.
        a.second(5.0, T, Signs::default());
        a.second(6.0, T, s(true, 0));
        assert!(queued(&mut a).is_empty());
    }

    #[test]
    fn stale_reaction_is_dropped() {
        let mut a = Aide::default();
        a.add(Nudge::Parcel, 0.0);
        a.deliver(|_| false);
        a.second(PATIENCE + 1.0, T, Signs::default());
        assert!(queued(&mut a).is_empty());
    }

    #[test]
    fn local_hours() {
        for h in [8, 19] {
            let t = next_hour(T, h);
            assert!(t > T && t - T <= 25 * 3600 && hhmm(t) == format!("{h}:00"));
        }
    }

    #[test]
    fn sign_text_is_one_short_line() {
        assert_eq!(tidy("  buy\nbread\t and=tea "), "buy bread and=tea");
        assert_eq!(tidy(&"é".repeat(500)).chars().count(), 120);
    }
}
