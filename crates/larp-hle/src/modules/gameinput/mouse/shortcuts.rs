//! One physical input drives a set of virtual pad controls. Timed presses
//! are rising-edge triggered. No timers, worker threads or per-poll file IO.
use super::*;

struct Mapping {
    vk: u8,
    pad: PadState,
    duration_ms: u64,
    down: bool,
    until: Option<Instant>,
}

fn parse(line: &str) -> Option<Mapping> {
    let (source, value) = line.trim_start_matches('\u{feff}').split_once('=')?;
    let vk = parse_vk(source.trim())?;
    if vk == 0 || matches!(vk, 0x74..=0x79) {
        return None;
    }
    let (duration, chord) = value.trim().split_once(':')?;
    let duration_ms = duration.parse().ok()?;
    if !matches!(duration_ms, 0 | 90 | 500 | 1000 | 2000 | 3000) {
        return None;
    }
    // A remapped preset key must no longer invoke its underlying controls.ini action.
    let mut pad = PadState::default();
    for target in chord.split('+') {
        match target.trim() {
            "NONE" if chord == "NONE" && duration_ms == 0 => (),
            "A" => pad.buttons |= A,
            "B" => pad.buttons |= B,
            "X" => pad.buttons |= X,
            "Y" => pad.buttons |= Y,
            "LB" => pad.buttons |= LEFT_SHOULDER,
            "RB" => pad.buttons |= RIGHT_SHOULDER,
            "LT" => pad.left_trigger = 1.0,
            "RT" => pad.right_trigger = 1.0,
            "LS" => pad.buttons |= LEFT_STICK,
            "RS" => pad.buttons |= RIGHT_STICK,
            "UP" => pad.buttons |= UP,
            "DOWN" => pad.buttons |= DOWN,
            "LEFT" => pad.buttons |= LEFT,
            "RIGHT" => pad.buttons |= RIGHT,
            "VIEW" => pad.buttons |= VIEW,
            "MENU" => pad.buttons |= MENU,
            "LS_UP" => pad.left_y += 1.0,
            "LS_DOWN" => pad.left_y -= 1.0,
            "LS_LEFT" => pad.left_x -= 1.0,
            "LS_RIGHT" => pad.left_x += 1.0,
            "RS_UP" => pad.right_y += 1.0,
            "RS_DOWN" => pad.right_y -= 1.0,
            "RS_LEFT" => pad.right_x -= 1.0,
            "RS_RIGHT" => pad.right_x += 1.0,
            _ => return None,
        }
    }
    Some(Mapping {
        vk,
        pad,
        duration_ms,
        down: false,
        until: None,
    })
}

fn mouse_bit(vk: u8) -> u32 {
    match vk {
        1 => MB_LEFT,
        2 => MB_RIGHT,
        4 => MB_MIDDLE,
        5 => MB_X1,
        6 => MB_X2,
        _ => 0,
    }
}

pub(super) fn merge(mut base: PadState, extra: PadState) -> PadState {
    base.buttons |= extra.buttons;
    base.left_trigger = base.left_trigger.max(extra.left_trigger);
    base.right_trigger = base.right_trigger.max(extra.right_trigger);
    base.left_x = (base.left_x + extra.left_x).clamp(-1.0, 1.0);
    base.left_y = (base.left_y + extra.left_y).clamp(-1.0, 1.0);
    base.right_x = (base.right_x + extra.right_x).clamp(-1.0, 1.0);
    base.right_y = (base.right_y + extra.right_y).clamp(-1.0, 1.0);
    base
}

#[derive(Default)]
struct Mappings {
    items: Vec<Mapping>,
    mouse: u32,
}

impl Mappings {
    fn load(text: &str) -> Self {
        let mut result = Self::default();
        for m in text.lines().filter_map(parse) {
            if result.items.iter().any(|other| vk_matches(other.vk, m.vk)) {
                continue;
            }
            result.mouse |= mouse_bit(m.vk);
            result.items.push(m);
        }
        result
    }

