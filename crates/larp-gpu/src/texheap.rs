//! Host textures for the textures the title places, cut from heaps that
//! stay.
//!
//! A committed texture is an allocation of the graphics kernel's on
//! Microsoft's runtime, and the title places textures by the thousand a
//! second while it streams: a capture of a drive had 171,774 of them in
//! 150 s at 0.31 ms each on the title's render thread, 72% of the time of
//! its long frames. A texture placed in a heap that
//! is there already asks the kernel for nothing.
//!
//! The heaps and their pieces are D3D12 Memory Allocator's (`d3d12ma/`,
//! built by `build.rs`), behind the functions here: heaps of [`BLOCK`]
//! bytes in two pools of the layer's, by what they may hold
//! (`d3d12ma/shim.cpp` has why the pools are the layer's and their heaps of
//! one size), and a piece taken back when the host destroys the texture
//! placed in it (the piece is the texture's private data).
//!
//! Whether a heap may be made for a texture is the budget's word
//! (`crate::cardmem::may_grow`): while the card's use with one more heap is
//! at or under the target, it may; from there a texture takes free space of
//! the heaps there are, which `crate::mips` holds free by dropping kept
//! textures. A texture that finds no room there has a heap made all the
//! same, counted: it is one the title shows. A texture larger than a heap
//! has a heap of its own, counted.
//!
//! A heap that empties is kept, up to a count (`keep_spares`, which
//! `crate::cardmem` sets by the card's room, `crate::cardmem::spare_blocks`),
//! and goes back to the driver only past it. A heap given back the moment
//! its last texture went was followed, seconds later, by a read of the
//! title's inside the range given back and a device removal; the title on
//! the console cuts its textures from ranges it owns, where a late read of
//! a texture gone finds old data and never faults. Kept heaps are counted
//! with the budget's line.
//!
//! A texture that takes 128 KiB or less at the default 64 KiB is placed
//! on 4 KiB instead where the host allows it and it then takes less
//! (`d3d12ma/shim.cpp` `on_4k`): the title streams tens of thousands of
//! textures smaller than 64 KiB, and at the default each takes that. They
//! have heaps of their own, so that their coming and going leaves the
//! larger textures' heaps whole spaces.
//! Counted with the budget's line (`crate::cardmem`).
//!
//! The layer lets a texture go only once the submissions that name
//! it have finished, so a piece is not taken again while the card may use
//! it. A piece holds what the texture before it held: the levels a
//! placement shows are uploaded before they are read
//! (`crate::texevents`).

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::{D3D12_RESOURCE_DESC, D3D12_RESOURCE_STATES, ID3D12Resource};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter, IDXGIFactory4};
use windows::core::{HRESULT, Interface};

unsafe extern "C" {
    fn larp_d3d12ma_create(device: *mut c_void, adapter: *mut c_void, block: u64, flags: u32, heaps: *mut *mut c_void) -> HRESULT;
    fn larp_d3d12ma_texture(
        heaps: *mut c_void,
        device: *mut c_void,
        desc: *const D3D12_RESOURCE_DESC,
        state: i32,
        grow: i32,
        texture: *mut *mut c_void,
        bytes: *mut u64,
        how: *mut u32,
        saved: *mut u64,
    ) -> HRESULT;
    fn larp_d3d12ma_bytes(heaps: *mut c_void, all: *mut u64, taken: *mut u64);
    fn larp_d3d12ma_blocks(heaps: *mut c_void, count: *mut u64, bytes: *mut u64, spare: *mut u64);
    fn larp_d3d12ma_spares(heaps: *mut c_void, count: u64);
    #[cfg(test)]
    fn larp_d3d12ma_info_key_equal(a: *const D3D12_RESOURCE_DESC, b: *const D3D12_RESOURCE_DESC) -> i32;
}

/// `larp_d3d12ma_create`'s flags (`d3d12ma/shim.cpp`; CNF-KittyGasm 2.1.0-beta.1).
const INFO_CACHE: u32 = 1;
const NARROW_SEARCH: u32 = 2;

/// Whether the device's answers for a description are kept by the shim,
/// and a placed texture's bytes taken from its placing
/// (`LARP_TEXTURE_ALLOC_INFO_CACHE`, default on; `0` asks the device each
/// time, as before).
pub(crate) fn info_cache() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_TEXTURE_ALLOC_INFO_CACHE", "placed textures' allocation info asked once")
}

/// Whether the allocator's worst-case search of a heap looks only at the
/// free lists that can hold a texture (`LARP_TEXHEAP_FAST_SEARCH`, default
/// on; `0` searches every list, as released). Same placements either way.
fn narrow_search() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_TEXHEAP_FAST_SEARCH", "placed textures' heap search narrowed")
}

