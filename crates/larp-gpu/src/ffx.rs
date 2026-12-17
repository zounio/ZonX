//! AMD's FidelityFX runtime on the host: the loader
//! `amd_fidelityfx_loader_dx12.dll` and the effect libraries beside it
//! (`amd_fidelityfx_upscaler_dx12.dll`, `amd_fidelityfx_framegeneration_dx12.dll`),
//! from the folder `LARP_FSR_PATH` names. FSR upscaling ([`crate::dlss`])
//! and FSR frame generation ([`crate::dlssfg`]) call it through [`api`].
//!
//! The runtime is loaded and called by function pointer, not linked:
//! nothing of AMD's is part of this program. Its API is the public one of
//! the SDK's headers (`ffx_api.h`, `dx12/ffx_api_dx12.h`, `ffx_upscale.h`,
//! `ffx_framegeneration.h`): five calls taking chains of descriptions, each
//! headed by its type and the next in the chain. The loader picks, for each
//! effect, the newest version the device has (FSR 4 on the AMD cards that
//! have it, else FSR 3.1); [`prepare`] says which versions it offers.
//!
//! A second runtime of the same API is DittoSR ([`Library::Ditto`]): one
//! DLL, `amd_fidelityfx_dx12.dll` of its build, from the folder
//! `LARP_DITTOSR_PATH` names, else `dittosr\` beside `larp.exe`. It answers
//! the upscaler itself and, with `frame_gen=1` in the `dittosr.ini` beside
//! it, frame generation with a context of its own (prepare and dispatch
//! alone, as [`crate::fsrfg`] drives it). Without AMD's DLL beside it (as
//! `amd_fidelityfx_dx12.orig.dll`) it is DittoSR alone. Its menu and its
//! keys are left off in that ini (`menu_key=0`: no hook of the swap chain or
//! the queues; `reload_key=0`, `toggle_key=0`: F9 and F10 are the layer's).

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::core::Interface;

/// `ffxReturnCode_t` values (`FfxApiReturnCodes`).
pub const OK: u32 = 0;
pub const ERROR: u32 = 1;
pub const UNKNOWN_DESCTYPE: u32 = 2;
pub const PARAMETER: u32 = 6;

/// Description types (`ffx_api.h`, `ffx_api_dx12.h`, `ffx_upscale.h`,
/// `ffx_framegeneration.h`).
pub const QUERY_GET_VERSIONS: u64 = 4;
/// `FFX_API_DESC_TYPE_OVERRIDE_VERSION` (`ffxOverrideVersion`): chained to a
/// creation, it pins the effect to one version id of [`versions`].
pub const OVERRIDE_VERSION: u64 = 5;
pub const QUERY_GET_PROVIDER_VERSION: u64 = 6;
pub const CREATE_BACKEND_DX12: u64 = 0x0000_0002;
pub const CREATE_UPSCALE: u64 = 0x0001_0000;
pub const DISPATCH_UPSCALE: u64 = 0x0001_0001;
pub const QUERY_UPSCALE_JITTER_PHASE_COUNT: u64 = 0x0001_0004;
pub const QUERY_UPSCALE_JITTER_OFFSET: u64 = 0x0001_0005;
pub const DISPATCH_UPSCALE_GENERATEREACTIVEMASK: u64 = 0x0001_0006;
pub const QUERY_UPSCALE_GPU_MEMORY: u64 = 0x0001_0008;
pub const CREATE_UPSCALE_VERSION: u64 = 0x0001_000B;
pub const CREATE_FRAMEGENERATION: u64 = 0x0002_0001;
pub const CONFIGURE_FRAMEGENERATION: u64 = 0x0002_0002;
pub const DISPATCH_FRAMEGENERATION: u64 = 0x0002_0003;
pub const DISPATCH_FRAMEGENERATION_PREPARE: u64 = 0x0002_0004;
pub const DISPATCH_FRAMEGENERATION_PREPARE_CAMERAINFO: u64 = 0x0002_000A;
pub const QUERY_FRAMEGENERATION_GPU_MEMORY_USAGE: u64 = 0x0002_0007;
pub const DISPATCH_FRAMEGENERATION_PREPARE_V2: u64 = 0x0002_000C;
pub const CREATE_FRAMEGENERATION_VERSION: u64 = 0x0002_000E;

/// `FfxApiResourceState`: the state a resource named in a description is
/// in, and is left in, around the call that records with it.
pub const STATE_UNORDERED_ACCESS: u32 = 1 << 1;
pub const STATE_COPY_SOURCE: u32 = 1 << 4;
pub const STATE_COMPUTE_READ: u32 = 1 << 2;
pub const STATE_PIXEL_COMPUTE_READ: u32 = (1 << 3) | (1 << 2);

/// `ffxOverrideVersion`: forces a specific FidelityFX provider version ID
/// (e.g. forcing FSR 3.1.x on RDNA 4 via `LARP_FSR_VERSION=3`).
#[repr(C)]
pub struct OverrideVersion {
    pub header: Header,
    pub version_id: u64,
}

/// `FfxApiResourceDescription`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ResourceDescription {
    pub kind: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub mip_count: u32,
    pub flags: u32,
    pub usage: u32,
}

/// `FfxApiResource`: a resource named in a description.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Resource {
    pub resource: *mut c_void,
    pub description: ResourceDescription,
    pub state: u32,
}

impl Resource {
    /// None named.
    pub const NONE: Resource = Resource {
        resource: std::ptr::null_mut(),
        description: ResourceDescription { kind: 0, format: 0, width: 0, height: 0, depth: 0, mip_count: 0, flags: 0, usage: 0 },
        state: 0,
    };
}

/// `ffxApiGetSurfaceFormatDX12`: a DXGI format as the runtime names it
/// (0, unknown, for the ones it has none for).
pub fn surface_format(format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT) -> u32 {
    use windows::Win32::Graphics::Dxgi::Common::*;
    match format {
        DXGI_FORMAT_R32G32B32A32_TYPELESS => 1,
        DXGI_FORMAT_R32G32B32A32_UINT => 2,
        DXGI_FORMAT_R32G32B32A32_FLOAT => 3,
        DXGI_FORMAT_R16G16B16A16_FLOAT => 4,
        DXGI_FORMAT_R32G32B32_FLOAT => 5,
        DXGI_FORMAT_R32G32_FLOAT => 6,
        DXGI_FORMAT_X32_TYPELESS_G8X24_UINT | DXGI_FORMAT_X24_TYPELESS_G8_UINT | DXGI_FORMAT_R8_UINT => 7,
        DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24_UNORM_X8_TYPELESS | DXGI_FORMAT_R32_UINT => 8,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => 9,
        DXGI_FORMAT_R8G8B8A8_UNORM => 10,
        DXGI_FORMAT_R8G8B8A8_SNORM => 11,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => 12,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => 13,
        DXGI_FORMAT_B8G8R8A8_UNORM => 14,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => 15,
        DXGI_FORMAT_R11G11B10_FLOAT => 16,
        DXGI_FORMAT_R10G10B10A2_UNORM => 17,
        DXGI_FORMAT_R16G16_FLOAT => 18,
        DXGI_FORMAT_R16G16_UINT => 19,
        DXGI_FORMAT_R16G16_SINT => 20,
        DXGI_FORMAT_R16_FLOAT => 21,
        DXGI_FORMAT_R16_UINT => 22,
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_UNORM => 23,
        DXGI_FORMAT_R16_SNORM => 24,
        DXGI_FORMAT_R8_UNORM | DXGI_FORMAT_A8_UNORM => 25,
        DXGI_FORMAT_R8G8_UNORM => 26,
        DXGI_FORMAT_R8G8_UINT => 27,
        DXGI_FORMAT_R32G8X24_TYPELESS
        | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
        | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
        | DXGI_FORMAT_D32_FLOAT
        | DXGI_FORMAT_R32_FLOAT => 28,
        DXGI_FORMAT_R9G9B9E5_SHAREDEXP => 29,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => 30,
        DXGI_FORMAT_R32G32_TYPELESS => 31,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => 32,
        DXGI_FORMAT_R16G16_TYPELESS => 33,
        DXGI_FORMAT_R16_TYPELESS => 34,
        DXGI_FORMAT_R8_TYPELESS => 35,
        DXGI_FORMAT_R8G8_TYPELESS => 36,
        DXGI_FORMAT_R32_TYPELESS => 37,
        DXGI_FORMAT_R8_SNORM => 39,
        _ => 0,
    }
}

