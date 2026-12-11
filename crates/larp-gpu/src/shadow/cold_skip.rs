//! Refreshes of host copies that pass over title memory nothing was noted
//! written in (`LARP_COLD_SKIP=0` turns it off, `LARP_COLD_SKIP=alt`
//! alternates every 20 s for an A/B in one run; on by default). Ported from
//! VODKA v0.5.5 (`shadow/cold_skip.rs`) onto this tree's single journal.
//!
//! A refresh walks every 64 KiB page of its range and compares the asking
//! the copy last took the page at with the asking that last found it
//! written ([`crate::shadow::Shadow`]'s `copy_stale`). A large copy that
//! many submissions refresh is walked whole each time, mostly to find
//! nothing.
//!
//! The journal keeps, per 2 MiB chunk ([`CHUNK_PAGES`] pages, aligned to
//! the address space), the number of its last write note
//! (`crate::watch::note_written`). A copy keeps per chunk that mark plus
//! one, taken when a walk of the copy's whole part of the chunk left every
//! page [`fresh`]. While the mark is below it nothing was noted written in
//! the chunk since, and a copy's pages only get fresher otherwise (taken at
//! a later asking, or a journal entry dropped), so the chunk has no stale
//! page and is passed over in O(1).

use std::ops::Range;

/// Pages of a chunk: 2 MiB of 64 KiB pages.
pub(crate) const CHUNK_PAGES: usize = 32;

/// `LARP_COLD_SKIP`: 0 off, 1 on (default), 2 alternating (`alt`).
pub(crate) fn mode() -> u8 {
    static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        let val = std::env::var("LARP_COLD_SKIP").ok();
        let mode = parse_mode(val.as_deref());
        tracing::info!(
            "refreshes: {} (LARP_COLD_SKIP)",
            match mode {
                0 => "every page looked at",
                1 => "2 MiB chunks with no write since their last look passed over",
                _ => "passing over unwritten chunks alternates on and off every 20 s",
            }
        );
        mode
    })
}

fn parse_mode(val: Option<&str>) -> u8 {
    match val.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("0" | "false" | "off" | "no") => 0,
        Some("alt") => 2,
        _ => 1,
    }
}

/// Whether a page taken at asking `taken` (0: never) holds its last write,
/// found at asking `write` (0: none).
pub(crate) fn fresh(taken: u64, write: u64) -> bool {
    taken != 0 && write <= taken
}

/// Pages `[first, last]` split at chunk boundaries.
pub(crate) fn spans(first: usize, last: usize) -> impl Iterator<Item = Range<usize>> {
    (first / CHUNK_PAGES..=last / CHUNK_PAGES)
        .map(move |chunk| (chunk * CHUNK_PAGES).max(first)..((chunk + 1) * CHUNK_PAGES).min(last + 1))
}

/// A copy's chunk record (`verified`) and the journal's marks over one walk.
pub(crate) struct Chunks<'a> {
    pages: Range<usize>,
    verified: &'a mut Vec<u64>,
    marks: &'a [(usize, u64)],
}

impl<'a> Chunks<'a> {
    /// For a copy over `pages`, its record `verified` (one entry per chunk
    /// the copy touches) and the journal's `marks` (in chunk order).
    pub(crate) fn new(verified: &'a mut Vec<u64>, pages: Range<usize>, marks: &'a [(usize, u64)]) -> Self {
        let count = pages.end.div_ceil(CHUNK_PAGES).saturating_sub(pages.start / CHUNK_PAGES);
        verified.resize(count, 0);
        Chunks { pages, verified, marks }
    }

    fn of(&self, page: usize) -> (usize, u64) {
        let chunk = page / CHUNK_PAGES;
        let mark = self.marks.binary_search_by_key(&chunk, |m| m.0).map_or(0, |i| self.marks[i].1);
        (chunk.saturating_sub(self.pages.start / CHUNK_PAGES), mark)
    }