fn allocator_flags() -> u32 {
    u32::from(info_cache()) * INFO_CACHE | u32::from(narrow_search()) * NARROW_SEARCH
}

/// Default top-tier heap size on 12+ GB cards (16/32/32/64/64 MiB pools).
pub(crate) const BLOCK: u64 = 64 << 20;
/// Top-tier heap size on <= 8 GiB DXGI local budget cards (8/16/16/32/32 MiB pools).
const BLOCK_LOW_VRAM: u64 = 32 << 20;
/// DXGI local budget threshold below which smaller pools are used.
/// Conservative by design: DXGI budget can sit below physical VRAM when other
/// processes share the adapter, which is exactly when tighter blocks help most.
const LOW_VRAM_BUDGET: u64 = 8 << 30;

static ACTIVE_BLOCK: OnceLock<u64> = OnceLock::new();

fn select_block_size(override_mb: Option<&str>, budget: Option<u64>) -> u64 {
    if let Some(raw) = override_mb
        && let Ok(mb) = raw.trim().parse::<u64>()
        && (8..=256).contains(&mb)
    {
        return mb << 20;
    }
    if budget.is_some_and(|b| b <= LOW_VRAM_BUDGET) {
        BLOCK_LOW_VRAM
    } else {
        BLOCK
    }
}

pub(crate) fn block_size(host: &crate::host::Host) -> u64 {
    *ACTIVE_BLOCK.get_or_init(|| {
        let env = std::env::var("LARP_TEX_BLOCK_MB").ok();
        let budget = host.video_memory().map(|[b, ..]| b);
        select_block_size(env.as_deref(), budget)
    })
}

/// The allocator and its pools (the shim's `Heaps`), kept for the run.
struct Allocator(*mut c_void);
// SAFETY: D3D12 Memory Allocator's allocator is made for use from any
// thread (its own locks).
unsafe impl Send for Allocator {}
// SAFETY: as above.
unsafe impl Sync for Allocator {}

/// The base rest after a failed allocator make. Repeated failures back off
/// exponentially, so a permanent failure cannot make the render thread
/// contend on the allocator mutex every second.
const RETRY_AFTER_MS: u64 = 1000;
/// Stop increasing the rest after one minute.
const MAX_RETRY_AFTER_MS: u64 = 60_000;

/// The delay after consecutive failed makes.
fn retry_delay_ms(failures: u32) -> u64 {
    let shift = failures.saturating_sub(1).min(6);
    RETRY_AFTER_MS
        .saturating_mul(1u64 << shift)
        .min(MAX_RETRY_AFTER_MS)
}

/// Whether a make may be tried at now_ms, the last failure at last_fail_ms
/// (0: never failed).
fn retry_due(last_fail_ms: u64, failures: u32, now_ms: u64) -> bool {
    last_fail_ms == 0 || now_ms.saturating_sub(last_fail_ms) >= retry_delay_ms(failures)
}

/// Owns the reservation while slow host calls run without the mutex.
/// Releases it even if allocator creation unwinds.
struct MakingGuard<'a>(&'a std::sync::Mutex<bool>);

impl Drop for MakingGuard<'_> {
    fn drop(&mut self) {
        let mut making = self.0.lock().unwrap_or_else(|error| error.into_inner());
        *making = false;
    }
}

/// The allocator cell: one make at a time; placements that find a make in
/// progress return None instead of waiting. Failed makes use an exponential
/// cooldown from one second to one minute.
struct AllocatorCell {
    allocator: OnceLock<Allocator>,
    making: std::sync::Mutex<bool>,
    last_fail_ms: AtomicU64,
    failures: std::sync::atomic::AtomicU32,
}

impl AllocatorCell {
    const fn new() -> Self {
        Self {
            allocator: OnceLock::new(),
            making: std::sync::Mutex::new(false),
            last_fail_ms: AtomicU64::new(0),
            failures: std::sync::atomic::AtomicU32::new(0),
        }
    }

    fn get(&self) -> Option<&Allocator> {
        self.allocator.get()
    }

