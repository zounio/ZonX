//! Neon layout. Artwork is shared with the launcher. Hits use the same scaled bounds as paint.
use super::*;
use std::sync::OnceLock;

const W: usize = 1920;
const H: usize = 166;
const STRIDE: usize = W * H * 3;
// Graphics and Quality share the graphics banner. Cheats is last and can be hidden.
const BANNERS: usize = 6;

fn skyline(c: &mut Canvas, g: Geo, index: usize) {
    static RGB: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    let Some(images) = RGB.get_or_init(|| {
        let mut out = vec![0; STRIDE * BANNERS];
        let n = larp_deflate::Decompressor::new()?
            .zlib(include_bytes!("../neon.rgb.z"), &mut out)
            .ok()?;
        (n == out.len()).then_some(out)
    }) else {
        return;
    };
    let w = c.w as usize;
    let x0 = g.x(0.) as usize;
    let x1 = (g.x(1920.) as usize).min(w);
    let y0 = g.y(106.) as usize;
    let y1 = (g.y(272.) as usize).min(c.h as usize);
    let px = c.px();
    let start = index.min(BANNERS - 1) * STRIDE;
    for y in y0..y1 {
        let line = start + (y - y0) * H / (y1 - y0) * W * 3;
        for x in x0..x1 {
            let at = line + (x - x0) * W / (x1 - x0) * 3;
            let i = (y * w + x) * 4;
            px[i..i + 4].copy_from_slice(&[images[at + 2], images[at + 1], images[at], 255]);
        }
    }
}

pub(super) fn outline(c: &mut Canvas, g: Geo, x: f32, y: f32, r: f32, b: f32) {
    c.rect(g.x(x), g.y(y), g.x(r), g.y(b), PINK, 0.07, false);
    for (width, alpha) in [(12., 0.07), (6., 0.13), (2., 0.92)] {
        let d = width / 2.;
        for (x1, y1, x2, y2) in [
            (x - d, y - d, r + d, y + d),
            (x - d, b - d, r + d, b + d),
            (x - d, y, x + d, b),
            (r - d, y, r + d, b),
        ] {
            c.rect(g.x(x1), g.y(y1), g.x(x2), g.y(y2), PINK, alpha, false);
        }
    }
}

