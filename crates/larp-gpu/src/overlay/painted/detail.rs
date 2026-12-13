//! Detailed frame-time view. Coordinates are reference pixels at 1080p.
use super::canvas::{Align, Canvas};
use super::super::{Band, Panel, Row, Tone};

const WHITE: [u8; 3] = [246, 247, 252];
const MUTED: [u8; 3] = [188, 193, 212];
const CORAL: [u8; 3] = [255, 139, 113];
use super::paint::O_MINT as MINT;
const W: f32 = 414.;
const L: f32 = 17.;
const R: f32 = W - L;

fn height(row: &Row, index: usize) -> f32 {
    match row.band {
        Band::Head => 60.,
        Band::Bars(..) => 76.,
        Band::Meter { mark: Some(_), .. } => 12.,
        Band::Meter { .. } => 3.,
        _ if index == 0 => 38.,
        _ => 22.,
    }
}

fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], a: f32) {
    let k = c.k;
    let x0 = (x*k).round() as i32;
    let y0 = (y*k).round() as i32;
    for yy in y0..(((y+h)*k).round() as i32).max(y0+1) {
        for xx in x0..(((x+w)*k).round() as i32).max(x0+1) {
            c.put(xx, yy, rgb, a);
        }
    }
}

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, room: f32, color: [u8; 3], right: bool) -> f32 {
    let k = c.k;
    let weight = if color == MUTED { 400 } else { 600 };
    let mut px = (size*k).round();
    let width = c.text(0., 0., px, weight, color, 0., Align::Left, text);
    if width > room*k {
        px = (px*room*k/width).floor().max(1.);
    }
    let align = if right { Align::Right } else { Align::Left };
    c.text(x*k, y*k+(size*k-px)*0.5, px, weight, color, 1., align, text)/k
}

/// Same type and palette as the detailed HUD, with a fixed-width count
/// area so the title and track stay put as the queue grows.
pub(super) fn progress((width, height): (u32, u32), title: &str, made: u64, total: u64) -> Canvas {
    const WIDTH: f32 = 560.;
    let k = (height as f32 / 1080.).clamp(0.75, 3.).min(width as f32 * 0.92 / WIDTH).max(0.01);
    let mut c = Canvas::new((WIDTH * k).ceil() as u32, (66. * k).ceil() as u32);
    c.k = k;
    let right = WIDTH - L;
    let fraction = made.min(total) as f32 / total.max(1) as f32;
    let percent = u128::from(made.min(total)) * 100 / u128::from(total.max(1));
    let count = if total == 0 { String::from("…") } else { format!("{made} / {total}") };
    rect(&mut c, L, 16., 4., 17., CORAL, 1.);
    label(&mut c, title, L + 13., 10., 21., 308., WHITE, false);
    label(&mut c, &count, right - 69., 13., 17., 127., MUTED, true);
    if total > 0 {
        label(&mut c, &format!("{percent}%"), right, 9., 22., 58., MINT, true);
    }
    rect(&mut c, L, 46., right - L, 5., MUTED, 0.22);
    if made > 0 && total > 0 {
        rect(&mut c, L, 46., (right - L) * fraction, 5., CORAL, 1.);
    }
    c
}

fn trace(c: &mut Canvas, y: f32, bars: &[(u8, Tone)], guide: u8) {
    let k = c.k;
    let width = ((R-L)*k).round() as usize;
    let base = ((y+61.)*k).round() as i32;
    let level = |v: u8| base - (v as f32/255.*55.*k).round() as i32;
    rect(c, L, y, R-L, 62., WHITE, 0.045);
    let mut last = None;
    for x in 0..width {
        let xx = (L*k).round() as i32 + x as i32;
        if x % 7 < 4 { c.put(xx, level(guide), MUTED, 0.55); }
        if bars.is_empty() { continue; }
        let start = x*bars.len()/width;
        let end = ((x+1)*bars.len()/width).max(start+1);
        let &(v, tone) = bars[start..end].iter().max_by_key(|p| p.0).unwrap();
        let tint = match tone { Tone::Rgb(color) => color, _ => WHITE };
        let yy = level(v);
        let prev = last.unwrap_or(yy);
        for z in yy..base {
            c.put(xx, z, tint, 0.05+0.21*(base-z) as f32/(base-yy).max(1) as f32);
        }
        for z in prev.min(yy)..=prev.max(yy)+k.round() as i32 { c.put(xx, z, tint, 1.); }
        last = Some(yy);
    }
}

