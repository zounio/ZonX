//! Detailed frame-time view. Coordinates are reference pixels at 1080p.
#[cfg(test)]
use super::super::Row;
use super::super::{Band, Panel, Tone, panels};
use super::canvas::{Align, Canvas};

const WHITE: [u8; 3] = [246, 247, 252];
const MUTED: [u8; 3] = [188, 193, 212];
const CORAL: [u8; 3] = [255, 70, 175];
use super::paint::O_MINT as MINT;
const W: f32 = 414.;
const L: f32 = 17.;
const R: f32 = W - L;

fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], a: f32) {
    let k = c.k;
    let x0 = (x * k).round() as i32;
    let y0 = (y * k).round() as i32;
    for yy in y0..(((y + h) * k).round() as i32).max(y0 + 1) {
        for xx in x0..(((x + w) * k).round() as i32).max(x0 + 1) {
            c.put(xx, yy, rgb, a);
        }
    }
}

fn label(
    c: &mut Canvas,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    room: f32,
    color: [u8; 3],
    right: bool,
) -> f32 {
    let k = c.k;
    let weight = if color == MUTED { 400 } else { 600 };
    let mut px = (size * k).round();
    let width = c.text(0., 0., px, weight, color, 0., Align::Left, text);
    if width > room * k {
        px = (px * room * k / width).floor().max(1.);
    }
    let align = if right { Align::Right } else { Align::Left };
    c.text(
        x * k,
        y * k + (size * k - px) * 0.5,
        px,
        weight,
        color,
        1.,
        align,
        text,
    ) / k
}

/// Same type and palette as the detailed HUD, with a fixed-width count
/// area so the title and track stay put as the queue grows.
pub(super) fn progress((width, height): (u32, u32), title: &str, made: u64, total: u64) -> Canvas {
    const WIDTH: f32 = 560.;
    let k = (height as f32 / 1080.)
        .clamp(0.75, 3.)
        .min(width as f32 * 0.92 / WIDTH)
        .max(0.01);
    let mut c = Canvas::new((WIDTH * k).ceil() as u32, (66. * k).ceil() as u32);
    c.k = k;
    let right = WIDTH - L;
    let fraction = made.min(total) as f32 / total.max(1) as f32;
    let percent = u128::from(made.min(total)) * 100 / u128::from(total.max(1));
    let count = if total == 0 {
        String::from("…")
    } else {
        format!("{made} / {total}")
    };
    // Neon rim, inset tube and three slanted activity marks.
    for (x, y, w, h) in [
        (0., 0., WIDTH, 1.),
        (0., 65., WIDTH, 1.),
        (0., 0., 1., 66.),
        (WIDTH - 1., 0., 1., 66.),
    ] {
        rect(&mut c, x, y, w, h, CORAL, 0.68);
    }
    for i in 0..3 {
        for j in 0..16 {
            rect(
                &mut c,
                L + 5. - j as f32 * 0.32 + i as f32 * 6.,
                16. + j as f32,
                3.,
                1.,
                CORAL,
                0.45 + i as f32 * 0.27,
            );
        }
    }
    label(&mut c, title, L + 29., 10., 21., 291., WHITE, false);
    label(&mut c, &count, right - 69., 13., 17., 127., MUTED, true);
    if total > 0 {
        label(
            &mut c,
            &format!("{percent}%"),
            right,
            9.,
            22.,
            58.,
            MINT,
            true,
        );
    }
    rect(&mut c, L, 45., right - L, 7., CORAL, 0.18);
    if made > 0 && total > 0 {
        let filled = (right - L) * fraction;
        for i in 1..=5 {
            let r = i as f32;
            rect(
                &mut c,
                L - r,
                46. - r,
                filled + 2. * r,
                5. + 2. * r,
                CORAL,
                0.065,
            );
        }
        rect(&mut c, L, 46., filled, 5., CORAL, 1.);
        rect(&mut c, L, 47., filled, 1., WHITE, 0.34);
        rect(&mut c, L + filled - 1., 44., 1., 9., [255, 138, 204], 1.);
    }
    c
}