/// The binding selects the typed view of a typeless input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// Colour, a mask, the exposure or an output.
    Color,
    Depth,
    MotionVectors,
}

/// The typed `FfxApiSurfaceFormat`s of the DXGI formats that can view a
/// texture of the typeless `format`, the one the runtime makes its own view
/// in first (float for channels of 16 and 32 bits, else normalized; the
/// depth of a depth-stencil texture); empty for a format that is not one of
/// the typeless ones [`surface_format`] names.
fn typed_views(format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT) -> &'static [u32] {
    use windows::Win32::Graphics::Dxgi::Common::*;
    match format {
        // FLOAT, UINT.
        DXGI_FORMAT_R32G32B32A32_TYPELESS => &[3, 2],
        // FLOAT.
        DXGI_FORMAT_R16G16B16A16_TYPELESS => &[4],
        // FLOAT.
        DXGI_FORMAT_R32G32_TYPELESS => &[6],
        // The depth (R32_FLOAT), the stencil (R8_UINT).
        DXGI_FORMAT_R32G8X24_TYPELESS => &[28, 7],
        // The depth (R32_UINT, as the runtime names D24), the stencil (R8_UINT).
        DXGI_FORMAT_R24G8_TYPELESS => &[8, 7],
        // UNORM, SNORM, SRGB.
        DXGI_FORMAT_R8G8B8A8_TYPELESS => &[10, 11, 12],
        // UNORM, SRGB.
        DXGI_FORMAT_B8G8R8A8_TYPELESS => &[14, 15],
        // UNORM.
        DXGI_FORMAT_R10G10B10A2_TYPELESS => &[17],
        // FLOAT, UINT, SINT.
        DXGI_FORMAT_R16G16_TYPELESS => &[18, 19, 20],
        // FLOAT, UINT, UNORM, SNORM.
        DXGI_FORMAT_R16_TYPELESS => &[21, 22, 23, 24],
        // UNORM, UINT, SNORM.
        DXGI_FORMAT_R8_TYPELESS => &[25, 7, 39],
        // UNORM, UINT.
        DXGI_FORMAT_R8G8_TYPELESS => &[26, 27],
        // FLOAT, UINT.
        DXGI_FORMAT_R32_TYPELESS => &[28, 8],
        _ => &[],
    }
}

/// The `FfxApiSurfaceFormat` a description names for a host texture of
/// `host_format` that the title described as `title_ffx_format` (0: none)
/// and the runtime reads in `slot`.
///
/// A typeless texture does not say how its bits are read, so the title's
/// format is taken when it is a typed view of the same typeless family (a
/// mask in `R8_TYPELESS` read as `R8_UNORM`). A typed host format is kept
/// whatever the title named: the host texture can stand in for a format of
/// another layout (`R16G16B16A16_FLOAT` for `R9G9B9E5_SHAREDEXP`), and the
/// runtime must read what the texture holds.
///
/// Depth and motion vectors never stay typeless. The vectors without a
/// usable title format are the family's float view. A depth is its family's
/// depth view, not a stencil one, also where the title's format or the host
/// format names the stencil plane.
pub(crate) fn resolve_typeless_format(
    host_format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT,
    title_ffx_format: u32,
    slot: Slot,
) -> u32 {
    use windows::Win32::Graphics::Dxgi::Common::*;
    const R32_UINT: u32 = 8;
    const R16_FLOAT: u32 = 21;
    const R16_UNORM: u32 = 23;
    const R32_FLOAT: u32 = 28;
    if slot == Slot::Depth {
        match host_format {
            DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_X32_TYPELESS_G8X24_UINT | DXGI_FORMAT_R32_TYPELESS => {
                return R32_FLOAT;
            }
            DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_X24_TYPELESS_G8_UINT => return R32_UINT,
            // `D16_UNORM` is the family's one depth format; a depth a shader
            // wrote can be a half float.
            DXGI_FORMAT_R16_TYPELESS => {
                return if title_ffx_format == R16_FLOAT { R16_FLOAT } else { R16_UNORM };
            }
            _ => {}
        }
    }
    let views = typed_views(host_format);
    if views.contains(&title_ffx_format) {
        return title_ffx_format;
    }
    match (slot, views) {
        (Slot::Depth | Slot::MotionVectors, [first, ..]) => *first,
        _ => surface_format(host_format),
    }
}

/// `FfxApiResourceUsage` bits.
const USAGE_UAV: u32 = 1 << 1;
const USAGE_DEPTH_TARGET: u32 = 1 << 2;
const USAGE_STENCIL_TARGET: u32 = 1 << 5;

/// The `FfxApiResourceUsage` of a host texture of `format` made with
/// `flags`. A typeless texture made to be a depth-stencil target is one,
/// with a stencil when its family has one.
pub(crate) fn resource_usage(
    format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT,
    flags: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_FLAGS,
) -> u32 {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
    };
    use windows::Win32::Graphics::Dxgi::Common::*;
    let depth_stencil = flags.contains(D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
    let mut usage = match format {
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_D32_FLOAT => USAGE_DEPTH_TARGET,
        DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_D32_FLOAT_S8X24_UINT => USAGE_DEPTH_TARGET | USAGE_STENCIL_TARGET,
        DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_R32G8X24_TYPELESS if depth_stencil => {
            USAGE_DEPTH_TARGET | USAGE_STENCIL_TARGET
        }
        _ if depth_stencil => USAGE_DEPTH_TARGET,
        _ => 0,
    };
    if flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) {
        usage |= USAGE_UAV;
    }
    usage
}

/// `ffxApiGetResourceDX12`: a texture of the host device in `state`, as a
/// description names it.
pub fn resource(texture: &windows::Win32::Graphics::Direct3D12::ID3D12Resource, state: u32) -> Resource {
    resource_with_format(texture, state, 0, Slot::Color)
}

/// [`resource`], read in `slot`, with the format the title's own description
/// named for it (`FfxApiSurfaceFormat`, 0: none), taken as
/// [`resolve_typeless_format`] says.
pub(crate) fn resource_with_format(
    texture: &windows::Win32::Graphics::Direct3D12::ID3D12Resource,
    state: u32,
    title_ffx_format: u32,
    slot: Slot,
) -> Resource {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_RESOURCE_DIMENSION_TEXTURE1D, D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_DIMENSION_TEXTURE3D,
    };
    // SAFETY: a live resource.
    let desc = unsafe { texture.GetDesc() };
    // `FfxApiResourceType` (`ffxApiGetResourceDX12`): buffer 0, 1D 1, 2D 2,
    // cube 3 (a 2D texture of six layers), 3D 4.
    let kind = match (desc.Dimension, desc.DepthOrArraySize) {
        (D3D12_RESOURCE_DIMENSION_TEXTURE1D, _) => 1,
        (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 6) => 3,
        (D3D12_RESOURCE_DIMENSION_TEXTURE2D, _) => 2,
        (D3D12_RESOURCE_DIMENSION_TEXTURE3D, _) => 4,
        _ => 0,
    };
    Resource {
        resource: texture.as_raw(),
        description: ResourceDescription {
            kind,
            format: resolve_typeless_format(desc.Format, title_ffx_format, slot),
            width: desc.Width as u32,
            height: desc.Height,
            depth: u32::from(desc.DepthOrArraySize),
            mip_count: u32::from(desc.MipLevels),
            flags: 0,
            usage: resource_usage(desc.Format, desc.Flags),
        },
        state,
    }
}

pub(crate) const DEFAULT_FRAME_MS: f32 = 16.667;
/// The range a usable frame time is clamped to, in milliseconds.
pub(crate) const MIN_FRAME_MS: f32 = 0.1;
pub(crate) const MAX_FRAME_MS: f32 = 250.0;

