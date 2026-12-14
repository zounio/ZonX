//! Water resolve regressions from VODKA 0.7.1, adapted for the ZonX table.
fn text(words: &[u32]) -> Vec<String> {
    text_at(0, words)
}

/// `words`, which start at `at` in their program, in SP3 syntax, with a branch as its
/// name and its target's place in the program (`s_branch 0xc0`): a branch's word holds
/// the distance in words from the instruction after it.
fn text_at(at: usize, words: &[u32]) -> Vec<String> {
    const S_NOP: u32 = 0xBF80_0000;
    let own = |w: u32| matches!(w >> 16, 0xBF81 | 0xBF82 | 0xBF84 | 0xBF85 | 0xBF87);
    // None of these rules' words is an instruction's second: each is decoded alone.
    let plain: Vec<u32> = words
        .iter()
        .map(|&w| if own(w) { S_NOP } else { w })
        .collect();
    let mut bytes: Vec<u8> = plain.iter().flat_map(|w| w.to_le_bytes()).collect();
    bytes.extend(0xBF81_0000u32.to_le_bytes()); // s_endpgm, so the decoder ends there
    let insts = crate::gfx10::decode(&bytes).unwrap();
    let mut out: Vec<String> = insts[..insts.len() - 1]
        .iter()
        .map(|i| i.text(true))
        .collect();
    // A word of the decoder's own text for each word that is an instruction of its own;
    // a two-word instruction (the stores' rules have them) is one line, and none of
    // those rules has a branch.
    if words.iter().any(|&w| own(w)) {
        assert_eq!(
            out.len(),
            words.len(),
            "a branch among instructions of two words"
        );
        for (k, &w) in words.iter().enumerate().filter(|(_, w)| own(**w)) {
            let to = (at + 4 * k + 4).wrapping_add_signed(4 * isize::from(w as u16 as i16));
            out[k] = match w >> 16 {
                0xBF81 => "s_endpgm".to_owned(),
                0xBF82 => format!("s_branch {to:#x}"),
                0xBF84 => format!("s_cbranch_scc0 {to:#x}"),
                0xBF85 => format!("s_cbranch_scc1 {to:#x}"),
                0xBF87 => format!("s_cbranch_vccnz {to:#x}"),
                _ => unreachable!(),
            };
        }
    }
    out
}
#[derive(Default)]
struct Lane {
    r: std::collections::HashMap<String, u32>,
    scc: bool,
}

impl Lane {
    fn get(&self, op: &str) -> u32 {
        match op.parse::<i64>() {
            Ok(n) => n as u32,
            Err(_) => *self
                .r
                .get(op)
                .unwrap_or_else(|| panic!("{op} read before it is written")),
        }
    }

    fn run(&mut self, text: &str) {
        let (name, ops) = text.split_once(' ').unwrap();
        let ops: Vec<&str> = ops.split(", ").collect();
        if name == "s_mov_b64" {
            // The masks: nothing of a lane's own.
            return;
        }
        let (a, b) = (
            ops.get(1).map(|o| self.get(o)),
            ops.get(2).map(|o| self.get(o)),
        );
        let value = match name {
            "s_mov_b32" => a.unwrap(),
            "v_cvt_u32_f32" => f32::from_bits(a.unwrap()) as u32,
            "s_mul_i32" => a.unwrap().wrapping_mul(b.unwrap()),
            "s_add_i32" | "v_add_nc_u32" => a.unwrap().wrapping_add(b.unwrap()),
            "s_sub_i32" => a.unwrap().wrapping_sub(b.unwrap()),
            "s_lshr_b32" => a.unwrap() >> b.unwrap(),
            "s_lshl_b32" => a.unwrap() << b.unwrap(),
            "s_and_b32" | "v_and_b32" => a.unwrap() & b.unwrap(),
            // dst = b << a, dst = b >> a
            "v_lshlrev_b32" => b.unwrap() << a.unwrap(),
            "v_lshrrev_b32" => b.unwrap() >> a.unwrap(),
            "s_cmp_lt_u32" => {
                self.scc = self.get(ops[0]) < a.unwrap();
                return;
            }
            "s_cmp_eq_u32" => {
                self.scc = self.get(ops[0]) == a.unwrap();
                return;
            }
            _ => panic!("instruction {text}"),
        };
        self.r.insert(ops[0].to_owned(), value);
    }
}

fn water_rule(from: usize) -> &'static super::Code {
    super::CODE.iter().filter(|r| r.len == 78528 && r.fnv == 0x50dd_1599_dd20_8467)
        .find(|r| r.from == from)
        .unwrap()
}