pub(super) fn paint(panel: &Panel, (width, height_px): (u32, u32), scale: f32) -> Canvas {
    let total = 14. + panel.rows.iter().enumerate().map(|(i,r)| height(r,i)).sum::<f32>();
    let k = (height_px as f32/1080. * scale * 1.14)
        .min(height_px as f32*0.85/total).min(width as f32*0.94/W);
    let mut c = Canvas::new((W*k).ceil() as u32, (total*k).ceil() as u32);
    c.k = k;
    let mut y = 0.;
    let mut pools = false;
    for (i,r) in panel.rows.iter().enumerate() {
        let row_h = height(r,i);
        match &r.band {
            Band::Head => {
                let stat = |x, name, value: &str, color, c: &mut Canvas| {
                    label(c, name, x, y+1., 14., 118., MUTED, false);
                    label(c, value, x, y+14., 30., 119., color, false);
                };
                if let Some(first) = r.spans.first() {
                    stat(L, "BASE FPS", &first.text, WHITE, &mut c);
                }
                if r.spans.len() == 4 {
                    stat(145., "OUTPUT FPS", r.spans[1].text.trim_start_matches('(').trim_end_matches(" out)"), MINT, &mut c);
                }
                if let Some(ms) = r.spans.last().filter(|v| v.text.ends_with(" ms")) {
                    stat(276., "FRAME TIME", &ms.text, WHITE, &mut c);
                }
            }
            Band::Bars(bars, guide) => trace(&mut c, y, bars, *guide),
            Band::Meter { parts, mark, thick } => {
                let mut x = L;
                let unit = (R-L)/65535.;
                let h = f32::from(*thick);
                rect(&mut c, L, y, R-L, h, MUTED, 0.14);
                for &(part, rgb) in parts {
                    let w = part as f32 * unit;
                    if part > 0 { rect(&mut c, x, y, w, h, rgb, 0.8); }
                    x += w;
                }
                if let Some(at) = mark {
                    rect(&mut c, L+*at as f32*unit-1., y-1., 2., h+2., WHITE, 1.);
                }
                pools = true;
            }
            _ if i == 0 => {
                rect(&mut c, L, 13., 4., 15., CORAL, 1.);
                label(&mut c, "ZONX   /   PERFORMANCE", L+12., 9., 16., 202., WHITE, false);
                if let Some(build) = r.spans.last() {
                    label(&mut c, &build.text, R, 10., 14., 160., MUTED, true);
                }
            }
            _ if r.spans.len() >= 2 => {
                let one = &r.spans[0];
                let end = r.spans.last().unwrap();
                let pool = pools && panel.rows.get(i+1).is_some_and(|r| matches!(r.band, Band::Meter {mark: None,..}));
                pools = pool;
                let color = match end.tone {
                    Tone::Rgb(_) => MINT, Tone::Fixed => [255, 208, 140], Tone::Dim => MUTED, _ => WHITE,
                };
                let value = label(&mut c, &end.text, R, y, 17., 228., color, true);
                let mut x = L;
                if pool {
                    if let Tone::Rgb(rgb) = one.tone { rect(&mut c, L, y+8., 6., 6., rgb, 0.93); }
                    x += 13.;
                }
                label(&mut c, &one.text, x, y, 17., R-x-value-10., MUTED, false);
            }
            _ => {}
        }
        y += row_h;
    }
    c
}