// The sanitizers below give the value a description carries and whether the
// input was malformed (non-finite, or of a sign no camera has), so a caller
// can warn once. A value the title leaves unset by convention maps to the
// same default without that flag.

/// Jitter in render pixels: a non-finite component is 0.
pub(crate) fn sanitize_jitter(jitter: [f32; 2]) -> ([f32; 2], bool) {
    let odd = jitter.iter().any(|v| !v.is_finite());
    (jitter.map(|v| if v.is_finite() { v } else { 0.0 }), odd)
}

/// The motion vectors' scale: a component of 0 (unset) or non-finite is 1.
pub(crate) fn sanitize_motion_scale(scale: [f32; 2]) -> ([f32; 2], bool) {
    let odd = scale.iter().any(|v| !v.is_finite());
    (scale.map(|v| if v == 0.0 || !v.is_finite() { 1.0 } else { v }), odd)
}

/// The pre-exposure where the upscaler can use it (finite and above 0),
/// else 1; 0 is the title's unset.
pub(crate) fn sanitize_pre_exposure(v: f32) -> (f32, bool) {
    let odd = !v.is_finite() || v < 0.0;
    (if v.is_finite() && v > 0.0 { v } else { 1.0 }, odd)
}

/// The frame time in milliseconds: clamped to [`MIN_FRAME_MS`]..=
/// [`MAX_FRAME_MS`] when positive and finite, else [`DEFAULT_FRAME_MS`].
pub(crate) fn sanitize_frame_ms(v: f32) -> (f32, bool) {
    let odd = !v.is_finite() || v <= 0.0;
    (if odd { DEFAULT_FRAME_MS } else { v.clamp(MIN_FRAME_MS, MAX_FRAME_MS) }, odd)
}

/// Whether a context was made for a depth buffer with an infinite far plane
/// (`FFX_UPSCALE_ENABLE_DEPTH_INFINITE`,
/// `FFX_FRAMEGENERATION_ENABLE_DEPTH_INFINITE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FarPlane {
    Finite,
    Infinite,
}

/// The near plane given when the title's is not usable.
const DEFAULT_NEAR: f32 = 0.1;

/// The camera's two plane distances in the title's order, made ones the
/// runtime can turn into a depth transform.
///
/// The runtime takes the nearer of the two as the near plane whatever their
/// order, and picks the transform by the context's flags alone, never by the
/// distances. A context made without the infinite flag divides by
/// `far - near` and by `near / (far - near)`: the planes must be above 0 and
/// differ, and a far plane of `+inf` or `f32::MAX` loses the second term, so
/// the sky's view depth is a division by 0. Such a far plane is therefore
/// given to it as `near / f32::EPSILON`, which makes its transform the
/// infinite one. A context made with the flag reads the near plane alone and
/// is given `f32::MAX`.
///
/// An infinite far plane is no malformed one. A plane that is 0, negative,
/// `-inf` or `NaN`, two equal ones and two infinite ones are: the plane that
/// is left stands for the far one, with [`DEFAULT_NEAR`] as the near, unless
/// it is no farther than that.
pub(crate) fn sanitize_camera_planes(planes: [f32; 2], far_plane: FarPlane) -> ([f32; 2], bool) {
    let infinite = |v: f32| v >= f32::MAX;
    let distance = |v: f32| v > 0.0 && v < f32::MAX;
    let farthest = |near: f32| match far_plane {
        FarPlane::Infinite => f32::MAX,
        FarPlane::Finite => (near / f32::EPSILON).min(f32::MAX),
    };
    let other = |left: f32| if left > DEFAULT_NEAR { DEFAULT_NEAR } else { farthest(left) };
    let [a, b] = planes;
    match (distance(a), distance(b)) {
        (true, true) if a != b => ([a, b], false),
        (true, false) if infinite(b) => ([a, farthest(a)], false),
        (false, true) if infinite(a) => ([farthest(b), b], false),
        (true, _) => ([a, other(a)], true),
        (false, true) => ([other(b), b], true),
        (false, false) if infinite(a) && !infinite(b) => ([farthest(DEFAULT_NEAR), DEFAULT_NEAR], true),
        (false, false) => ([DEFAULT_NEAR, farthest(DEFAULT_NEAR)], true),
    }
}

/// The vertical field of view in radians: 1 unless positive and finite.
pub(crate) fn sanitize_fov(v: f32) -> (f32, bool) {
    let odd = !v.is_finite() || v <= 0.0;
    (if odd { 1.0 } else { v }, odd)
}

/// The world's units per meter: 1 unless finite and not negative.
pub(crate) fn sanitize_meters(v: f32) -> (f32, bool) {
    let odd = !v.is_finite() || v < 0.0;
    (if odd { 1.0 } else { v }, odd)
}

/// A provider's version name (`3.1.6`) as numbers to order by; a part that
/// does not start with a digit is 0.
pub(crate) fn parse_version_tuple(name: &str) -> Vec<u32> {
    name.trim()
        .split('.')
        .map(|part| part.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(0))
        .collect()
}

/// Whether the offered version name is the requested one, or starts with it
/// and a dot (`3.1` names `3.1.6`, not `3.10.0`); case is ignored.
pub(crate) fn version_matches(requested: &str, offered: &str) -> bool {
    let req = requested.trim();
    let off = offered.trim();
    if req.is_empty() {
        return false;
    }
    off.eq_ignore_ascii_case(req)
        || (off.len() > req.len()
            && off.get(..req.len()).is_some_and(|p| p.eq_ignore_ascii_case(req))
            && off.as_bytes().get(req.len()) == Some(&b'.'))
}

/// The provider of `offered` the version in the variable `env_var` asks for
/// (`requested`): the newest that [`version_matches`] it. `label` names the
/// effect in the log lines. AMD's runtime only: DittoSR offers no choice.
pub(crate) fn resolve_version_override(
    label: &str,
    env_var: &str,
    library: Library,
    requested: Option<&str>,
    offered: &[(u64, String)],
) -> Option<(u64, String)> {
    if library != Library::Amd {
        return None;
    }
    let req = requested.map(str::trim).filter(|s| !s.is_empty())?;
    let best = offered
        .iter()
        .filter(|(_, name)| version_matches(req, name))
        .max_by(|(_, a), (_, b)| parse_version_tuple(a).cmp(&parse_version_tuple(b)))
        .cloned();
    if let Some((id, name)) = best {
        tracing::info!(requested = req, selected = %name, id, "{label}: {env_var} selected provider");
        Some((id, name))
    } else {
        let list = offered.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", ");
        tracing::warn!(
            requested = req,
            offered = %list,
            "{label}: {env_var} matched no offered provider; using runtime default"
        );
        None
    }
}

/// The providers to try for a context, in order: the `pinned` one if there is
/// one, the runtime's default (none named), then every other offered one as
/// the runtime lists them. Each id is named once. The runtime does not say
/// which of the offered ones its default is, so none is left out as already
/// tried by it.
pub(crate) fn provider_fallback_order(pinned: Option<u64>, offered: &[(u64, String)]) -> Vec<Option<u64>> {
    let mut order = Vec::with_capacity(offered.len() + 2);
    order.extend(pinned.map(Some));
    order.push(None);
    for &(id, _) in offered {
        if !order.contains(&Some(id)) {
            order.push(Some(id));
        }
    }
    order
}