    /// The allocator, if it is already made or can be made without blocking
    /// a placement on another thread's slow factory/device/allocator work.
    fn get_or_make(
        &self,
        now: impl Fn() -> u64,
        make: impl FnOnce() -> Option<Allocator>,
    ) -> Option<&Allocator> {
        if let Some(a) = self.get() {
            return Some(a);
        }
        let now_ms = now();
        if !retry_due(
            self.last_fail_ms.load(Ordering::Acquire),
            self.failures.load(Ordering::Relaxed),
            now_ms,
        ) {
            return None;
        }
        let mut making = match self.making.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::WouldBlock) => return None,
            Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
        };
        if *making {
            return None;
        }
        *making = true;
        drop(making);
        let _making = MakingGuard(&self.making);
        if let Some(a) = self.get() {
            return Some(a);
        }
        if !retry_due(
            self.last_fail_ms.load(Ordering::Acquire),
            self.failures.load(Ordering::Relaxed),
            now(),
        ) {
            return None;
        }
        match make() {
            Some(a) => {
                self.failures.store(0, Ordering::Relaxed);
                self.last_fail_ms.store(0, Ordering::Release);
                let _ = self.allocator.set(a);
                self.get()
            }
            None => {
                let _ =
                    self.failures
                        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |failures| {
                            Some(failures.saturating_add(1))
                        });
                self.last_fail_ms.store(now().max(1), Ordering::Release);
                None
            }
        }
    }
}

static ALLOCATOR: AllocatorCell = AllocatorCell::new();
/// Whether the process-lifetime allocator has been published. False while a
/// make is in flight or the retry backoff is active.
pub(crate) fn allocator_ready() -> bool {
    ALLOCATOR.get().is_some()
}


/// How many empty heaps each pool keeps, as last said by [`keep_spares`];
/// the allocator takes it at its making, which may come after the first
/// word.
static SPARES: AtomicU64 = AtomicU64::new(crate::cardmem::SPARES_TIGHT as u64);

fn allocator(host: &crate::host::Host) -> Option<&'static Allocator> {
    ALLOCATOR.get_or_make(crate::host::now_ms, || {
        let block = block_size(host);
        // SAFETY: plain queries and object creation; the allocator
        // holds the device and the adapter it is given.
        let made = unsafe {
            (|| -> windows::core::Result<Allocator> {
                let adapter: IDXGIAdapter = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))?
                    .EnumAdapterByLuid(host.device.GetAdapterLuid())?;
                let mut allocator = std::ptr::null_mut();
                larp_d3d12ma_create(host.device.as_raw(), adapter.as_raw(), block, allocator_flags(), &mut allocator)
                    .ok()?;
                larp_d3d12ma_spares(allocator, SPARES.load(Ordering::Relaxed));
                Ok(Allocator(allocator))
            })()
        };
        match made {
            Ok(allocator) => {
                tracing::info!(
                    "placed textures: host textures cut from D3D12 Memory Allocator's size-segregated pools \
                     (top block {} MB, med {} MB, tiny {} MB), a heap made while the card's budget allows",
                    block >> 20,
                    (block / 2) >> 20,
                    (block / 4) >> 20
                );
                Some(allocator)
            }
            Err(e) => {
                tracing::error!(error = %e, "placed textures: allocator unavailable, will retry after backoff");
                None
            }
        }
    })
}

/// A host texture of `desc` (the host's layout) in `state`, placed in a
/// piece of a heap of the allocator's (module comment: whether one may be
/// made for it), and the bytes it was placed in (the device's size for the
/// description it was placed with). `None`, said once, if the allocator or
/// the host refuses it.
#[track_caller]
pub(crate) fn texture(
    host: &crate::host::Host,
    desc: *const D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
) -> Option<(ID3D12Resource, u64)> {
    let allocator = allocator(host)?;
    let mut texture = std::ptr::null_mut();
    let (mut bytes, mut how, mut saved) = (0u64, 0u32, 0u64);
    let grow = crate::cardmem::may_grow(block_size(host));
    // SAFETY: the allocator and the device are live; `desc` is a whole
    // description the caller holds; the out pointers are ours.
    let made = unsafe {
        larp_d3d12ma_texture(
            allocator.0,
            host.device.as_raw(),
            desc,
            state.0,
            grow.into(),
            &mut texture,
            &mut bytes,
            &mut how,
            &mut saved,
        )
    };
    if made.is_err() || texture.is_null() {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::error!(
                error = %windows::core::Error::from(made),
                bytes,
                "placed textures: a host texture could not be placed in a heap: none is made (said once)"
            );
        });
        return None;
    }
    match how & 3 {
        1 => crate::cardmem::add(crate::cardmem::PAST_TARGET, 1),
        2 => crate::cardmem::add(crate::cardmem::OWN_HEAP, 1),
        _ => {}
    }
    crate::cardmem::add(crate::cardmem::PLACED, 1);
    if how & 4 != 0 {
        crate::cardmem::add(crate::cardmem::PLACED_SMALL, 1);
        crate::cardmem::add(crate::cardmem::PLACED_SMALL_SAVED, saved);
    }
    crate::made::at("texture placed in a heap", bytes);
    // SAFETY: a reference the call gave us.
    Some((unsafe { ID3D12Resource::from_raw(texture) }, bytes))
}