pub(super) fn header(
    c: &mut Canvas,
    g: Geo,
    v: &View,
    mut hits: Option<&mut LookHitMap>,
    w: u32,
    h: u32,
    shortcut: &str,
) {
    skyline(c, g, if v.cheats { 5 } else { v.tab.min(4) });
    let rect = |x, y, r, b| HitRect::from_px(g.x(x), g.y(y), g.x(r), g.y(b), w as f32, h as f32);
    let font = (BODY_FACE, g.px(29.), 600);
    let mut x = 44.;
    let span = (1610. / v.tabs.len().max(1) as f32).min(304.);
    for (i, (_, name)) in v.tabs.iter().enumerate() {
        let selected = v.tab == i;
        let name = c.fitted(name, font, g.s(span - 22.));
        let end = g.x(x) + c.width(&name, font);
        c.text(
            g.x(x),
            g.y(311.),
            &name,
            font,
            if selected { WHITE } else { LILAC },
        );
        if selected {
            for (thick, a) in [(18., 0.07), (9., 0.21), (4., 1.)] {
                c.rect(
                    g.x(x),
                    g.y(348. - thick / 2.),
                    end,
                    g.y(348. + thick / 2.),
                    PINK,
                    a,
                    false,
                );
            }
        }
        if let Some(map) = hits.as_deref_mut() {
            map.tabs.push((i, rect(x, 273., x + span, 349.)));
        }
        x += span;
    }
    let small = (BODY_FACE, g.px(24.), 600);
    c.text_right(
        g.x(1874.),
        g.y(311.),
        if v.cheats { "SESSION ONLY" } else { shortcut },
        small,
        IVORY,
    );
    c.rect(
        g.x(34.),
        g.y(351.),
        g.x(1884.),
        g.y(353.),
        WHITE,
        0.13,
        false,
    );
    if v.quality {
        let step = 560. / v.sections.len().max(1) as f32;
        for (i, name) in v.sections.iter().enumerate() {
            let y = 380. + step * i as f32;
            if i == v.section { outline(c, g, 40., y, 514., y + step - 5.); }
            let text = c.fitted(name, small, g.s(426.));
            c.text(g.x(60.), g.y(y + step * 0.45), &text, small, if i == v.section { IVORY } else { LILAC });
            if let Some(map) = hits.as_deref_mut() {
                map.sections.push((i, rect(40., y, 514., y + step - 3.)));
            }
        }
        return;
    }
    if !v.cheats {
        if v.choosing.is_none() {
            let topic = [
                "BUTTON ICONS & CONTROLLER FEEDBACK",
                "MOUSE & KEYBOARD",
                "CAMERA BEHAVIOR",
                "HUD & MENU",
                "FRAME GENERATION",
            ];
            c.text(g.x(196.), g.y(390.), topic[v.tab.min(topic.len()-1)], small, LILAC);
        }
        return;
    }
    c.rect(
        g.x(385.),
        g.y(382.),
        g.x(387.),
        g.y(922.),
        WHITE,
        0.14,
        false,
    );
    for (i, name) in v.sections.iter().enumerate() {
        let y = 388. + i as f32 * 85.;
        if i == v.section {
            outline(c, g, 40., y, 350., y + 67.);
        }
        let txt = c.fitted(name, font, g.s(233.));
        c.text(
            g.x(96.),
            g.y(y + 33.),
            &txt,
            font,
            if i == v.section { WHITE } else { LILAC },
        );
        c.disc(
            g.x(68.),
            g.y(y + 33.),
            g.s(12.),
            if i == v.section { PINK } else { DIM },
        );
        c.disc(g.x(68.), g.y(y + 33.), g.s(9.), (24, 16, 30));
        if i == v.section {
            c.disc(g.x(68.), g.y(y + 33.), g.s(5.), PINK);
        }
        if let Some(map) = hits.as_deref_mut() {
            map.sections.push((i, rect(40., y, 350., y + 67.)));
        }
    }
    if v.section != 0 || v.choosing.is_some() {
        return;
    }
    c.text(g.x(436.), g.y(404.), "TIME PRESET", small, IVORY);
    let pt = |i: f32, r: f32| {
        let a = i * std::f32::consts::PI / 48.;
        (g.x(740. - r * a.cos()), g.y(650. - r * a.sin()))
    };
    for i in 0..48 {
        let t = i as f32;
        c.line(
            pt(t, 220.),
            pt(t + 1., 220.),
            g.s(4.),
            mix_rgb(IVORY, PINK, t / 48.),
        );
        c.line(
            pt(t, 201.),
            pt(t, if i % 6 == 0 { 179. } else { 192. }),
            g.s(2.),
            DIM,
        );
    }
    let times = ["06:00", "12:00", "18:30", "00:00", "+1 h", "−1 h"];
    let stamp = v
        .last_clock
        .and_then(|i| times.get(i))
        .copied()
        .unwrap_or("Select time");
    let big = (
        BODY_FACE,
        g.px(if v.last_clock.is_some() { 78. } else { 41. }),
        600,
    );
    let x = g.x(740.) - c.width(stamp, big) / 2.;
    c.text(x, g.y(599.), stamp, big, WHITE);
    for (i, time) in times.iter().enumerate() {
        let x = 425. + i as f32 * 106.;
        c.rect(
            g.x(x),
            g.y(681.),
            g.x(x + 97.),
            g.y(743.),
            LILAC,
            0.09,
            false,
        );
        if v.last_clock == Some(i) {
            outline(c, g, x, 681., x + 97., 743.);
            if i < 4 {
                let (cx, cy) = pt([12., 24., 37., 0.][i], 220.);
                c.disc(cx, cy, g.s(11.), PINK);
                c.disc(cx, cy, g.s(6.), WHITE);
            }
        }
        let offset = c.width(time, small) / 2.;
        c.text(
            g.x(x + 48.) - offset,
            g.y(712.),
            time,
            small,
            if i >= 4 { IVORY } else { WHITE },
        );
        if let Some(map) = hits.as_deref_mut() {
            map.presets.push((i, rect(x, 685., x + 97., 739.)));
        }
    }
}

#[test]
fn each_neon_tab_has_a_banner() {
    let mut out = vec![0; STRIDE * BANNERS];
    let size = larp_deflate::Decompressor::new().unwrap()
        .zlib(include_bytes!("../neon.rgb.z"), &mut out).unwrap();
    assert_eq!(size, out.len());
    assert_eq!(LAYOUT[4].0, "look.tab.graphics");
    assert_eq!(LAYOUT[5].0, "look.tab.quality");
    assert_eq!(LAYOUT[6].0, "look.tab.cheats");
}