/// Makes a context with `try_create` (given the provider id to pin, or none
/// for the runtime's default), trying the providers in
/// [`provider_fallback_order`] until one is made. `pinned` is the one asked
/// for through `env_var` ([`resolve_version_override`]). AMD's runtime only:
/// DittoSR is tried once, with none named. `label` and `env_var` name the
/// effect and its variable in the log lines.
pub(crate) fn create_context_with_fallback<T, F>(
    label: &str,
    env_var: &str,
    library: Library,
    pinned: Option<&(u64, String)>,
    offered: &[(u64, String)],
    mut try_create: F,
) -> Result<T, String>
where
    F: FnMut(Option<u64>) -> Result<T, String>,
{
    if library != Library::Amd {
        return try_create(None);
    }
    let name = |attempt: Option<u64>| {
        attempt.map_or("the runtime's default", |id| {
            offered.iter().chain(pinned).find(|(offered, _)| *offered == id).map_or("?", |(_, name)| name.as_str())
        })
    };
    let order = provider_fallback_order(pinned.map(|(id, _)| *id), offered);
    let mut why = String::new();
    for (i, &attempt) in order.iter().enumerate() {
        match try_create(attempt) {
            Ok(context) => {
                if i > 0 {
                    tracing::info!(provider = name(attempt), "{label}: fallback provider succeeded");
                }
                return Ok(context);
            }
            Err(err) => {
                if let Some(&next) = order.get(i + 1) {
                    tracing::warn!(
                        provider = name(attempt),
                        pinned_by = pinned.filter(|(id, _)| attempt == Some(*id)).map(|_| env_var),
                        next = name(next),
                        %err,
                        "{label}: a provider failed context creation; trying the next one"
                    );
                }
                why = err;
            }
        }
    }
    Err(why)
}

/// `ffxApiHeader`: every description starts with one.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Header {
    pub kind: u64,
    pub next: *mut Header,
}

impl Header {
    pub const fn new(kind: u64) -> Self {
        Self { kind, next: std::ptr::null_mut() }
    }
}

/// `ffxCreateBackendDX12Desc`: chained to an effect's creation, the device
/// it runs on.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BackendDx12 {
    pub header: Header,
    pub device: *mut c_void,
}

/// `ffxQueryDescGetVersions`.
#[repr(C)]
struct GetVersions {
    header: Header,
    create_desc_type: u64,
    device: *mut c_void,
    count: *mut u64,
    ids: *mut u64,
    names: *mut *const u8,
}

/// `ffxQueryGetProviderVersion`.
#[repr(C)]
pub struct ProviderVersion {
    pub header: Header,
    pub id: u64,
    pub name: *const u8,
}

pub type Context = *mut c_void;
type Create = unsafe extern "C" fn(*mut Context, *mut Header, *const c_void) -> u32;
type Destroy = unsafe extern "C" fn(*mut Context, *const c_void) -> u32;
type Configure = unsafe extern "C" fn(*mut Context, *const Header) -> u32;
type Query = unsafe extern "C" fn(*mut Context, *mut Header) -> u32;
type Dispatch = unsafe extern "C" fn(*mut Context, *const Header) -> u32;

/// The runtime's five calls. A context is not thread-safe
/// (`frame-interpolation-api.md`, "Thread safety"): each is used under a
/// lock of its own.
pub struct Api {
    pub create: Create,
    pub destroy: Destroy,
    pub configure: Configure,
    pub query: Query,
    pub dispatch: Dispatch,
}

/// The FidelityFX runtimes the layer can load: AMD's, and DittoSR's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Library {
    Amd,
    Ditto,
}

impl Library {
    fn index(self) -> usize {
        self as usize
    }

    /// The upscaler's name in lines and the menu.
    pub fn name(self) -> &'static str {
        match self {
            Library::Amd => "FSR",
            Library::Ditto => "DittoSR",
        }
    }
}

static API: [OnceLock<Api>; 2] = [const { OnceLock::new() }; 2];

/// The runtime, once [`prepare`] loaded it.
pub fn api(library: Library) -> Option<&'static Api> {
    API[library.index()].get()
}

/// A [`BackendDx12`] for the host device; `None` before the device is made.
pub fn backend() -> Option<BackendDx12> {
    let host = crate::host::host()?;
    Some(BackendDx12 { header: Header::new(CREATE_BACKEND_DX12), device: host.device.as_raw() })
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn export(module: usize, name: &std::ffi::CStr) -> Result<usize, String> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    // SAFETY: a loaded module and a terminated name.
    match unsafe { GetProcAddress(module as _, name.as_ptr().cast()) } {
        Some(f) => Ok(f as usize),
        None => Err(format!("the FidelityFX loader has no {}", name.to_string_lossy())),
    }
}

/// The versions the runtime offers on the host device for an effect,
/// newest first as the runtime lists them: (id, name).
pub fn versions(library: Library, create_desc_type: u64) -> Vec<(u64, String)> {
    let (Some(api), Some(host)) = (api(library), crate::host::host()) else { return Vec::new() };
    let mut count = 0u64;
    let mut q = GetVersions {
        header: Header::new(QUERY_GET_VERSIONS),
        create_desc_type,
        device: host.device.as_raw(),
        count: &mut count,
        ids: std::ptr::null_mut(),
        names: std::ptr::null_mut(),
    };
    // SAFETY: the runtime's query with no context; it writes the count.
    if unsafe { (api.query)(std::ptr::null_mut(), &mut q.header) } != OK || count == 0 {
        return Vec::new();
    }
    let mut ids = vec![0u64; count as usize];
    let mut names = vec![std::ptr::null::<u8>(); count as usize];
    q.ids = ids.as_mut_ptr();
    q.names = names.as_mut_ptr();
    // SAFETY: arrays of `count` entries, as the first call said.
    if unsafe { (api.query)(std::ptr::null_mut(), &mut q.header) } != OK {
        return Vec::new();
    }
    ids.iter()
        .zip(&names)
        .take(count as usize)
        .map(|(&id, &name)| {
            let text = if name.is_null() {
                String::from("?")
            } else {
                // SAFETY: a terminated string the runtime keeps.
                unsafe { std::ffi::CStr::from_ptr(name.cast()) }.to_string_lossy().into_owned()
            };
            (id, text)
        })
        .collect()
}

/// The version a made context runs, as the runtime names it.
pub fn provider(library: Library, context: &mut Context) -> Option<String> {
    let api = api(library)?;
    let mut q = ProviderVersion { header: Header::new(QUERY_GET_PROVIDER_VERSION), id: 0, name: std::ptr::null() };
    // SAFETY: a context the runtime made; it writes the name's pointer.
    if unsafe { (api.query)(context, &mut q.header) } != OK || q.name.is_null() {
        return None;
    }
    // SAFETY: a terminated string the runtime keeps.
    Some(unsafe { std::ffi::CStr::from_ptr(q.name.cast()) }.to_string_lossy().into_owned())
}

/// Loads a runtime once the host device is made: AMD's from
/// `LARP_FSR_PATH`, DittoSR's from `LARP_DITTOSR_PATH` (else `dittosr\`
/// beside `larp.exe`). Ok: the line to print, with the versions offered on
/// this device; Err: why it is not there. Calling again returns the first
/// answer.
pub fn prepare(library: Library) -> Result<String, String> {
    static ANSWER: [OnceLock<Result<String, String>>; 2] = [const { OnceLock::new() }; 2];
    ANSWER[library.index()].get_or_init(|| load(library)).clone()
}

/// Resolves `<exe_dir>\<dir_name>` as a fallback folder beside `larp.exe`.
fn beside_exe(dir_name: &str) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("the executable's folder is not known ({e})"))?;
    let beside = exe.parent().map(|d| d.join(dir_name)).ok_or("the executable has no folder")?;
    Ok(beside.display().to_string())
}

/// The DLL to load for `library`, or why there is none to look for.
fn library_path(library: Library) -> Result<String, String> {
    let named = |var: &str| std::env::var(var).ok().filter(|p| !p.trim().is_empty());
    match library {
        Library::Amd => {
            let folder = match named("LARP_FSR_PATH") {
                Some(folder) => folder,
                None => beside_exe("fsr")?,
            };
            let dll = format!(r"{}\amd_fidelityfx_loader_dx12.dll", folder.trim_end_matches(['\\', '/']));
            if named("LARP_FSR_PATH").is_none() && !std::path::Path::new(&dll).is_file() {
                return Err("LARP_FSR_PATH unset (and no fsr\\ folder beside the executable)".to_owned());
            }
            Ok(dll)
        }
        Library::Ditto => {
            let folder = match named("LARP_DITTOSR_PATH") {
                Some(folder) => folder,
                None => beside_exe("dittosr")?,
            };
            Ok(format!(r"{}\amd_fidelityfx_dx12.dll", folder.trim_end_matches(['\\', '/'])))
        }
    }
}