/// The bytes of the heaps on the card and, of them, those in pieces taken
/// (the allocator's own counts); `None` before the first texture. A piece
/// given back is free space of its heap, for the next texture: the heap
/// itself goes back to the system only when it is empty, so letting
/// textures go lowers the second figure and, as a rule, not the card's
/// memory in use.
pub(crate) fn bytes() -> Option<[u64; 2]> {
    let allocator = ALLOCATOR.get()?;
    let (mut heaps, mut taken) = (0u64, 0u64);
    // SAFETY: the allocator is live for the run; the out pointers are ours.
    unsafe { larp_d3d12ma_bytes(allocator.0, &mut heaps, &mut taken) };
    Some([heaps, taken])
}

/// The pools' heaps, their count and bytes, the bytes of all the
/// allocator's heaps (the rest are heaps of one texture), and how many of
/// the pools' heaps are empty and kept; `None` before the first texture. A
/// pass over the heaps: for a line, not a frame.
pub(crate) fn blocks() -> Option<[u64; 4]> {
    let allocator = ALLOCATOR.get()?;
    let (mut count, mut pooled, mut spare, mut all, mut taken) = (0u64, 0u64, 0u64, 0u64, 0u64);
    // SAFETY: the allocator is live for the run; the out pointers are ours.
    unsafe {
        larp_d3d12ma_blocks(allocator.0, &mut count, &mut pooled, &mut spare);
        larp_d3d12ma_bytes(allocator.0, &mut all, &mut taken);
    }
    Some([count, pooled, all, spare])
}

/// Says how many empty heaps each of the pools keeps; the empty ones past
/// it go back to the driver now, and the allocator gives back no heap of
/// the pools that empties while there are no more than that. The number is
/// `crate::cardmem::spare_blocks`'s. Said once a frame, and passed on to
/// the pools only when it changes: their locks are not taken every frame.
pub(crate) fn keep_spares(count: usize) {
    if SPARES.swap(count as u64, Ordering::Relaxed) == count as u64 {
        return;
    }
    let Some(allocator) = ALLOCATOR.get() else { return };
    // SAFETY: the allocator is live for the run.
    unsafe { larp_d3d12ma_spares(allocator.0, count as u64) };
}

#[cfg(test)]
mod tests {
    use super::{BLOCK, BLOCK_LOW_VRAM, LOW_VRAM_BUDGET, select_block_size};