#[test]
fn water_history_halves_only_the_half_resolution_candidates() {
    let rule = water_rule(0x11e8c);
    assert_eq!(rule.to, 0x11ea8);
    let insts = text_at(rule.from, rule.words);
    assert_eq!(
        insts,
        [
            "s_and_b64 vcc, exec, s[6:7]",
            "v_cvt_u32_f32 v14, v14",
            "v_cvt_u32_f32 v15, v15",
            "s_cbranch_vccnz 0x11f48",
            "v_lshrrev_b32 v14, 1, v14",
            "v_lshrrev_b32 v15, 1, v15",
        ]
    );
    // The width comparison is uniform. For any active lane the full
    // resolution branch takes the converted pair directly to 0x11f48.
    // Otherwise the reconstruction at 0x11ea8 needs the old texel pair.
    for (cx, cy) in [(1u32, 1u32), (1280, 719), (3838, 2158), (16382, 16382)] {
        for x in cx - 1..=cx + 1 {
            for y in cy - 1..=cy + 1 {
                let mut lane = Lane::default();
                lane.r.insert("v14".to_owned(), (x as f32).to_bits());
                lane.r.insert("v15".to_owned(), (y as f32).to_bits());
                for inst in &insts[1..3] {
                    lane.run(inst);
                }
                assert_eq!((lane.get("v14"), lane.get("v15")), (x, y));
                for inst in &insts[4..] {
                    lane.run(inst);
                }
                let old = |p: u32| (0.5 * p as f32) as u32;
                assert_eq!((lane.get("v14"), lane.get("v15")), (old(x), old(y)));
            }
        }
    }
}
#[test]
fn water_writes_each_pixel_once_at_both_resolutions() {
    let head = text(water_rule(0x88).words);
    let shifts = text(water_rule(0x1d0).words);
    // The packed path must land on the same instruction as the unpacked
    // path's fallthrough. Check the store and the branch target separately
    // because the image instruction has two words.
    let packed = water_rule(0x12f7c);
    assert_eq!(text_at(packed.from, packed.words), ["s_branch 0x12f8c"]);
    let tail = water_rule(0x12f8c);
    assert_eq!((tail.from, tail.to), (0x12f8c, 0x12fa4));
    assert_eq!(&tail.words[..2], &[0x4A0C_0081, 0x87EA_087E]);
    let compare = text(&tail.words[2..3]);
    assert_eq!(compare, ["s_cmp_eq_u32 s96, 0"]);
    assert_eq!(&tail.words[3..5], &[0xF020_1F08, 0x0000_0D00]);
    assert_eq!(
        text_at(tail.to - 4, &tail.words[5..]),
        ["s_cbranch_scc1 0x131d4"]
    );

    for scale in [1u32, 2] {
        let groups = scale * scale;
        let mut pixels = std::collections::HashSet::new();
        for group in 0..groups * 2 {
            for thread in 0..64 {
                let mut lane = Lane::default();
                for (name, value) in [("s75", scale), ("s16", groups), ("s10", group)] {
                    lane.r.insert(name.to_owned(), value);
                }
                for inst in &head {
                    lane.run(inst);
                }
                let tile = lane.get("s6");
                let quarter = lane.get("s17");
                assert_eq!((tile, quarter), (group / groups, group % groups));
                // Adjacent 16x16 output tiles. The title adds the quarter's
                // 8x8 origin and the lane's coordinates before the shifts.
                let x = tile * scale * 8 + quarter % scale * 8 + thread % 8;
                let y = quarter / scale * 8 + thread / 8;
                lane.r.insert("v10".to_owned(), x);
                lane.r.insert("v11".to_owned(), y);
                for inst in &shifts {
                    lane.run(inst);
                }
                assert_eq!((lane.get("v10"), lane.get("v11")), (x, y));
                let base = (lane.get("v0"), lane.get("v1"));
                assert_eq!(base, (x * 2 / scale, y * 2 / scale));
                lane.run(&compare[0]);
                let side = if lane.scc { 1 } else { 2 };
                assert_eq!(side, 2 / scale);
                for dy in 0..side {
                    for dx in 0..side {
                        let pixel = (base.0 + dx, base.1 + dy);
                        assert!(
                            pixel.0 < 32 && pixel.1 < 16 && pixels.insert(pixel),
                            "{pixel:?}"
                        );
                    }
                }
            }
        }
        assert_eq!(pixels.len(), 32 * 16);
    }
}