fn trace(c: &mut Canvas, bars: &[(u8, Tone)], guide: u8, peak: &str) {
    let cfg = panels::graph();
    let k = c.k;
    let width = ((R - L) * k).round() as usize;
    let base = (211. * k) as i32;
    let level = |n: u8| base - (n as f32 / 255. * 90. * k).round() as i32;
    if cfg.grid {
        for x in [L, L + 95., L + 190., L + 285., R] {
            rect(c, x, 119., 1., 92., WHITE, 0.07);
        }
        for y in [119., 165., 211.] {
            rect(c, L, y, R - L, 1., WHITE, 0.12);
        }
    }
    let mut last = None;
    let mut highest = (0u8, 0usize, WHITE);
    for x in 0..width {
        let xx = (L * k).round() as i32 + x as i32;
        if guide > 0 && x % 8 < 4 {
            c.put(xx, level(guide), cfg.guide, 0.82);
        }
        if bars.is_empty() {
            continue;
        }
        let a = x * bars.len() / width;
        let b = ((x + 1) * bars.len() / width).max(a + 1);
        let &(n, tone) = bars[a..b].iter().max_by_key(|v| v.0).unwrap();
        let col = match tone {
            Tone::Rgb(rgb) => rgb,
            _ => cfg.ink,
        };
        if n > highest.0 {
            highest = (n, x, col);
        }
        let yy = level(n);
        if cfg.bars {
            if width <= bars.len() || x == 0 || (x - 1) * bars.len() / width == a {
                for y in yy..base {
                    c.put(xx, y, col, 0.94);
                }
            }
        } else {
            if cfg.fill > 0. {
                for y in yy..base {
                    c.put(xx, y, col, cfg.fill * (base - y) as f32 / (base - yy) as f32);
                }
            }
            let prev = last.unwrap_or(yy);
            for y in prev.min(yy)..prev.max(yy) + (cfg.thickness * k).round().max(1.) as i32 {
                c.put(xx, y, col, 1.);
            }
        }
        last = Some(yy);
    }
    if cfg.peak && highest.0 > 0 {
        let x = L + highest.1 as f32 / k;
        let y = level(highest.0) as f32 / k;
        rect(c, x - 2., y - 2., 5., 5., highest.2, 1.);
        let align = x > R - 90.;
        label(
            c,
            peak,
            x + if align { -7. } else { 7. },
            y - 20.,
            14.,
            85.,
            WHITE,
            align,
        );
    }
    label(
        c,
        &format!("{} frames", bars.len()),
        L,
        216.,
        14.,
        140.,
        MUTED,
        false,
    );
    if cfg.target != 0 {
        label(
            c,
            &format!("{} FPS target", cfg.target),
            R,
            216.,
            14.,
            160.,
            MUTED,
            true,
        );
    }
}