    fn poll<'a>(
        &mut self,
        keys: &'a [KeyState],
        mb: u32,
        now: Instant,
        filtered: &'a mut [KeyState; 256],
    ) -> (&'a [KeyState], u32, PadState) {
        let mut pad = PadState::default();
        let mut filter = false;
        for m in &mut self.items {
            let down = bound_vk_held(keys, mb, m.vk);
            filter |= down && mouse_bit(m.vk) == 0;
            if down && !m.down && m.duration_ms > 0 {
                m.until = Some(now + Duration::from_millis(m.duration_ms));
            }
            m.down = down;
            if (m.duration_ms == 0 && down) || m.until.is_some_and(|until| now < until) {
                pad = merge(pad, m.pad);
            }
        }
        let keys = if filter {
            let mut n = 0;
            for k in keys.iter().take(256) {
                if !self.items.iter().any(|m| vk_matches(m.vk, k.virtual_key)) {
                    filtered[n] = *k;
                    n += 1;
                }
            }
            &filtered[..n]
        } else {
            keys
        };
        (keys, mb & !self.mouse, pad)
    }

    fn clear(&mut self) {
        for m in &mut self.items {
            m.down = false;
            m.until = None;
        }
    }
}

use crate::vehicle::Seat;
struct Profiles {
    sets: [Mappings; 5],
    active: usize,
}

impl Profiles {
    fn load(text: &str) -> Self {
        let mut lines: [String; 5] = Default::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let (name, binding) = line.trim().split_once('.').unwrap_or(("foot", line));
            if let Some(i) = ["foot", "vehicle", "boat", "aircraft", "passenger"]
                .iter()
                .position(|&n| n == name)
            {
                lines[i].push_str(binding);
                lines[i].push('\n');
            }
        }
        Self {
            sets: lines.map(|s| Mappings::load(&s)),
            active: 0,
        }
    }
    fn clear(&mut self) {
        self.sets[self.active].clear();
    }
    fn current(&mut self, seat: Seat) -> &mut Mappings {
        let i = match seat {
            Seat::None => 0,
            Seat::Driver => 1,
            Seat::BoatDriver => 2,
            Seat::AircraftPilot => 3,
            Seat::Passenger => 4,
        };
        if self.active != i {
            self.clear();
            self.active = i;
        }
        &mut self.sets[i]
    }
}
#[test]
fn profiles_isolate_keys_and_drop_timers() {
    let mut p = Profiles::load(
        "foot.0x47=500:A\nvehicle.0x47=90:B\nboat.0x05=0:X\naircraft.0x47=2000:Y\npassenger.0x47=1000:LB\nunknown.0x41=0:A",
    );
    p.current(Seat::None).items[0].until = Some(Instant::now());
    assert_eq!(p.current(Seat::Driver).items[0].duration_ms, 90);
    assert_eq!(p.current(Seat::BoatDriver).items[0].vk, 5);
    assert_eq!(p.current(Seat::AircraftPilot).items[0].duration_ms, 2000);
    assert_eq!(p.current(Seat::Passenger).items[0].duration_ms, 1000);
    assert!(p.current(Seat::None).items[0].until.is_none());
    assert_eq!(p.sets[0].items.len(), 1);
}

static MAPPINGS: OnceLock<Option<Mutex<Profiles>>> = OnceLock::new();

