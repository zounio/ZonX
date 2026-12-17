//! How the performance panels look, from the settings menu (live) or the
//! start (`LARP_PANEL_*`, set by `larp run` from the menu's file): the corner
//! the small and medium panels sit in, how dark the shade behind the panels
//! is, and which of their parts show.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

/// A part of the panels that can be hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The frame time and the 1 % low after the rate (small).
    SmallDetail = 0,
}

/// Each part's start variable and key in the menu's file.
pub const PARTS: [(Part, &str); 1] = [(Part::SmallDetail, "panel_small_detail")];

const UNREAD: u32 = u32::MAX;
/// The hidden parts, a bit each ([`UNREAD`] until the start was read).
static HIDDEN: AtomicU32 = AtomicU32::new(UNREAD);
/// The corner: bit 0 the right side, bit 1 the bottom (`u8::MAX` unread).
static CORNER: AtomicU8 = AtomicU8::new(u8::MAX);
/// The shade's strength in percent (`u8::MAX` unread).
static OPACITY: AtomicU8 = AtomicU8::new(u8::MAX);
/// The background's colour, an index into [`COLOURS`] (`u8::MAX` unread).
static COLOUR: AtomicU8 = AtomicU8::new(u8::MAX);

/// The background's colours by their keys in the menu's file, black first (the default); each at
/// its corners (top left, top right, bottom left, bottom right): a little lighter at the top right.
pub const COLOURS: [(&str, [[f32; 3]; 4]); 10] = [
    (
        "black",
        [
            [16., 14., 25.],
            [22., 14., 29.],
            [13., 10., 23.],
            [13., 10., 23.],
        ],
    ),
    (
        "plum",
        [
            [90.0, 46.0, 99.0],
            [146.0, 77.0, 138.0],
            [69.0, 36.0, 86.0],
            [91.0, 37.0, 101.0],
        ],
    ),
    (
        "graphite",
        [
            [38.0, 40.0, 44.0],
            [62.0, 65.0, 70.0],
            [30.0, 32.0, 35.0],
            [44.0, 46.0, 50.0],
        ],
    ),
    (
        "navy",
        [
            [14.0, 24.0, 58.0],
            [32.0, 52.0, 104.0],
            [10.0, 18.0, 44.0],
            [18.0, 30.0, 70.0],
        ],
    ),
    (
        "petrol",
        [
            [8.0, 50.0, 60.0],
            [18.0, 88.0, 100.0],
            [6.0, 38.0, 46.0],
            [10.0, 58.0, 68.0],
        ],
    ),
    (
        "forest",
        [
            [16.0, 52.0, 30.0],
            [34.0, 90.0, 52.0],
            [12.0, 40.0, 22.0],
            [20.0, 58.0, 34.0],
        ],
    ),
    (
        "wine",
        [
            [76.0, 14.0, 30.0],
            [124.0, 30.0, 52.0],
            [58.0, 10.0, 22.0],
            [86.0, 18.0, 34.0],
        ],
    ),
    (
        "violet",
        [
            [52.0, 26.0, 96.0],
            [90.0, 52.0, 150.0],
            [40.0, 18.0, 76.0],
            [60.0, 30.0, 106.0],
        ],
    ),
    (
        "brown",
        [
            [64.0, 40.0, 22.0],
            [104.0, 70.0, 42.0],
            [50.0, 30.0, 16.0],
            [72.0, 46.0, 26.0],
        ],
    ),
    (
        "midnight",
        [
            [10.0, 12.0, 30.0],
            [26.0, 30.0, 64.0],
            [6.0, 8.0, 22.0],
            [14.0, 16.0, 38.0],
        ],
    ),
];

/// The background's colour at its corners.
pub fn background() -> [[f32; 3]; 4] {
    let mut i = COLOUR.load(Ordering::Relaxed);
    if i == u8::MAX {
        let wanted = var("panel_color").unwrap_or_default();
        i = COLOURS
            .iter()
            .position(|c| c.0 == wanted.trim())
            .unwrap_or(0) as u8;
        COLOUR.store(i, Ordering::Relaxed);
    }
    COLOURS[usize::from(i).min(COLOURS.len() - 1)].1
}

fn var(key: &str) -> Option<String> {
    std::env::var(format!("LARP_{}", key.to_ascii_uppercase()))
        .ok()
        .filter(|v| !v.trim().is_empty())
}

fn corner_of(value: &str) -> u8 {
    match value.trim() {
        "top-right" | "right" => 1,
        "bottom-left" => 2,
        "bottom-right" => 3,
        _ => 0,
    }
}

fn opacity_of(value: &str) -> u8 {
    value.trim().parse::<u32>().map_or(50, |p| p.min(100) as u8)
}