fn load(library: Library) -> Result<String, String> {
    use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    crate::host::host().ok_or("no host D3D12 device")?;
    let path = library_path(library)?;
    if !std::path::Path::new(&path).is_file() {
        return Err(format!("no {path}"));
    }
    let w = wide(&path);
    // SAFETY: a terminated path. The altered search finds the effect
    // libraries the loader loads from its own folder.
    let module = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return Err(format!("{path} could not be loaded"));
    }
    let module = module as usize;
    let (create, destroy, configure, query, dispatch) = (
        export(module, c"ffxCreateContext")?,
        export(module, c"ffxDestroyContext")?,
        export(module, c"ffxConfigure")?,
        export(module, c"ffxQuery")?,
        export(module, c"ffxDispatch")?,
    );
    // SAFETY: the loader's exports, of these signatures (`ffx_api.h`).
    let api = unsafe {
        Api {
            create: std::mem::transmute::<usize, Create>(create),
            destroy: std::mem::transmute::<usize, Destroy>(destroy),
            configure: std::mem::transmute::<usize, Configure>(configure),
            query: std::mem::transmute::<usize, Query>(query),
            dispatch: std::mem::transmute::<usize, Dispatch>(dispatch),
        }
    };
    let _ = API[library.index()].set(api);
    let names = |kind| {
        let v: Vec<String> = versions(library, kind).into_iter().map(|(_, name)| name).collect();
        if v.is_empty() { "none".to_owned() } else { v.join(", ") }
    };
    let upscaler = names(CREATE_UPSCALE);
    match library {
        Library::Amd => {
            let framegeneration = names(CREATE_FRAMEGENERATION);
            Ok(format!("FidelityFX loader {path}; upscaler versions {upscaler}; frame generation versions {framegeneration}"))
        }
        // (DittoSR lists no frame generation versions: its own context is
        // made where its ini has `frame_gen=1`.)
        Library::Ditto => Ok(format!("DittoSR {path}; upscaler versions {upscaler}")),
    }
}

#[cfg(test)]
mod sanitize_tests {
    use super::*;

    #[test]
    fn jitter() {
        assert_eq!(sanitize_jitter([0.25, -0.5]), ([0.25, -0.5], false));
        assert_eq!(sanitize_jitter([f32::NAN, -0.5]), ([0.0, -0.5], true));
        assert_eq!(sanitize_jitter([0.25, f32::NEG_INFINITY]), ([0.25, 0.0], true));
    }

    #[test]
    fn motion_scale() {
        assert_eq!(sanitize_motion_scale([-1920.0, 1080.0]), ([-1920.0, 1080.0], false));
        // 0 is unset: 1, without a warning.
        assert_eq!(sanitize_motion_scale([0.0, 1080.0]), ([1.0, 1080.0], false));
        assert_eq!(sanitize_motion_scale([f32::INFINITY, 0.0]), ([1.0, 1.0], true));
        assert_eq!(sanitize_motion_scale([2.0, f32::NAN]), ([2.0, 1.0], true));
    }

    #[test]
    fn only_a_finite_positive_pre_exposure_is_kept() {
        for usable in [0.25, 0.5, 1.0, 4.0, f32::MIN_POSITIVE, f32::MAX] {
            assert_eq!(sanitize_pre_exposure(usable), (usable, false));
        }
        // 0 is unset: 1, without a warning.
        for unset in [0.0, -0.0] {
            assert_eq!(sanitize_pre_exposure(unset), (1.0, false), "{unset:?}");
        }
        for malformed in [-1.0, -f32::MIN_POSITIVE, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(sanitize_pre_exposure(malformed), (1.0, true), "{malformed}");
        }
    }

    #[test]
    fn frame_ms() {
        assert_eq!(sanitize_frame_ms(8.3), (8.3, false));
        assert_eq!(sanitize_frame_ms(0.01), (MIN_FRAME_MS, false));
        assert_eq!(sanitize_frame_ms(1000.0), (MAX_FRAME_MS, false));
        assert_eq!(sanitize_frame_ms(0.0), (DEFAULT_FRAME_MS, true));
        assert_eq!(sanitize_frame_ms(-4.0), (DEFAULT_FRAME_MS, true));
        assert_eq!(sanitize_frame_ms(f32::NAN), (DEFAULT_FRAME_MS, true));
        assert_eq!(sanitize_frame_ms(f32::INFINITY), (DEFAULT_FRAME_MS, true));
        assert_eq!((MIN_FRAME_MS, MAX_FRAME_MS, DEFAULT_FRAME_MS), (0.1, 250.0, 16.667));
    }

    #[test]
    fn usable_camera_planes_keep_their_values_and_order() {
        for far_plane in [FarPlane::Finite, FarPlane::Infinite] {
            // Reversed depth gives the far plane first.
            for planes in [[0.1, 10_000.0], [10_000.0, 0.1], [0.01, 0.05]] {
                assert_eq!(sanitize_camera_planes(planes, far_plane), (planes, false), "{far_plane:?}");
            }
        }
    }

    #[test]
    fn an_infinite_far_plane_is_one_the_contexts_transform_can_use() {
        let finite = 0.1 / f32::EPSILON;
        for infinity in [f32::INFINITY, f32::MAX] {
            assert_eq!(sanitize_camera_planes([0.1, infinity], FarPlane::Finite), ([0.1, finite], false));
            assert_eq!(sanitize_camera_planes([infinity, 0.1], FarPlane::Finite), ([finite, 0.1], false));
            assert_eq!(sanitize_camera_planes([0.1, infinity], FarPlane::Infinite), ([0.1, f32::MAX], false));
            assert_eq!(sanitize_camera_planes([infinity, 0.1], FarPlane::Infinite), ([f32::MAX, 0.1], false));
        }
    }

    #[test]
    fn malformed_camera_planes_leave_a_near_and_a_far_one() {
        let far = DEFAULT_NEAR / f32::EPSILON;
        for (planes, want) in [
            ([0.0, 100.0], [0.1, 100.0]),
            ([100.0, 0.0], [100.0, 0.1]),
            ([-1.0, 100.0], [0.1, 100.0]),
            ([f32::NAN, 100.0], [0.1, 100.0]),
            ([f32::NEG_INFINITY, 100.0], [0.1, 100.0]),
            ([10.0, 10.0], [10.0, 0.1]),
            // The one left is no farther than the default near plane: it is
            // the near one.
            ([0.1, f32::NAN], [0.1, far]),
            ([0.0, 0.05], [0.05 / f32::EPSILON, 0.05]),
            // None left.
            ([0.0, 0.0], [0.1, far]),
            ([f32::NAN, f32::NAN], [0.1, far]),
            ([f32::INFINITY, f32::INFINITY], [0.1, far]),
            ([f32::INFINITY, 0.0], [far, 0.1]),
            ([0.0, f32::INFINITY], [0.1, far]),
        ] {
            assert_eq!(sanitize_camera_planes(planes, FarPlane::Finite), (want, true), "{planes:?}");
        }
    }

    /// The two coefficients the runtime makes of the planes on a context of
    /// `flags` (`setupDeviceDepthToViewSpaceDepthParams` of its published
    /// upscaler and frame interpolation), as a shader uses them: the view
    /// depth is `[1] / (depth - [0])`, denormals flushed.
    fn runtime_depth(planes: [f32; 2], inverted: bool, far_plane: FarPlane) -> impl Fn(f32) -> f32 {
        let (least, most) = (planes[0].min(planes[1]), planes[0].max(planes[1]));
        let (min, max) = if inverted { (most, least) } else { (least, most) };
        let q = max / (min - max);
        let (c, e) = match (inverted, far_plane) {
            (_, FarPlane::Finite) => (q, q * min),
            (false, FarPlane::Infinite) => (-1.0 - f32::EPSILON, -min - f32::EPSILON),
            (true, FarPlane::Infinite) => (f32::EPSILON, max),
        };
        let flushed = |v: f32| if v.is_subnormal() { 0.0 } else { v };
        let (c, e) = (flushed(-c), flushed(e));
        move |depth| e / (depth - c)
    }