pub(super) fn cancel() {
    if let Some(Some(store)) = MAPPINGS.get() {
        store.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

pub(super) fn poll<'a>(
    seat: Seat,
    keys: &'a [KeyState],
    mb: u32,
    now: Instant,
    filtered: &'a mut [KeyState; 256],
    enabled: bool,
) -> (&'a [KeyState], u32, PadState) {
    let store = MAPPINGS.get_or_init(|| {
        let file = default_controls_save_path().with_file_name("controller-bindings.ini");
        let text = std::fs::read_to_string(file).ok()?;
        let mappings = Profiles::load(&text);
        mappings
            .sets
            .iter()
            .any(|m| !m.items.is_empty())
            .then(|| Mutex::new(mappings))
    });
    let Some(store) = store else {
        return (keys, mb, PadState::default());
    };
    let mut mappings = store.lock().unwrap_or_else(|e| e.into_inner());
    if !enabled {
        mappings.clear();
        return (keys, mb, PadState::default());
    }
    mappings.current(seat).poll(keys, mb, now, filtered)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tap_and_hold_fire_once_and_mouse_claims_replace_defaults() {
        let mut m = Mappings::load("0x05=500:LB+RT+LS_LEFT\nG=90:A+B");
        let mut buf = [KeyState::default(); 256];
        let now = Instant::now();
        let keys = [
            KeyState {
                virtual_key: b'G',
                ..Default::default()
            },
            KeyState {
                virtual_key: b'W',
                ..Default::default()
            },
        ];
        let (left, mb, p) = m.poll(&keys, MB_X1 | MB_RIGHT, now, &mut buf);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].virtual_key, b'W');
        assert_eq!(mb, MB_RIGHT);
        assert_eq!(p.buttons, LEFT_SHOULDER | A | B);
        assert_eq!((p.right_trigger, p.left_x), (1.0, -1.0));
        assert_eq!(
            m.poll(&keys, 0, now + Duration::from_millis(100), &mut buf)
                .2
                .buttons,
            LEFT_SHOULDER
        );
        assert_eq!(
            m.poll(&keys, 0, now + Duration::from_millis(550), &mut buf)
                .2,
            PadState::default()
        );
    }
    #[test]
    fn retired_preset_inputs_do_not_leak_into_the_base_controls() {
        let mut m = Mappings::load("0x20=0:NONE\n0x01=0:NONE\n0x4A=0:A");
        let mut buf = [KeyState::default(); 256];
        let keys = [KeyState {
            virtual_key: 32,
            ..Default::default()
        }];
        let (left, mb, pad) = m.poll(&keys, MB_LEFT, Instant::now(), &mut buf);
        assert!(left.is_empty());
        assert_eq!((mb, pad), (0, PadState::default()));
    }

    #[test]
    fn shared_buttons_release_independently_and_cancel_clears_timers() {
        let mut m = Mappings::load("MOUSE1=0:LB+A\nMOUSE2=1000:LB+B\nF10=0:A\nQ=90:BAD");
        assert_eq!(m.items.len(), 2);
        let mut buf = [KeyState::default(); 256];
        let now = Instant::now();
        assert_eq!(
            m.poll(&[], MB_LEFT | MB_RIGHT, now, &mut buf).2.buttons,
            LEFT_SHOULDER | A | B
        );
        assert_eq!(m.poll(&[], 0, now, &mut buf).2.buttons, LEFT_SHOULDER | B);
        m.clear();
        assert_eq!(m.poll(&[], 0, now, &mut buf).2, PadState::default());
    }
}
// Run alone in a fresh process with the launcher's Smoke.ps1 integration.ini
// as controller-bindings.ini beside a copy of the classic controls.ini.
#[cfg(test)]
#[test]
#[ignore = "requires the launcher smoke fixture and exclusive input state"]
fn launcher_to_gamepad() {
    use super::super::{fallback, maps_keys, with_keys};
    assert!(mnk_enabled() && maps_keys());
    let press = |vk| {
        let keys = [KeyState {
            virtual_key: vk,
            ..Default::default()
        }];
        with_keys(PadState::default(), &fallback(&keys))
    };
    // Classic preset key names do not describe the default in-game actions.
    for (key, button) in [
        (0x20, A),
        (0x10, LEFT_STICK),
        (0x11, B),
        (b'F', Y),
        (b'Q', RIGHT_SHOULDER),
    ] {
        assert_eq!(press(key).buttons, button, "classic key {key}");
        fallback(&[]);
    }
    assert_eq!(press(b'B').buttons, VIEW);
    assert_eq!(fallback(&[]).buttons, 0);
    CAPTURED.store(true, Ordering::Relaxed);
    MOUSE_CLICK_LATCH.store(MB_X2, Ordering::Relaxed);
    assert_eq!(fallback(&[]).buttons, X);
    CAPTURED.store(false, Ordering::Relaxed);
    assert_eq!(press(b'G').buttons, A | B);
    std::thread::sleep(Duration::from_millis(125));
    assert_eq!(fallback(&[]).buttons, 0);
    assert_eq!(press(b'H').buttons, A | B);
    std::thread::sleep(Duration::from_millis(125));
    assert_eq!(fallback(&[]).buttons, A | B);
    cancel();
    assert_eq!(fallback(&[]).buttons, 0);
    let mut buf = [KeyState::default(); 256];
    let boat = poll(Seat::BoatDriver, &[], MB_X1, Instant::now(), &mut buf, true).2;
    assert_eq!((boat.buttons, boat.right_trigger), (LEFT_SHOULDER, 1.0));
    let keys = [KeyState {
        virtual_key: b'G',
        ..Default::default()
    }];
    let car = poll(Seat::Driver, &keys, 0, Instant::now(), &mut buf, true).2;
    assert_eq!((car.buttons, car.left_y), (0, 1.0));
}