fn off(value: &str) -> bool {
    matches!(value.trim(), "0" | "off" | "false")
}

fn hidden() -> u32 {
    let h = HIDDEN.load(Ordering::Acquire);
    if h != UNREAD {
        return h;
    }
    let read = PARTS.iter().fold(0, |acc, (part, key)| match var(key) {
        Some(v) if off(&v) => acc | 1 << *part as u32,
        _ => acc,
    });
    let _ = HIDDEN.compare_exchange(UNREAD, read, Ordering::AcqRel, Ordering::Acquire);
    HIDDEN.load(Ordering::Acquire)
}

/// Whether `part` shows.
pub fn shows(part: Part) -> bool {
    hidden() & 1 << part as u32 == 0
}

/// The corner: whether it is on the right, and whether at the bottom.
pub fn sides() -> (bool, bool) {
    let mut c = CORNER.load(Ordering::Relaxed);
    if c == u8::MAX {
        c = corner_of(&var("panel_corner").unwrap_or_default());
        CORNER.store(c, Ordering::Relaxed);
    }
    (c & 1 != 0, c & 2 != 0)
}

/// The shade's strength behind the panels, 0 to 1.
pub fn opacity() -> f32 {
    let mut p = OPACITY.load(Ordering::Relaxed);
    if p == u8::MAX {
        p = var("panel_opacity").map_or(50, |v| opacity_of(&v));
        OPACITY.store(p, Ordering::Relaxed);
    }
    f32::from(p) / 100.0
}

/// The panels' size and their letters' size, in percent (`u8::MAX` unread).
static SCALE: AtomicU8 = AtomicU8::new(u8::MAX);

fn percent(at: &AtomicU8, key: &str) -> f32 {
    let mut p = at.load(Ordering::Relaxed);
    if p == u8::MAX {
        p = var(key)
            .and_then(|v| v.trim().parse::<u32>().ok())
            .map_or(100, |v| v.clamp(50, 200) as u8);
        at.store(p, Ordering::Relaxed);
    }
    f32::from(p) / 100.0
}

/// How much larger (or smaller) the panels are drawn than their own size.
pub fn scale() -> f32 {
    percent(&SCALE, "panel_scale")
}

/// Sets an option of the panels by its key in the menu's file, at once.
/// False if the key is not one of theirs.
pub fn set(key: &str, value: &str) -> bool {
    match key {
        "panel_corner" => CORNER.store(corner_of(value), Ordering::Relaxed),
        "panel_opacity" => OPACITY.store(opacity_of(value), Ordering::Relaxed),
        "panel_scale" => SCALE.store(
            value
                .trim()
                .parse::<u32>()
                .map_or(100, |v| v.clamp(50, 200)) as u8,
            Ordering::Relaxed,
        ),
        "panel_color" => COLOUR.store(
            COLOURS
                .iter()
                .position(|c| c.0 == value.trim())
                .unwrap_or(0) as u8,
            Ordering::Relaxed,
        ),
        _ => {
            let Some(&(part, _)) = PARTS.iter().find(|(_, k)| *k == key) else {
                return false;
            };
            let bit = 1 << part as u32;
            let now = hidden();
            let _ = HIDDEN.compare_exchange(
                now,
                if off(value) { now | bit } else { now & !bit },
                Ordering::AcqRel,
                Ordering::Acquire,
            );
        }
    }
    true
}

/// The HUD is composited over cinematic bars. Keep equal margins on both axes.
pub(super) fn edge_margin(height: u32) -> u32 {
    (height / 108).max(1)
}

/// Where a box `(w, h)` goes in an output `(width, height)`: in the corner,
/// `margin` from its edges (at the edge where it does not fit).
pub(crate) fn place((w, h): (u32, u32), (width, height): (u32, u32), margin: u32) -> (u32, u32) {
    let (right, bottom) = sides();
    let (room_x, room_y) = (width.saturating_sub(w), height.saturating_sub(h));
    let x = if right {
        room_x.saturating_sub(margin)
    } else {
        margin.min(room_x)
    };
    let y = if bottom {
        room_y.saturating_sub(margin)
    } else {
        margin.min(room_y)
    };
    (x, y)
}

/// Per-launch choices. Resolve once, away from the per-frame sampler.
pub(super) struct Graph {
    pub frames: usize,
    pub target: u32,
    pub bars: bool,
    pub visible: bool,
    pub threshold: f32,
    pub ink: [u8; 3],
    pub spike: [u8; 3],
    pub guide: [u8; 3],
    pub grid: bool,
    pub peak: bool,
    pub fill: f32,
    pub thickness: f32,
    pub metrics: Vec<(&'static str, &'static str)>,
    pub output: bool,
    pub lows: bool,
    pub gpu: bool,
    pub vram: bool,
    pub pipelines: bool,
    pub mini: bool,
}