pub(super) fn paint(panel: &Panel, (width, height_px): (u32, u32), scale: f32) -> Canvas {
    let cfg = panels::graph();
    let value = |name: &str| {
        panel
            .rows
            .iter()
            .find(|r| r.spans.first().is_some_and(|s| s.text == name))
            .and_then(|r| r.spans.last())
            .map_or("—", |s| s.text.as_str())
    };
    let mut metrics = Vec::new();
    if cfg.gpu {
        metrics.push(("GPU load", value("GPU load")));
    }
    if cfg.vram {
        metrics.push(("VRAM", value("VRAM usage")));
    }
    if cfg.pipelines {
        metrics.push(("Pipelines", value(larp_core::i18n::text("perf.pipelines"))));
        let waiting = value(larp_core::i18n::text("perf.compiling"));
        if waiting != "—" {
            metrics.push(("Compiling", waiting));
        }
    }
    for &(name, source) in &cfg.metrics {
        let key = if source.starts_with("perf.") { larp_core::i18n::text(source) } else { source };
        metrics.push((name, value(key)));
    }
    let mut y = if cfg.visible { 244. } else { 108. };
    let total = y + if cfg.lows { 65. } else { 0. } + metrics.len() as f32 * 27. + 14.;
    let k = (height_px as f32 / 1080. * scale * 1.14)
        .min(height_px as f32 * 0.85 / total)
        .min(width as f32 * 0.94 / W);
    let mut c = Canvas::new((W * k).ceil() as u32, (total * k).ceil() as u32);
    c.k = k;
    rect(&mut c, 0., 0., W, 1.5, CORAL, 0.8);
    let z = label(&mut c, "ZON", L, 8., 21., 75., WHITE, false);
    label(&mut c, "X", L + z, 8., 21., 22., CORAL, false);
    label(&mut c, "PERFORMANCE", R, 12., 14., 180., MUTED, true);
    if let Some(head) = panel.rows.iter().find(|r| matches!(r.band, Band::Head)) {
        let mut stat = |x, name: &str, v: &str| {
            label(&mut c, name, x, 41., 14., 119., MUTED, false);
            label(&mut c, v, x, 56., 30., 120., WHITE, false);
        };
        stat(L, "BASE FPS", head.spans.first().map_or("—", |s| &s.text));
        if head.spans.len() == 4 && cfg.output {
            stat(
                145.,
                "OUTPUT FPS",
                head.spans[1]
                    .text
                    .trim_start_matches('(')
                    .trim_end_matches(" out)"),
            );
        }
        stat(
            276.,
            "FRAME TIME",
            head.spans
                .last()
                .filter(|s| s.text.ends_with(" ms"))
                .map_or("—", |s| &s.text),
        );
    }
    if cfg.visible
        && let Some((bars, guide)) = panel.rows.iter().find_map(|r| match &r.band {
            Band::Bars(b, g) => Some((b, *g)),
            _ => None,
        })
    {
        let peak = value("Median / peak").split(" / ").last().unwrap_or("");
        trace(&mut c, bars, guide, peak);
    }
    rect(&mut c, L, y, R - L, 1., WHITE, 0.18);
    if cfg.lows {
        for (i, (x, name, key)) in [
            (L, "1% LOW", "perf.1pct_low"),
            (145., "0.1% LOW", "perf.01pct_low"),
            (276., "PEAK · 60 S", "perf.longest"),
        ]
        .into_iter()
        .enumerate()
        {
            let v = value(larp_core::i18n::text(key));
            let reading = if let Some((fps, ms)) = v.split_once(" fps") {
                if i == 2 {
                    ms.trim().to_owned()
                } else {
                    format!("{} FPS", fps.trim())
                }
            } else {
                v.to_owned()
            };
            label(&mut c, name, x, y + 9., 14., 120., MUTED, false);
            label(&mut c, &reading, x, y + 28., 20., 120., WHITE, false);
        }
        y += 65.;
    }
    for (name, v) in metrics {
        label(&mut c, name, L, y, 17., 135., MUTED, false);
        label(&mut c, v, R, y, 17., 235., WHITE, true);
        y += 27.;
    }
    c
}