#[test]
fn pc_preset_translates_actions_by_seat() {
    let source = include_str!("../../../../../../tools/launcher/pc-defaults.ini");
    let mut preset = Profiles::load(source);
    let mut scratch = [KeyState::default(); 256];
    let mut output = |seat: Seat, virtual_key: u8| {
        let keys = [KeyState {
            virtual_key,
            ..Default::default()
        }];
        let (remaining, _, pad) = preset
            .current(seat)
            .poll(&keys, 0, Instant::now(), &mut scratch);
        assert!(remaining.is_empty(), "unmapped {seat:?} {virtual_key}");
        pad
    };
    for (seat, key, button) in [
        (Seat::None, 32, A),
        (Seat::None, 16, LEFT_STICK),
        (Seat::None, 17, B),
        (Seat::None, b'F', Y),
        (Seat::None, b'Q', RIGHT_SHOULDER),
        (Seat::Driver, 32, A),
        (Seat::Driver, b'H', B),
        (Seat::Driver, b'G', LEFT_STICK),
        (Seat::Passenger, b'F', Y),
        (Seat::AircraftPilot, b'A', X),
        (Seat::AircraftPilot, b'D', B),
        (Seat::AircraftPilot, b'G', LEFT_STICK),
    ] {
        assert_eq!(output(seat, key).buttons, button);
    }
    for seat in [Seat::Driver, Seat::BoatDriver, Seat::AircraftPilot] {
        assert_eq!(output(seat, b'W').right_trigger, 1.0);
        assert_eq!(output(seat, b'S').left_trigger, 1.0);
    }
    assert_eq!(output(Seat::Driver, b'A').left_x, -1.0);
    assert_eq!(output(Seat::BoatDriver, b'D').left_x, 1.0);
    assert_eq!(output(Seat::AircraftPilot, 0x68).left_y, 1.0);
    assert_eq!(output(Seat::AircraftPilot, 0x65).left_y, -1.0);
    assert_eq!(output(Seat::AircraftPilot, 0x64).left_x, -1.0);
    assert_eq!(output(Seat::AircraftPilot, 0x66).left_x, 1.0);
    let mut scratch = [KeyState::default(); 256];
    let walking = [KeyState {
        virtual_key: b'W',
        ..Default::default()
    }];
    let (keys, _, _) = preset
        .current(Seat::None)
        .poll(&walking, 0, Instant::now(), &mut scratch);
    assert_eq!(keys.len(), 1, "preserve native walking speed");
}