fn graph_color(name: &str, fallback: [u8; 3]) -> [u8; 3] {
    match name {
        "aqua" => [94, 244, 239],
        "pink" => [255, 70, 175],
        "white" => [246, 247, 252],
        "lime" => [163, 243, 106],
        "amber" => [255, 192, 72],
        "blue" => [108, 173, 255],
        "violet" => [195, 146, 255],
        "red" => [255, 100, 103],
        _ => fallback,
    }
}

// The sampler already collects these readings. Choose rows once per launch.
const EXTRA_METRICS: &[(&str, &str, &str)] = &[
    ("graph_median", "Median / peak", "Median / peak"),
    ("graph_hitches", "Hitches", "Hitches"),
    ("graph_session", "Session time", "perf.session"),
    ("graph_cpu", "Process CPU", "Process CPU"),
    ("graph_limiter", "Likely limit", "Likely limit"),
    ("graph_private", "Private commit", "Private commit"),
    ("graph_commit", "System commit", "System commit"),
    ("graph_headroom", "Commit headroom", "Commit headroom"),
    ("graph_shared", "Shared GPU memory", "perf.shared"),
    ("graph_transfer", "GPU load & copies", "GPU"),
    ("graph_budget", "VRAM incl. target", "VRAM"),
    ("graph_upscaler", "Upscaler", "perf.upscaler"),
    ("graph_mode", "Upscaler mode", "perf.mode"),
    ("graph_size", "Render / output", "perf.resolution"),
    ("graph_fg", "Frame generation", "perf.frame_gen"),
    ("graph_rt", "Ray tracing", "RT"),
    ("graph_denoiser", "Denoiser", "perf.denoiser"),
    ("graph_antilag", "Anti-Lag 2", "Anti-Lag 2"),
];

pub(super) fn graph() -> &'static Graph {
    static SETTINGS: std::sync::OnceLock<Graph> = std::sync::OnceLock::new();
    SETTINGS.get_or_init(|| graph_from(|key| var(key).unwrap_or_default()))
}

fn graph_from(read: impl Fn(&str) -> String) -> Graph {
    let style = read("graph_style");
    Graph {
        frames: read("graph_history")
            .parse::<usize>()
            .unwrap_or(180)
            .clamp(90, 360),
        target: read("graph_target").parse::<u32>().unwrap_or(60).min(240),
        bars: style == "bars",
        visible: style != "hidden",
        threshold: if off(&read("graph_spikes")) {
            f32::INFINITY
        } else {
            read("graph_limit")
                .parse::<f32>()
                .unwrap_or(20.)
                .clamp(1., 500.)
        },
        ink: graph_color(&read("graph_color"), [94, 244, 239]),
        spike: graph_color(&read("graph_spike_color"), [255, 70, 175]),
        guide: graph_color(&read("graph_target_color"), [246, 247, 252]),
        grid: !off(&read("graph_grid")),
        peak: !off(&read("graph_peak")),
        fill: read("graph_fill").parse::<u8>().unwrap_or(20).min(100) as f32 / 100.,
        thickness: read("graph_thickness").parse::<u8>().unwrap_or(2).clamp(1, 4) as f32,
        metrics: EXTRA_METRICS.iter().filter(|(key, _, _)| read(key) == "1")
            .map(|&(_, name, source)| (name, source)).collect(),
        output: !off(&read("graph_output")),
        lows: !off(&read("graph_lows")),
        gpu: !off(&read("graph_gpu")),
        vram: !off(&read("graph_vram")),
        pipelines: read("graph_pipelines") == "1",
        mini: !off(&read("graph_mini")),
    }
}

#[test]
fn graph_style_and_metric_selection_are_independent() {
    let defaults = graph_from(|_| String::new());
    assert!(defaults.grid && defaults.peak && defaults.metrics.is_empty());
    let custom = graph_from(|k| match k {
        "graph_grid" | "graph_fill" => "0",
        "graph_spike_color" => "amber",
        "graph_target_color" => "lime",
        "graph_thickness" => "3",
        "graph_cpu" | "graph_fg" => "1",
        _ => "",
    }.to_owned());
    assert!(!custom.grid && custom.peak);
    assert_eq!((custom.thickness, custom.fill), (3., 0.));
    assert_eq!(custom.spike, [255, 192, 72]);
    assert_eq!(custom.guide, [163, 243, 106]);
    assert_eq!(custom.metrics, [("Process CPU", "Process CPU"), ("Frame generation", "perf.frame_gen")]);
}