    /// Whatever planes the title gives, the runtime's transform puts the near
    /// and the far end of the depth buffer at two finite distances, the near
    /// one first; the control is a far plane of `f32::MAX` on a finite
    /// context, which does not.
    #[test]
    fn sanitized_planes_give_the_runtime_a_finite_depth_transform() {
        let special = [0.1, 10.0, 100.0, 0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX];
        for inverted in [false, true] {
            let (at_near, at_far) = if inverted { (1.0, 0.0) } else { (0.0, 1.0) };
            let control = runtime_depth([0.1, f32::MAX], inverted, FarPlane::Finite)(at_far);
            assert!(!control.is_finite(), "inverted {inverted}: the unsanitized far plane gives {control}");
            for far_plane in [FarPlane::Finite, FarPlane::Infinite] {
                for a in special {
                    for b in special {
                        let (planes, _) = sanitize_camera_planes([a, b], far_plane);
                        let depth = runtime_depth(planes, inverted, far_plane);
                        let (near, far) = (depth(at_near).abs(), depth(at_far).abs());
                        assert!(
                            near.is_finite() && far.is_finite() && near > 0.0 && far > near,
                            "[{a}, {b}] as {planes:?}, inverted {inverted}, {far_plane:?}: {near} to {far}"
                        );
                    }
                }
            }
        }
    }

    /// The finite stand-in for an infinite far plane gives the transform of a
    /// context made for an infinite one.
    #[test]
    fn the_stand_in_far_plane_gives_the_infinite_transform() {
        for near in [0.01, 0.1, 1.0] {
            let (finite, _) = sanitize_camera_planes([near, f32::INFINITY], FarPlane::Finite);
            let (infinite, _) = sanitize_camera_planes([near, f32::INFINITY], FarPlane::Infinite);
            let (finite, infinite) = (runtime_depth(finite, true, FarPlane::Finite), runtime_depth(infinite, true, FarPlane::Infinite));
            for depth in [1.0, 0.5, 1e-3, 1e-6, 0.0] {
                let (a, b) = (finite(depth), infinite(depth));
                assert!((a - b).abs() <= 1e-5 * b.abs(), "near {near}, depth {depth}: {a} against {b}");
            }
        }
    }

    #[test]
    fn fov() {
        assert_eq!(sanitize_fov(1.2), (1.2, false));
        assert_eq!(sanitize_fov(0.0), (1.0, true));
        assert_eq!(sanitize_fov(-1.2), (1.0, true));
        assert_eq!(sanitize_fov(f32::NAN), (1.0, true));
    }

    #[test]
    fn meters() {
        assert_eq!(sanitize_meters(100.0), (100.0, false));
        assert_eq!(sanitize_meters(0.0), (0.0, false));
        assert_eq!(sanitize_meters(-1.0), (1.0, true));
        assert_eq!(sanitize_meters(f32::INFINITY), (1.0, true));
    }
}

#[cfg(test)]
mod version_tests {
    use super::{Library, create_context_with_fallback, provider_fallback_order, resolve_version_override};

    const LABEL: &str = "test effect";
    const VAR: &str = "LARP_TEST_VERSION";

    fn resolve(library: Library, requested: &str, offered: &[(u64, String)]) -> Option<(u64, String)> {
        resolve_version_override(LABEL, VAR, library, Some(requested), offered)
    }

    #[test]
    fn the_newest_matching_provider_wins() {
        let offered = vec![
            (1, "2.3.4".to_owned()),
            (2, "3.1.4".to_owned()),
            (3, "3.1.6".to_owned()),
            (4, "4.0.1".to_owned()),
            (5, "4.1.2".to_owned()),
        ];
        assert_eq!(resolve(Library::Amd, "3.1", &offered), Some((3, "3.1.6".to_owned())));
        assert_eq!(resolve(Library::Amd, "4", &offered), Some((5, "4.1.2".to_owned())));
        assert_eq!(resolve(Library::Amd, "4.0.1", &offered), Some((4, "4.0.1".to_owned())));
        // Ordered by number, not text and not the runtime's listing: the
        // first prefix match is the older one.
        let listed = vec![(7, "3.1.2".to_owned()), (8, "3.1.10".to_owned()), (9, "3.1.9".to_owned())];
        assert_eq!(resolve(Library::Amd, "3.1", &listed), Some((8, "3.1.10".to_owned())));
    }

    #[test]
    fn a_prefix_matches_whole_parts_only() {
        assert_eq!(resolve(Library::Amd, "3.1", &[(9, "3.10.0".to_owned())]), None);
        assert_eq!(resolve(Library::Amd, "9.9", &[(1, "3.1.6".to_owned())]), None);
        assert_eq!(resolve_version_override(LABEL, VAR, Library::Amd, Some("  "), &[(1, "3.1.6".to_owned())]), None);
        assert_eq!(resolve_version_override(LABEL, VAR, Library::Amd, None, &[(1, "3.1.6".to_owned())]), None);
    }

    #[test]
    fn dittosr_ignores_the_variable() {
        assert_eq!(resolve(Library::Ditto, "3.1", &[(3, "3.1.6".to_owned())]), None);
    }

    /// The runtime lists its providers and does not say which one its default
    /// is, so each is tried under its own id as listed.
    fn listed() -> Vec<(u64, String)> {
        vec![(10, "4.0.1".to_owned()), (20, "3.1.6".to_owned()), (30, "2.3.4".to_owned())]
    }

    /// Makes a context where only `works` can, and gives what was tried.
    fn tried(pinned: Option<(u64, String)>, offered: &[(u64, String)], works: Option<u64>) -> (Result<(), String>, Vec<Option<u64>>) {
        let mut tried = Vec::new();
        let made = create_context_with_fallback(LABEL, VAR, Library::Amd, pinned.as_ref(), offered, |attempt| {
            tried.push(attempt);
            if attempt.is_some() && attempt == works { Ok(()) } else { Err(format!("failed {attempt:?}")) }
        });
        (made, tried)
    }

    #[test]
    fn the_default_goes_first_then_every_provider_as_listed() {
        assert_eq!(provider_fallback_order(None, &listed()), [None, Some(10), Some(20), Some(30)]);
        // As listed, not by version.
        let mut listed = listed();
        listed.reverse();
        assert_eq!(provider_fallback_order(None, &listed), [None, Some(30), Some(20), Some(10)]);
        assert_eq!(provider_fallback_order(None, &[]), [None]);
    }

    #[test]
    fn a_default_other_than_the_first_listed_does_not_hide_the_first() {
        // The default is 3.1.6 here and cannot be made; 4.0.1, the first
        // listed and the newest, can.
        assert_eq!(tried(None, &listed(), Some(10)), (Ok(()), vec![None, Some(10)]));
    }

    #[test]
    fn a_provider_listed_twice_is_tried_once() {
        let twice = [listed(), listed()].concat();
        assert_eq!(provider_fallback_order(None, &twice), [None, Some(10), Some(20), Some(30)]);
        assert_eq!(provider_fallback_order(Some(20), &twice), [Some(20), None, Some(10), Some(30)]);
    }

    #[test]
    fn a_pinned_provider_that_fails_falls_back_to_the_default_and_every_other() {
        let pinned = || Some((20, "3.1.6".to_owned()));
        assert_eq!(tried(pinned(), &listed(), Some(20)), (Ok(()), vec![Some(20)]));
        assert_eq!(tried(pinned(), &listed(), Some(10)), (Ok(()), vec![Some(20), None, Some(10)]));
        assert_eq!(tried(pinned(), &listed(), Some(30)), (Ok(()), vec![Some(20), None, Some(10), Some(30)]));
    }

    #[test]
    fn a_default_that_works_is_the_only_one_tried() {
        let mut tried = Vec::new();
        let made = create_context_with_fallback(LABEL, VAR, Library::Amd, None, &listed(), |attempt| {
            tried.push(attempt);
            Ok::<_, String>(())
        });
        assert_eq!((made, tried), (Ok(()), vec![None]));
    }