    /// CNF-KittyGasm 2.1.0-beta.1's test: a field left out of the shim's
    /// key would hand one description another's size.
    #[test]
    fn every_field_of_a_description_is_in_its_key() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_BC7_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};
        let base = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Alignment: 0,
            Width: 512,
            Height: 256,
            DepthOrArraySize: 1,
            MipLevels: 10,
            Format: DXGI_FORMAT_BC7_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            Flags: D3D12_RESOURCE_FLAG_NONE,
        };
        let equal = |a: &D3D12_RESOURCE_DESC, b: &D3D12_RESOURCE_DESC| {
            // SAFETY: two whole descriptions.
            unsafe { super::larp_d3d12ma_info_key_equal(a, b) == 1 }
        };
        assert!(equal(&base, &base.clone()));
        let changes: [fn(&mut D3D12_RESOURCE_DESC); 11] = [
            |d| d.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE3D,
            |d| d.Alignment = 4096,
            |d| d.Width = 1024,
            |d| d.Height = 512,
            |d| d.DepthOrArraySize = 6,
            |d| d.MipLevels = 9,
            |d| d.Format = DXGI_FORMAT_R8G8B8A8_UNORM,
            |d| d.SampleDesc.Count = 4,
            |d| d.SampleDesc.Quality = 1,
            |d| d.Layout = D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE,
            |d| d.Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        ];
        for (i, change) in changes.iter().enumerate() {
            let mut other = base;
            change(&mut other);
            assert!(!equal(&base, &other), "field {i}");
        }
    }

    const SMALL_MOST: u64 = 128 << 10;
    const MEDIUM_MOST: u64 = 1 << 20;
    const LARGE_MOST: u64 = 4 << 20;
    const XLARGE_MOST: u64 = 16 << 20;

    /// Mirrors `d3d12ma/shim.cpp` pool block sizing (`[med, rt, tiny, large, xlarge]`).
    fn pool_blocks(block: u64) -> [u64; 5] {
        let tiny = if block >= (16 << 20) { block / 4 } else { block };
        let med = if block >= (16 << 20) { block / 2 } else { block };
        [med, block, tiny, med, block]
    }

    /// Mirrors `d3d12ma/shim.cpp` `place()` routing (`None` = committed heap).
    fn route(size: u64, is_target: bool, on_small: bool, block: u64) -> Option<usize> {
        let committed_over = if is_target { block } else { block.min(XLARGE_MOST) };
        if size > committed_over {
            return None;
        }
        Some(if is_target {
            1
        } else if on_small {
            2
        } else if size <= MEDIUM_MOST {
            0
        } else if size <= LARGE_MOST {
            3
        } else {
            4
        })
    }

    #[test]
    fn block_size_transitions_at_8gib_dxgi_budget() {
        assert_eq!(select_block_size(None, Some(6 << 30)), BLOCK_LOW_VRAM);
        assert_eq!(select_block_size(None, Some(LOW_VRAM_BUDGET)), BLOCK_LOW_VRAM);
        assert_eq!(select_block_size(None, Some(LOW_VRAM_BUDGET + 1)), BLOCK);
        assert_eq!(select_block_size(None, Some(12 << 30)), BLOCK);
        assert_eq!(select_block_size(None, None), BLOCK);
    }

    #[test]
    fn block_size_override_validates_8_to_256_mib() {
        assert_eq!(select_block_size(Some("8"), Some(16 << 30)), 8 << 20);
        assert_eq!(select_block_size(Some("256"), Some(6 << 30)), 256 << 20);
        assert_eq!(select_block_size(Some("7"), Some(6 << 30)), BLOCK_LOW_VRAM);
        assert_eq!(select_block_size(Some("257"), Some(16 << 30)), BLOCK);
        assert_eq!(select_block_size(Some("bad"), Some(6 << 30)), BLOCK_LOW_VRAM);
    }

    #[test]
    fn pool_routing_and_block_fit_at_all_boundaries() {
        for block in [8 << 20, BLOCK_LOW_VRAM, BLOCK] {
            let blocks = pool_blocks(block);
            // 128 KiB boundary: 4 KiB-aligned small pool vs 64 KiB-aligned medium pool.
            assert_eq!(route(SMALL_MOST, false, true, block), Some(2));
            assert!(SMALL_MOST <= blocks[2]);
            assert_eq!(route(SMALL_MOST + 1, false, false, block), Some(0));
            // 1 MiB boundary: medium [0] vs large [3].
            assert_eq!(route(MEDIUM_MOST, false, false, block), Some(0));
            assert!(MEDIUM_MOST <= blocks[0]);
            assert_eq!(route(MEDIUM_MOST + 1, false, false, block), Some(3));
            // 4 MiB boundary: large [3] vs xlarge [4].
            assert_eq!(route(LARGE_MOST, false, false, block), Some(3));
            assert!(LARGE_MOST <= blocks[3]);
            assert_eq!(route(LARGE_MOST + 1, false, false, block), Some(4));
            // 16 MiB boundary (or block when block < 16 MiB): xlarge [4] vs committed.
            let non_rt_cap = block.min(XLARGE_MOST);
            assert_eq!(route(non_rt_cap, false, false, block), Some(4));
            assert!(non_rt_cap <= blocks[4]);
            assert_eq!(route(non_rt_cap + 1, false, false, block), None);
            // RT/DS targets route to pool [1] up to `block`, committed above.
            assert_eq!(route(block, true, false, block), Some(1));
            assert_eq!(route(block + 1, true, false, block), None);
        }
        assert_eq!(pool_blocks(BLOCK_LOW_VRAM), [16 << 20, 32 << 20, 8 << 20, 16 << 20, 32 << 20]);
        assert_eq!(pool_blocks(BLOCK), [32 << 20, 64 << 20, 16 << 20, 32 << 20, 64 << 20]);
    }
}

#[cfg(test)]
mod stability_tests {
    use super::*;
    #[test]
    fn transient_allocator_failure_recovers_after_backoff() {
        let cell = AllocatorCell::new();
        assert!(cell.get_or_make(|| 42, || None).is_none());
        assert!(cell.get_or_make(|| 43, || panic!("too early")).is_none());
        assert!(cell.get_or_make(|| 1042, || Some(Allocator(std::ptr::null_mut()))).is_some());
        assert!(cell.get_or_make(|| 1043, || panic!("already published")).is_some());
        assert_eq!(retry_delay_ms(30), 60_000);
    }
}
