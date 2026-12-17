//! The small performance panel: one line in the style of the others, the frame rate (and with frame
//! generation the rate shown), then unless hidden the frame time and the 1 % low.

use super::super::panels::{self, Part};
use super::canvas::{Align, Canvas};
use super::paint::{O_LABEL, O_MINT, O_WHITE, Snapshot};

/// The reference's height: layouts are drawn for a screen of this many pixels and scaled to the
/// screen's own.
const REF_H: f32 = 941.0;

/// Reference units to pixels for a screen `height` high.
pub(super) fn scale(height: u32) -> f32 {
    (height as f32 / REF_H).max(0.5)
}

/// The small panel: one line in the medium panel's style, the frame rate (and with frame
/// generation the rate shown), then unless hidden the frame time and the 1 % low.
pub(super) fn paint(s: &Snapshot, height: u32) -> Canvas {
    let k = scale(height) * panels::scale();
    let mut parts: Vec<(String, i32, [u8; 3])> = vec![
        (format!("{:.0}", s.fps), 600, O_WHITE),
        ("FPS".into(), 400, O_LABEL),
    ];
    if s.generation.0 > 1 && panels::graph().output {
        parts.push(("FG".into(), 400, O_LABEL));
        parts.push((format!("{:.0}", s.screen_fps), 600, O_MINT));
    }
    if panels::shows(Part::SmallDetail) {
        parts.push((format!("{:.1}", s.frame_ms), 600, O_WHITE));
        parts.push(("ms".into(), 400, O_LABEL));
        if s.counted && panels::graph().lows {
            parts.push(("1% LOW".into(), 400, O_LABEL));
            parts.push((format!("{:.0}", s.low1_fps), 600, O_WHITE));
        }
    }
    let size = 18.0;
    let pad = 14.0;
    let gaps: Vec<f32> = parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if i == 0 {
                0.0
            } else if p.1 == 600
                && parts[i - 1].1 == 400
                && parts[i - 1].0 != "FG"
                && parts[i - 1].0 != "1% LOW"
            {
                14.0
            } else {
                6.0
            }
        })
        .collect();
    // Drawn on a wide picture first, then cut to what it took: the same room at both ends.
    let h = ((16.0 + 18.0) * k).ceil() as u32;
    let mut c = Canvas::new((1400.0 * k).ceil() as u32, h);
    c.k = k;
    let mut x = pad;
    for (i, (t, weight, colour)) in parts.iter().enumerate() {
        x += gaps[i];
        // (Each text's middle on the box's: the figures are drawn larger than the size asked,
        // `canvas::FIGURES`, and Bahnschrift sits a little lower in its cell.)
        let (drawn, lift) = if *weight >= 600 {
            (size * super::canvas::FIGURES, 1.5)
        } else {
            (size, 0.0)
        };
        let mid = (8.0 + 9.0) - lift;
        x += c.text(
            x * k,
            (mid - drawn * 0.62) * k,
            size * k,
            *weight,
            *colour,
            1.0,
            Align::Left,
            t,
        ) / k;
        if i == 1 && !s.trace.is_empty() {
            // Draw the trace after the FPS label, even when it is the last field.
            let config = panels::graph();
            let max = s.trace.iter().copied().fold(33.34f32, f32::max);
            let mut last = None;
            for (j, &ms) in s.trace.iter().enumerate() {
                let col = if ms > config.threshold {
                    config.spike
                } else {
                    config.ink
                };
                let y = ((28. - ms / max * 22.) * k) as i32;
                let prev = last.unwrap_or(y);
                let px = ((x + 6. + j as f32) * k) as i32;
                for u in 0..k.ceil() as i32 {
                    let (top, bottom) = if config.bars {
                        (y, (28. * k) as i32)
                    } else {
                        (prev.min(y), prev.max(y) + (config.thickness * k).round().max(1.) as i32 - 1)
                    };
                    for v in top..=bottom {
                        c.put(px + u, v, col, 1.);
                    }
                }
                last = Some(y);
            }
            x += 104.;
        }
    }
    let w = (((x + pad) * k).ceil() as u32).min(c.w);
    let mut out = Canvas::new(w, h);
    out.k = k;
    for row in 0..h {
        let from = (row * c.w * 4) as usize;
        let to = (row * w * 4) as usize;
        out.px[to..to + (w * 4) as usize].copy_from_slice(&c.px[from..from + (w * 4) as usize]);
    }
    out
}