#[test]
fn graph_uses_equal_corner_margins_and_neutral_frame_time() {
    use super::super::Span;
    let span = |text: &str| Span {
        column: 0,
        text: text.into(),
        tone: Tone::Text,
    };
    let row = |a: &str, b: &str| Row {
        band: Band::Plain,
        spans: vec![span(a), span(b)],
    };
    let mut rows = vec![
        row("ZONX", "1.3"),
        Row {
            band: Band::Head,
            spans: vec![span("28"), span("(56 out)"), span("fps"), span("35.6 ms")],
        },
        Row {
            band: Band::Bars(
                (0..132)
                    .map(|i| {
                        if i == 78 {
                            (255, Tone::Rgb([255, 70, 175]))
                        } else {
                            (102 + (i * 37 % 32) as u8, Tone::Rgb([94, 244, 239]))
                        }
                    })
                    .collect(),
                54,
            ),
            spans: vec![],
        },
        row("GPU load", "87%"),
        row("VRAM usage", "10.2 / 16 GB"),
        row("Median / peak", "35.6 / 78.5 ms"),
        row("Hitches", "1 / 132 frames"),
        row("1% low", "19 fps     52.3 ms"),
        row("0.1% low", "15 fps     67.8 ms"),
        row("Longest", "13 fps     78.5 ms"),
        row("Likely limit", "–"),
        row("Process CPU", "95%"),
        row("GPU", "–    0 MB/frame"),
        row("Private commit", "24.0 GB"),
        row("System commit", "40.1 / 79.9 GB"),
        row("Commit headroom", "39.9 GB"),
        row("VRAM", "10.7 / 13.4 / 14.3 GB"),
        Row {
            band: Band::Meter {
                parts: vec![(24000, CORAL), (18000, MINT)],
                mark: Some(60000),
                thick: 4,
            },
            spans: vec![],
        },
    ];
    for (i, key) in [
        "Geometry pieces",
        "Streamed textures",
        "Other VRAM",
        "Texture objects",
        "Ray tracing",
        "Free heap space",
        "Title memory copies",
        "Shared alias pool",
        "Scratch tables",
        "Frame generation",
        "Graphics heap",
    ]
    .iter()
    .enumerate()
    {
        let color = if i % 2 == 0 { CORAL } else { MINT };
        let mut r = row(key, &format!("{} MB", 2000 - i * 180));
        r.spans[0].tone = Tone::Rgb(color);
        rows.push(r);
        rows.push(Row {
            band: Band::Meter {
                parts: vec![((11000 - i * 900) as u16, color)],
                mark: None,
                thick: 2,
            },
            spans: vec![],
        });
    }
    rows.extend([
        row("Shared", "1.1 / 15.2 GB"),
        row("RT", "On"),
        row("Upscaler", "FSR 4 (4.1.2)"),
        row("Mode", "1.00x"),
        row("Resolution", "1920x1072 > 1920x1080"),
        row("Frame gen", "FSR 4 (4.0.2) 2x"),
        row("Anti-Lag 2", "On"),
        row("Pipelines", "7824"),
        row("Ryzen 5 5600X", "9.6 GB    38.6 ms"),
        row("32 GB RAM", "65%    21.0 GB"),
        row("Radeon RX 9070", "10.7 GB"),
        row("Session", "0:05:23"),
    ]);
    let panel = Panel { columns: 30, rows };
    for (width, h) in [(1280, 720), (1920, 1080), (3440, 1440)] {
        for scale in [0.7, 1., 2.] {
            let mut c = paint(&panel, (width, h), scale);
            use super::super::panels;
            let inset = panels::edge_margin(h);
            let (x, y) = panels::place((c.w, c.h), (width, h), inset);
            assert_eq!(x.min(width - x - c.w), inset);
            assert_eq!(y.min(h - y - c.h), inset);
            if h == 1080 {
                assert_eq!(inset, 10);
            }
            // The 35.6 ms value must stay neutral, independent of render rate.
            let k = c.k;
            let mut lit = 0;
            for y in (62. * k) as u32..(91. * k) as u32 {
                for x in (276. * k) as u32..c.w {
                    let i = ((y * c.w + x) * 4) as usize;
                    if c.px[i + 3] > 170 {
                        assert!(
                            c.px[i].abs_diff(c.px[i + 2]) < 12,
                            "value at {x},{y} is {:?}, k={k}",
                            &c.px[i..i + 4]
                        );
                        lit += 1;
                    }
                }
            }
            assert!(lit > 0);
            if width == 1920
                && scale == 0.7
                && let Some(path) = std::env::var_os("ZONX_HUD_PREVIEW")
            {
                super::shade(&mut c.px, c.w, |_| 0.96);
                let mut ppm = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
                for rgba in c.px.chunks_exact(4) {
                    ppm.extend_from_slice(&rgba[..3]);
                }
                std::fs::write(path, ppm).unwrap();
            }
        }
    }
}