    /// Whether every page of `span` (inside one chunk) was found fresh by a
    /// walk and nothing was noted written in the chunk since.
    pub(crate) fn unchanged(&self, span: &Range<usize>) -> bool {
        let (at, mark) = self.of(span.start);
        self.verified.get(at).is_some_and(|&v| v != 0 && mark < v)
    }

    /// `span` was walked: if it is the copy's whole part of its chunk and
    /// every page was left fresh, the chunk's mark is recorded.
    pub(crate) fn walked(&mut self, span: &Range<usize>, all_fresh: bool) {
        let chunk = span.start / CHUNK_PAGES;
        let whole = span.start <= (chunk * CHUNK_PAGES).max(self.pages.start)
            && span.end >= ((chunk + 1) * CHUNK_PAGES).min(self.pages.end);
        if all_fresh && whole {
            let (at, mark) = self.of(span.start);
            if let Some(slot) = self.verified.get_mut(at) {
                *slot = mark + 1;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A copy and a journal as `copy_stale` and `crate::watch` keep them.
    struct Rig {
        pages: Range<usize>,
        copied: Vec<u64>,
        verified: Vec<u64>,
        written: BTreeMap<usize, u64>,
        marks: BTreeMap<usize, u64>,
        notes: u64,
        asked: u64,
    }

    type Walk = (Vec<Range<usize>>, usize);

    impl Rig {
        fn new(base: usize, pages: usize) -> Self {
            Rig {
                pages: base..base + pages,
                copied: vec![0; pages],
                verified: Vec::new(),
                written: BTreeMap::new(),
                marks: BTreeMap::new(),
                notes: 0,
                asked: 0,
            }
        }

        fn ask(&mut self) -> u64 {
            self.asked += 1;
            self.asked
        }

        fn write(&mut self, page: usize) {
            let asking = self.ask();
            self.notes += 1;
            self.marks.insert(page / CHUNK_PAGES, self.notes);
            self.written.insert(page, asking);
        }

        fn forget(&mut self, page: usize) {
            self.written.remove(&page);
        }

        fn refresh(&mut self, first: usize, last: usize, skip: bool) -> Walk {
            let now = self.ask();
            self.refresh_at(now, first, last, skip, |_| true)
        }

        fn refresh_at(&mut self, now: u64, first: usize, last: usize, skip: bool, whole: impl Fn(usize) -> bool) -> Walk {
            let marks: Vec<(usize, u64)> = self
                .marks
                .range(first / CHUNK_PAGES..(last + 1).div_ceil(CHUNK_PAGES))
                .map(|(&c, &m)| (c, m))
                .collect();
            let written = self.written.clone();
            let mut chunks = skip.then(|| Chunks::new(&mut self.verified, self.pages.clone(), &marks));
            let (mut runs, mut run, mut passed) = (Vec::new(), None, 0);
            for span in spans(first, last) {
                if chunks.as_ref().is_some_and(|c| c.unchanged(&span)) {
                    runs.extend(run.take().map(|a| a..span.start));
                    passed += span.len();
                    continue;
                }
                let mut all_fresh = true;
                for page in span.clone() {
                    let write = written.get(&page).copied().unwrap_or(0);
                    let at = &mut self.copied[page - self.pages.start];
                    if !fresh(*at, write) {
                        if whole(page) {
                            *at = now;
                        }
                        all_fresh &= fresh(*at, write);
                        run.get_or_insert(page);
                    } else {
                        runs.extend(run.take().map(|a| a..page));
                    }
                }
                if let Some(chunks) = chunks.as_mut() {
                    chunks.walked(&span, all_fresh);
                }
            }
            runs.extend(run.map(|a| a..last + 1));
            (runs, passed)
        }
    }

    #[test]
    fn the_switch_reads_off_alt_and_defaults_on() {
        assert_eq!(parse_mode(None), 1);
        assert_eq!(parse_mode(Some("0")), 0);
        assert_eq!(parse_mode(Some(" Off ")), 0);
        assert_eq!(parse_mode(Some("alt")), 2);
        assert_eq!(parse_mode(Some("1")), 1);
    }

    #[test]
    fn spans_are_cut_where_chunks_begin() {
        assert_eq!(spans(5, 5).collect::<Vec<_>>(), [5..6]);
        assert_eq!(spans(31, 64).collect::<Vec<_>>(), [31..32, 32..64, 64..65]);
    }

    #[test]
    fn the_first_walk_takes_all_and_the_next_passes_over_all() {
        let mut r = Rig::new(40, 100);
        assert_eq!(r.refresh(40, 139, true), (vec![40..140], 0));
        assert_eq!(r.refresh(40, 139, true), (vec![], 100));
    }

    #[test]
    fn a_write_has_its_chunk_walked_and_no_other() {
        let mut r = Rig::new(0, 128);
        r.refresh(0, 127, true);
        r.write(70);
        assert_eq!(r.refresh(0, 127, true), (vec![70..71], 96));
        assert_eq!(r.refresh(0, 127, true), (vec![], 128));
    }

    #[test]
    fn a_chunk_walked_in_part_is_not_remembered() {
        let mut r = Rig::new(0, 64);
        r.refresh(0, 39, true);
        assert_eq!(r.refresh(0, 63, true), (vec![40..64], 32));
    }

    #[test]
    fn a_page_taken_in_part_keeps_its_chunk_walked() {
        let mut r = Rig::new(0, 32);
        let now = r.ask();
        r.refresh_at(now, 0, 31, true, |p| p != 5);
        assert_eq!(r.refresh(0, 31, true), (vec![5..6], 0));
    }

    #[test]
    fn a_write_numbered_after_the_standing_asking_keeps_its_chunk_walked() {
        let mut r = Rig::new(0, 32);
        r.refresh(0, 31, true);
        let standing = r.ask();
        r.write(3);
        for _ in 0..2 {
            assert_eq!(r.refresh_at(standing, 0, 31, true, |_| true), (vec![3..4], 0));
        }
        assert_eq!(r.refresh(0, 31, true), (vec![3..4], 0));
        assert_eq!(r.refresh(0, 31, true), (vec![], 32));
    }

    #[test]
    fn a_passed_over_chunk_ends_a_run_where_it_starts() {
        let mut r = Rig::new(0, 96);
        r.refresh(32, 63, true);
        assert_eq!(r.refresh(0, 95, true), (vec![0..32, 64..96], 32));
    }

    /// Random writes, dropped journal entries (as `prune_written` and a
    /// remap do), standing askings and partial pages: the same copies are
    /// made with and without passing over chunks.
    #[test]
    fn the_same_runs_with_and_without_the_skip() {
        let (mut on, mut off) = (Rig::new(17, 300), Rig::new(17, 300));
        let mut x: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % n as u64) as usize
        };
        let (mut standing, mut passed) = (None, 0);
        for _ in 0..40_000 {
            match next(9) {
                0 | 1 => {
                    let p = 17 + next(300);
                    on.write(p);
                    off.write(p);
                }
                2 => {
                    let asking = on.ask();
                    assert_eq!(asking, off.ask());
                    standing = Some(asking);
                }
                3 => standing = None,
                4 => {
                    let p = 17 + next(300);
                    on.forget(p);
                    off.forget(p);
                }
                _ => {
                    let a = 17 + next(300);
                    let b = (a + next(200)).min(316);
                    let new = on.ask();
                    assert_eq!(new, off.ask());
                    let now = standing.unwrap_or(new);
                    let (head, tail) = (next(2) == 0, next(2) == 0);
                    let whole = move |p| !(p == a && head || p == b && tail);
                    let (runs_on, skipped) = on.refresh_at(now, a, b, true, whole);
                    let (runs_off, none) = off.refresh_at(now, a, b, false, whole);
                    assert_eq!(runs_on, runs_off);
                    assert_eq!(on.copied, off.copied);
                    assert_eq!(none, 0);
                    passed += skipped;
                }
            }
        }
        assert!(passed > 0);
    }
}