#[test]
fn graph_uses_equal_corner_margins_and_neutral_frame_time() {
    use super::super::Span;
    let span = |text: &str| Span { column: 0, text: text.into(), tone: Tone::Text };
    let row = |a: &str, b: &str| Row { band: Band::Plain, spans: vec![span(a),span(b)] };
    let mut rows = vec![
        row("ZONX","1.2"),
        Row { band: Band::Head, spans: vec![span("28"),span("(56 out)"),span("fps"),span("35.6 ms")] },
        Row { band: Band::Bars((0..132).map(|i|
            if i == 78 { (255, Tone::Rgb([255,208,140])) } else { (102 + (i*37%32) as u8, Tone::Rgb([149,207,255])) }
        ).collect(), 54), spans: vec![] },
        row("Median / peak","35.6 / 78.5 ms"), row("Hitches","1 / 132 frames"),
        row("1% low", "19 fps     52.3 ms"), row("0.1% low", "15 fps     67.8 ms"),
        row("Longest","13 fps     78.5 ms"), row("Likely limit","–"), row("Process CPU","95%"),
        row("GPU","–    0 MB/frame"), row("Private commit","24.0 GB"),
        row("System commit","40.1 / 79.9 GB"), row("Commit headroom","39.9 GB"),
        row("VRAM","10.7 / 13.4 / 14.3 GB"),
        Row {band: Band::Meter {parts:vec![(24000,CORAL),(18000,MINT)], mark:Some(60000),thick:4},spans:vec![]},
    ];
    for (i,key) in ["Geometry pieces","Streamed textures","Other VRAM","Texture objects",
        "Ray tracing","Free heap space","Title memory copies","Shared alias pool","Scratch tables",
        "Frame generation","Graphics heap"].iter().enumerate() {
        let color = if i%2==0 { CORAL } else { MINT };
        let mut r = row(key, &format!("{} MB", 2000-i*180));
        r.spans[0].tone = Tone::Rgb(color);
        rows.push(r);
        rows.push(Row {band:Band::Meter{parts:vec![((11000-i*900) as u16,color)],mark:None,thick:2},spans:vec![]});
    }
    rows.extend([row("Shared","1.1 / 15.2 GB"),row("RT","On"),row("Upscaler","FSR 4 (4.1.2)"),
        row("Mode","1.00x"),row("Resolution","1920x1072 > 1920x1080"),row("Frame gen","FSR 4 (4.0.2) 2x"),
        row("Anti-Lag 2","On"),row("Pipelines","7824"),row("Ryzen 5 5600X","9.6 GB    38.6 ms"),
        row("32 GB RAM","65%    21.0 GB"),row("Radeon RX 9070","10.7 GB"),row("Session","0:05:23")]);
    let panel = Panel {columns: 30, rows};
    for (width,h) in [(1280,720),(1920,1080),(3440,1440)] {
        for scale in [0.7,1.,2.] {
            let mut c = paint(&panel, (width,h), scale);
            use super::super::panels;
            let inset = panels::edge_margin(h);
            let (x,y) = panels::place((c.w,c.h),(width,h),inset);
            assert_eq!(x.min(width-x-c.w), inset);
            assert_eq!(y.min(h-y-c.h), inset);
            if h == 1080 { assert_eq!(inset, 10); }
            // The 35.6 ms value must stay neutral, independent of render rate.
            let k = c.k;
            let mut lit = 0;
            for y in (62.*k) as u32..(91.*k) as u32 {
                for x in (276.*k) as u32..c.w {
                    let i = ((y*c.w+x)*4) as usize;
                    if c.px[i+3] > 170 {
                        assert!(c.px[i].abs_diff(c.px[i+2]) < 12, "value at {x},{y} is {:?}, k={k}", &c.px[i..i+4]);
                        lit += 1;
                    }
                }
            }
            assert!(lit > 0);
            if width == 1920 && scale == 0.7 && let Some(path) = std::env::var_os("ZONX_HUD_PREVIEW") {
                super::shade(&mut c.px,c.w,|_|0.96);
                let mut ppm = format!("P6\n{} {}\n255\n",c.w,c.h).into_bytes();
                for rgba in c.px.chunks_exact(4) { ppm.extend_from_slice(&rgba[..3]); }
                std::fs::write(path,ppm).unwrap();
            }
        }
    }
}