    #[test]
    fn when_every_provider_fails_the_last_error_is_returned() {
        assert_eq!(
            tried(None, &listed(), None),
            (Err("failed Some(30)".to_owned()), vec![None, Some(10), Some(20), Some(30)])
        );
        assert_eq!(tried(None, &[], None), (Err("failed None".to_owned()), vec![None]));
    }

    #[test]
    fn dittosr_is_made_once_without_a_provider() {
        let offered = vec![(30, "4.0.1".to_owned()), (20, "3.1.6".to_owned())];
        let pinned = (20, "3.1.6".to_owned());
        let mut tried = Vec::new();
        let res: Result<(), String> = create_context_with_fallback(LABEL, VAR, Library::Ditto, Some(&pinned), &offered, |ov| {
            tried.push(ov);
            Err("FidelityFX 1".to_owned())
        });
        assert_eq!(res, Err("FidelityFX 1".to_owned()));
        assert_eq!(tried, vec![None]);
    }
}

#[cfg(test)]
mod stability_format_tests {
    use super::{Slot, resolve_typeless_format, resource_usage, surface_format};
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_FLAG_NONE,
    };
    use windows::Win32::Graphics::Dxgi::Common::*;

    // `FfxApiSurfaceFormat`, as the SDK's public `ffx_api_types.h` numbers it.
    const UNKNOWN: u32 = 0;
    const R32G32B32A32_TYPELESS: u32 = 1;
    const R32G32B32A32_UINT: u32 = 2;
    const R32G32B32A32_FLOAT: u32 = 3;
    const R16G16B16A16_FLOAT: u32 = 4;
    const R32G32B32_FLOAT: u32 = 5;
    const R32G32_FLOAT: u32 = 6;
    const R8_UINT: u32 = 7;
    const R32_UINT: u32 = 8;
    const R8G8B8A8_UNORM: u32 = 10;
    const R8G8B8A8_SNORM: u32 = 11;
    const R8G8B8A8_SRGB: u32 = 12;
    const B8G8R8A8_UNORM: u32 = 14;
    const B8G8R8A8_SRGB: u32 = 15;
    const R10G10B10A2_UNORM: u32 = 17;
    const R16G16_FLOAT: u32 = 18;
    const R16G16_UINT: u32 = 19;
    const R16G16_SINT: u32 = 20;
    const R16_FLOAT: u32 = 21;
    const R16_UINT: u32 = 22;
    const R16_UNORM: u32 = 23;
    const R16_SNORM: u32 = 24;
    const R8_UNORM: u32 = 25;
    const R8G8_UNORM: u32 = 26;
    const R8G8_UINT: u32 = 27;
    const R32_FLOAT: u32 = 28;
    const R9G9B9E5_SHAREDEXP: u32 = 29;
    const R16G16B16A16_TYPELESS: u32 = 30;
    const R32_TYPELESS: u32 = 37;
    const R8_SNORM: u32 = 39;

    // `FfxApiResourceUsage`.
    const UAV: u32 = 1 << 1;
    const DEPTH_TARGET: u32 = 1 << 2;
    const STENCIL_TARGET: u32 = 1 << 5;

    #[test]
    fn surface_format_names_the_runtimes_formats() {
        for (dxgi, want) in [
            (DXGI_FORMAT_R32G32B32_FLOAT, R32G32B32_FLOAT),
            (DXGI_FORMAT_R16G16_SINT, R16G16_SINT),
            (DXGI_FORMAT_R16G16_UINT, R16G16_UINT),
            (DXGI_FORMAT_R16G16B16A16_FLOAT, R16G16B16A16_FLOAT),
            (DXGI_FORMAT_D32_FLOAT, R32_FLOAT),
            (DXGI_FORMAT_R9G9B9E5_SHAREDEXP, R9G9B9E5_SHAREDEXP),
            (DXGI_FORMAT_R32_TYPELESS, R32_TYPELESS),
            (DXGI_FORMAT_R8_SNORM, R8_SNORM),
            // A format the runtime has no name for.
            (DXGI_FORMAT_BC1_UNORM, UNKNOWN),
        ] {
            assert_eq!(surface_format(dxgi), want, "{dxgi:?}");
        }
    }

    /// Every typed view of each typeless family the title can name is taken.
    #[test]
    fn a_typeless_host_texture_takes_the_titles_typed_view() {
        for (host, title) in [
            (DXGI_FORMAT_R32G32B32A32_TYPELESS, R32G32B32A32_UINT),
            (DXGI_FORMAT_R32G32B32A32_TYPELESS, R32G32B32A32_FLOAT),
            (DXGI_FORMAT_R16G16B16A16_TYPELESS, R16G16B16A16_FLOAT),
            (DXGI_FORMAT_R32G32_TYPELESS, R32G32_FLOAT),
            (DXGI_FORMAT_R32G8X24_TYPELESS, R8_UINT),
            (DXGI_FORMAT_R32G8X24_TYPELESS, R32_FLOAT),
            (DXGI_FORMAT_R24G8_TYPELESS, R8_UINT),
            (DXGI_FORMAT_R24G8_TYPELESS, R32_UINT),
            (DXGI_FORMAT_R8G8B8A8_TYPELESS, R8G8B8A8_UNORM),
            (DXGI_FORMAT_R8G8B8A8_TYPELESS, R8G8B8A8_SNORM),
            (DXGI_FORMAT_R8G8B8A8_TYPELESS, R8G8B8A8_SRGB),
            (DXGI_FORMAT_B8G8R8A8_TYPELESS, B8G8R8A8_UNORM),
            (DXGI_FORMAT_B8G8R8A8_TYPELESS, B8G8R8A8_SRGB),
            (DXGI_FORMAT_R10G10B10A2_TYPELESS, R10G10B10A2_UNORM),
            (DXGI_FORMAT_R16G16_TYPELESS, R16G16_FLOAT),
            (DXGI_FORMAT_R16G16_TYPELESS, R16G16_UINT),
            (DXGI_FORMAT_R16G16_TYPELESS, R16G16_SINT),
            (DXGI_FORMAT_R16_TYPELESS, R16_FLOAT),
            (DXGI_FORMAT_R16_TYPELESS, R16_UINT),
            (DXGI_FORMAT_R16_TYPELESS, R16_UNORM),
            (DXGI_FORMAT_R16_TYPELESS, R16_SNORM),
            (DXGI_FORMAT_R8_TYPELESS, R8_UINT),
            (DXGI_FORMAT_R8_TYPELESS, R8_UNORM),
            (DXGI_FORMAT_R8_TYPELESS, R8_SNORM),
            (DXGI_FORMAT_R8G8_TYPELESS, R8G8_UNORM),
            (DXGI_FORMAT_R8G8_TYPELESS, R8G8_UINT),
            (DXGI_FORMAT_R32_TYPELESS, R32_UINT),
            (DXGI_FORMAT_R32_TYPELESS, R32_FLOAT),
        ] {
            assert_eq!(resolve_typeless_format(host, title, Slot::Color), title, "{host:?} viewed as {title}");
        }
    }

    /// A format of another family, a typeless one, or none leaves the host
    /// texture's own; the same host texture takes a format of its family.
    #[test]
    fn a_format_outside_the_family_keeps_the_hosts() {
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_TYPELESS, R32_FLOAT, Slot::Color), R32_FLOAT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_TYPELESS, R16_FLOAT, Slot::Color), R32_TYPELESS);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_TYPELESS, R8G8B8A8_UNORM, Slot::Color), R32_TYPELESS);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_TYPELESS, R32G32B32A32_TYPELESS, Slot::Color), R32_TYPELESS);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_TYPELESS, UNKNOWN, Slot::Color), R32_TYPELESS);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R16G16B16A16_TYPELESS, R16G16B16A16_FLOAT, Slot::Color), R16G16B16A16_FLOAT);
        assert_eq!(
            resolve_typeless_format(DXGI_FORMAT_R16G16B16A16_TYPELESS, R32G32B32A32_FLOAT, Slot::Color),
            R16G16B16A16_TYPELESS
        );
    }

    /// A typed host texture keeps its format whatever the title named: a
    /// half-float stand-in for a shared-exponent texture stays half-float.
    #[test]
    fn a_typed_host_texture_keeps_its_format() {
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R16G16B16A16_FLOAT, R9G9B9E5_SHAREDEXP, Slot::Color), R16G16B16A16_FLOAT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32_FLOAT, R32_UINT, Slot::Color), R32_FLOAT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R8G8B8A8_UNORM, R8G8B8A8_SRGB, Slot::Color), R8G8B8A8_UNORM);
    }

    /// The depth of every typeless depth family is its depth view, with or
    /// without a title format, and never a stencil one: the title's stencil
    /// views (`X24_TYPELESS_G8_UINT`, `X32_TYPELESS_G8X24_UINT`) are named
    /// `R8_UINT`, which the same families do take in another slot.
    #[test]
    fn a_typeless_depth_is_named_by_its_depth_view() {
        let stencil = surface_format(DXGI_FORMAT_X24_TYPELESS_G8_UINT);
        assert_eq!((stencil, surface_format(DXGI_FORMAT_X32_TYPELESS_G8X24_UINT)), (R8_UINT, R8_UINT));
        // (The runtime names `D24_UNORM_S8_UINT` and its family `R32_UINT`.)
        for (host, own, depth) in [
            (DXGI_FORMAT_R24G8_TYPELESS, DXGI_FORMAT_D24_UNORM_S8_UINT, R32_UINT),
            (DXGI_FORMAT_R24G8_TYPELESS, DXGI_FORMAT_R24_UNORM_X8_TYPELESS, R32_UINT),
            (DXGI_FORMAT_R32G8X24_TYPELESS, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, R32_FLOAT),
            (DXGI_FORMAT_R32G8X24_TYPELESS, DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS, R32_FLOAT),
            (DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_D32_FLOAT, R32_FLOAT),
            (DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_FLOAT, R32_FLOAT),
            // Integers of the depth's width are no depth.
            (DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_UINT, R32_FLOAT),
            (DXGI_FORMAT_R16_TYPELESS, DXGI_FORMAT_R16_UINT, R16_UNORM),
            (DXGI_FORMAT_R16_TYPELESS, DXGI_FORMAT_D16_UNORM, R16_UNORM),
            (DXGI_FORMAT_R16_TYPELESS, DXGI_FORMAT_R16_FLOAT, R16_FLOAT),
        ] {
            let title = surface_format(own);
            assert_eq!(resolve_typeless_format(host, title, Slot::Depth), depth, "{host:?} described as {own:?}");
        }
        for (host, depth) in [
            (DXGI_FORMAT_R24G8_TYPELESS, R32_UINT),
            (DXGI_FORMAT_R32G8X24_TYPELESS, R32_FLOAT),
            (DXGI_FORMAT_R32_TYPELESS, R32_FLOAT),
            (DXGI_FORMAT_R16_TYPELESS, R16_UNORM),
        ] {
            // None, the stencil's, the family's own typeless name, another family's.
            for title in [UNKNOWN, stencil, surface_format(host), R8G8B8A8_UNORM] {
                assert_eq!(resolve_typeless_format(host, title, Slot::Depth), depth, "{host:?} described as {title}");
            }
        }
        // A depth a shader wrote into a colour family is not left typeless.
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32G32_TYPELESS, UNKNOWN, Slot::Depth), R32G32_FLOAT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R24G8_TYPELESS, stencil, Slot::Color), R8_UINT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R32G8X24_TYPELESS, stencil, Slot::Color), R8_UINT);
    }

    /// A host format that shows the stencil plane alone names the depth
    /// beside it in the depth slot.
    #[test]
    fn a_stencil_view_format_is_not_a_depth() {
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_X24_TYPELESS_G8_UINT, R8_UINT, Slot::Depth), R32_UINT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_X32_TYPELESS_G8X24_UINT, R8_UINT, Slot::Depth), R32_FLOAT);
    }

    /// A typed depth keeps the name the runtime has for it.
    #[test]
    fn a_typed_depth_keeps_its_format() {
        for (host, depth) in [
            (DXGI_FORMAT_D16_UNORM, R16_UNORM),
            (DXGI_FORMAT_D24_UNORM_S8_UINT, R32_UINT),
            (DXGI_FORMAT_D32_FLOAT, R32_FLOAT),
            (DXGI_FORMAT_D32_FLOAT_S8X24_UINT, R32_FLOAT),
            (DXGI_FORMAT_R32_FLOAT, R32_FLOAT),
            (DXGI_FORMAT_R16_FLOAT, R16_FLOAT),
        ] {
            assert_eq!(resolve_typeless_format(host, R8_UINT, Slot::Depth), depth, "{host:?}");
        }
    }

    /// Motion vectors take the title's typed view, and the family's float
    /// one where the title named none of its views.
    #[test]
    fn typeless_motion_vectors_are_read_as_float_without_a_title_format() {
        for (host, float) in [
            (DXGI_FORMAT_R16G16_TYPELESS, R16G16_FLOAT),
            (DXGI_FORMAT_R16G16B16A16_TYPELESS, R16G16B16A16_FLOAT),
            (DXGI_FORMAT_R32G32_TYPELESS, R32G32_FLOAT),
            (DXGI_FORMAT_R32G32B32A32_TYPELESS, R32G32B32A32_FLOAT),
        ] {
            for title in [UNKNOWN, surface_format(host), R8G8B8A8_UNORM] {
                assert_eq!(resolve_typeless_format(host, title, Slot::MotionVectors), float, "{host:?} described as {title}");
            }
        }
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R16G16_TYPELESS, R16G16_SINT, Slot::MotionVectors), R16G16_SINT);
        assert_eq!(resolve_typeless_format(DXGI_FORMAT_R16G16_FLOAT, R16G16_SINT, Slot::MotionVectors), R16G16_FLOAT);
    }

    /// A typeless texture made to be a depth-stencil target is a depth
    /// target, with a stencil in the families that carry one.
    #[test]
    fn a_typeless_depth_target_is_named_one() {
        let ds = D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
        assert_eq!(resource_usage(DXGI_FORMAT_R32_TYPELESS, ds), DEPTH_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_R16_TYPELESS, ds), DEPTH_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_R24G8_TYPELESS, ds), DEPTH_TARGET | STENCIL_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_R32G8X24_TYPELESS, ds), DEPTH_TARGET | STENCIL_TARGET);
        // Typed depth formats, with or without the flag.
        assert_eq!(resource_usage(DXGI_FORMAT_D32_FLOAT, ds), DEPTH_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_D16_UNORM, D3D12_RESOURCE_FLAG_NONE), DEPTH_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_D24_UNORM_S8_UINT, ds), DEPTH_TARGET | STENCIL_TARGET);
        assert_eq!(resource_usage(DXGI_FORMAT_D32_FLOAT_S8X24_UINT, ds), DEPTH_TARGET | STENCIL_TARGET);
    }

    /// Without the depth-stencil flag a typeless texture is no depth target;
    /// unordered access adds its bit to whatever else it is.
    #[test]
    fn usage_without_the_depth_flag_and_with_unordered_access() {
        let uav = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
        assert_eq!(resource_usage(DXGI_FORMAT_R32_TYPELESS, D3D12_RESOURCE_FLAG_NONE), 0);
        assert_eq!(resource_usage(DXGI_FORMAT_R24G8_TYPELESS, D3D12_RESOURCE_FLAG_NONE), 0);
        assert_eq!(resource_usage(DXGI_FORMAT_R32_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET), 0);
        assert_eq!(resource_usage(DXGI_FORMAT_R32_TYPELESS, uav), UAV);
        assert_eq!(resource_usage(DXGI_FORMAT_R16G16B16A16_FLOAT, uav | D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET), UAV);
        assert_eq!(resource_usage(DXGI_FORMAT_D16_UNORM, uav), DEPTH_TARGET | UAV);
    }
}
