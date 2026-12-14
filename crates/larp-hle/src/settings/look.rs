//! ZonX settings. Up and Down browse the category sidebar or the active list.
//! Page keys or controller shoulders jump between sections.
//! Confirm enters a category. Back returns to the sidebar, then closes the menu.
//! GDI paints a centered 16:9 panel only when state changes. The classic renderer
//! remains available if painting fails or the user explicitly selects it.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex, OnceLock};

use larp_game::settings::{Page, When};

use crate::modules::gameinput::mouse;

use super::State;
use super::menu::{self, BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, UP};

#[derive(Clone)]
struct Destination {
    tab: usize,
    row: usize,
    model: Option<usize>,
    name: String,
    path: String,
}

#[derive(Clone, Default)]
pub(super) struct Finder {
    query: String,
    selected: usize,
    results: Vec<Destination>,
}

impl Place {
    pub(super) fn searching(&self) -> bool { self.search.is_some() }
    pub(super) fn stop_search(&mut self) { self.search = None; }
}

fn search_name(s: &State, item: Item) -> String {
    let key = match item {
        Item::Action(i, choice) => return command_label(&s.opts[i], choice),
        Item::Opt(i) => return menu::setting_label(s.opts[i].def).to_owned(),
        Item::Start(i) => return t(&format!("look.start.{}.label", super::extra::STARTS[i].key)).to_owned(),
        Item::Style => "look.menu_style.label",
        Item::Console => "look.console.label",
        Item::See => "look.see.label",
        Item::Text => "look.text.label",
        Item::Heap => "look.heap.label",
        Item::Export => "look.share.export.label",
        Item::Import => "look.share.import.label",
        Item::Restart => "look.restart.label",
        Item::FactoryReset => "look.factory_reset.label",
        Item::KeyboardDriving => "controls.keyboard_driving.label",
    };
    t(key).to_owned()
}

fn find_rows(s: &State, query: String) -> Finder {
    let lower = query.trim().to_lowercase();
    let words: Vec<_> = lower.split_whitespace().collect();
    let mut results = Vec::new();
    for (tab, page) in tabs(s).iter().enumerate() {
        for (row, item) in rows(page).into_iter().enumerate() {
            let path = format!("{}  /  {}", t(page.name), t(page.sections[page.section_at(row)].title));
            let name = search_name(s, item);
            let key = match item {
                Item::Opt(i) => s.opts[i].def.key,
                Item::Start(i) => super::extra::STARTS[i].key,
                _ => "",
            };
            let tags = format!("{name} {path} {}", key.replace('_', " ")).to_lowercase();
            if words.iter().all(|word| tags.contains(word)) {
                results.push(Destination {tab, row, model: None, name: name.clone(), path});
            }
            if !words.is_empty() && key.starts_with("spawn_") && let Item::Opt(i) = item {
                for (index, choice) in s.opts[i].def.choices.iter().enumerate() {
                    let model = s.opts[i].display_text(Some(index));
                    let tags = format!("{model} {}", choice.text).to_lowercase();
                    if words.iter().all(|word| tags.contains(word)) {
                        results.push(Destination {tab, row, model: Some(index), name: model, path: name.clone()});
                    }
                }
            }
        }
    }
    if !words.is_empty() {
        results.sort_by_key(|dest| {
            let name = dest.name.to_lowercase();
            if name == lower { 0 } else if name.starts_with(&lower) { 1 }
            else if name.contains(&lower) { 2 } else { 3 }
        });
    }
    Finder {query, results, selected: 0}
}

// Use rising edges from the same raw key snapshot as key binding capture.
// Suppress menu shortcuts while typing, especially F (reset page) and Space.
pub(super) fn search_keys(s: &State, keys: &[u8], last: &[u8]) -> Option<Finder> {
    let rising = |vk| keys.contains(&vk) && !last.contains(&vk);
    let ctrl = keys.iter().any(|k| matches!(*k, 0x11 | 0xa2 | 0xa3));
    if ctrl && rising(0x46) && !s.menu.look.ask_reset {
        return Some(find_rows(s, String::new()));
    }
    let search = s.menu.look.search.as_ref()?;
    if keys.is_empty() || ctrl { return None; }
    let mut query = search.query.clone();
    for &k in keys {
        if last.contains(&k) { continue; }
        match k {
            8 => { query.pop(); }
            0x20 | 0x30..=0x39 | 0x41..=0x5a if query.len() < 48 => query.push(char::from(k).to_ascii_lowercase()),
            0x60..=0x69 if query.len() < 48 => query.push(char::from(k-0x60+b'0')),
            _ => {}
        }
    }
    (query != search.query).then(|| find_rows(s, query))
}

pub(super) fn update_search(s: &mut State, next: Option<Finder>) -> bool {
    if let Some(search) = next {
        s.menu.note = None;
        s.menu.look.pad = false;
        s.menu.look.search = Some(search);
        return true;
    }
    false
}

fn find_action(s: &mut State, act: u32) {
    let Some(find) = s.menu.look.search.as_mut() else { return };
    let n = find.results.len();
    if act & BACK != 0 {
        s.menu.look.stop_search();
    } else if act & CONFIRM != 0 && let Some(dest) = find.results.get(find.selected).cloned() {
        // Navigation only. A second, deliberate input applies a value or spawns a vehicle.
        s.menu.look.stop_search();
        s.menu.look.tab = dest.tab;
        s.menu.look.row.resize(tabs(s).len(), 0);
        s.menu.look.row[dest.tab] = dest.row;
        s.menu.look.in_category = true;
        s.menu.look.choosing = dest.model;
    } else if n > 0 {
        if act & UP != 0 { find.selected = (find.selected + n - 1) % n; }
        if act & DOWN != 0 { find.selected = (find.selected + 1) % n; }
        if act & LEFT != 0 { find.selected = find.selected.saturating_sub(7); }
        if act & RIGHT != 0 { find.selected = (find.selected + 7).min(n-1); }
    }
}

/// Where the cursor is in the new look.
#[derive(Default)]
pub(super) struct Place {
    search: Option<Finder>,
    pub(super) tab: usize,
    pub(super) in_category: bool,
    /// Per tab: the row picked (an index into the tab's rows).
    row: Vec<usize>,
    /// Asking whether to reset the tab's options to their defaults.
    pub(super) ask_reset: bool,
    /// Choosing a value of the row from its list (Enter opened it): the
    /// value the cursor is on.
    pub(super) choosing: Option<usize>,
    /// The last input came from a pad: its buttons are shown at the foot.
    pub(super) pad: bool,
}

impl Place {
    pub(super) fn reset_nav(&mut self) {
        self.tab = 0;
        self.in_category = false;
        self.row.clear();
        self.search = None;
        self.ask_reset = false;
        self.choosing = None;
    }
}

/// A row of a tab: an option (an index into the state's) or the menu's style.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Item {
    Opt(usize),
    /// A one-shot command. The second index identifies its exact action.
    Action(usize, usize),
    Style,
    Console,
    See,
    /// The size of the new look's text.
    Text,
    /// NVIDIA's shader heap.
    Heap,
    /// One of `super::extra::STARTS`.
    Start(usize),
    /// Writes every F10 setting to a shareable `.ini` (`super::share`).
    Export,
    /// Reads such a file, chosen in a dialog, and applies it.
    Import,
    /// Starts the game again (two presses).
    Restart,
    /// Restores all config files to first-install defaults without touching cache (two presses).
    FactoryReset,
    /// Keyboard driving (takes effect after a restart).
    KeyboardDriving,
}

struct Section {
    title: &'static str,
    items: Vec<Item>,
}

struct Tab {
    name: &'static str,
    sections: Vec<Section>,
}

/// The tested options' places: tab, then its sections and their keys. A
/// key that is not an option is passed over; `*style` is the menu's style.
const LAYOUT: &[(&str, &[(&str, &[&str])])] = &[
    (
        "look.tab.display",
        &[
            (
                "look.section.output",
                &["+display_mode", "resolution", "frame_rate", "sync_interval", "+stretch"],
            ),
            ("look.section.image", &["gamma", "exposure", "hdr", "hdr_paper_white", "hdr_peak_nits"]),
            ("look.section.effects", &["vignette", "film_grain", "lens_flares", "depth_of_field", "dark_edges",
                "motion_blur", "motion_blur_limit", "motion_blur_scale"]),
        ],
    ),
    (
        "look.tab.graphics",
        &[
            ("look.section.detail", &["+graphics_preset", "texture_detail", "taa",
                "scaling_mode", "upscaler_mode", "upscaler_sharpening"]),
            ("look.section.population", &["crowd_density", "traffic_density", "weather_fix"]),
        ],
    ),
    (
        "look.tab.performance",
        &[
            ("look.section.smoother", &["+mfg_mode", "+mfg_fsr_rate", "+mfg_rate", "upscaler", "+fsr_version",
                "frame_generator", "frame_generation", "antilag2", "reflex"]),
            ("look.section.generation", &["+fg_backend", "+mfg_unlocker"]),
            ("look.section.memory", &["+stream_budget", "+card_budget", "*heap", "nvapi_cvv"]),
        ],
    ),
    (
        "look.tab.controls",
        &[
            ("look.section.mouse", &["+sensitivity", "+invert_y", "+wheel_invert"]),
            (
                "look.section.camera",
                &["first_person", "first_person_fov", "first_person_vehicle_fov", "fov_third_on_foot", "fov_third_vehicle", "+vehicle_auto_center", "*keyboard_driving"],
            ),
            ("look.section.pad", &["+controls", "+prompts", "+ds_triggers", "+ds_trigger_strength", "+ds_lightbar", "+ds_haptics", "+haptics_gain"]),
        ],
    ),
    (
        "look.tab.hud",
        &[
            ("look.section.indicators", &["hud_placement", "hud_scale", "+advisor"]),
            (
                "look.section.panels",
                &["+panel_shown", "+perf_overlay", "+panel_corner", "+panel_scale", "+panel_opacity", "+panel_color", "+panel_small_detail"],
            ),
        ],
    ),
    (
        "look.tab.cheats",
        &[
            ("look.section.world_time", &["weather", "weather_frozen", "clock", "clock_paused", "time_scale"]),
            ("look.section.player_police", &[
                "player", "wanted", "never_wanted", "invincible", "infinite_stamina", "no_ragdoll", "infinite_ammo",
            ]),
            ("look.section.vehicle", &["vehicle", "vehicle_invincible", "bulletproof_tyres", "seatbelt"]),
            (
                "look.section.spawn",
                &["spawn_cars", "spawn_bikes", "spawn_boats", "spawn_aircraft", "spawn_utility", "spawn_emergency", "spawn_other"],
            ),
        ],
    ),
    (
        "look.tab.system",
        &[
            ("look.section.menu", &["*console", "language", "*style", "*text", "*see"]),
            ("look.section.files", &["*export", "*import", "*restart", "*factory_reset"]),
        ],
    ),
];

/// The untested options' structured layout: tab, then its CPU/GPU sections and ordered keys.
const UNTESTED_LAYOUT: &[(&str, &[(&str, &[&str])])] = &[
    (
        "look.tab.quality",
        &[
            (
                "look.section.cpu_world",
                &[
                    "object_detail_distance",
                    "small_cull_threshold",
                    "grass_lod",
                    "vehicle_hd_count",
                    "vehicle_lod_bias",
                    "imposter_quality",
                    "tree_quality",
                    "tree_tessellation_enabled",
                    "tessellation",
                ],
            ),
            (
                "look.section.cpu_physics",
                &[
                    "damage_models_enabled",
                    "hair_simulation_quality",
                    "hair_gpu_memory_budget",
                    "fur_display_quality",
                    "particle_quality",
                    "decal_quality",
                    "deepsurface_quality",
                ],
            ),
            (
                "look.section.gpu_lighting",
                &[
                    "global_illumination_quality",
                    "lighting_quality",
                    "reflection_quality",
                    "mirror_quality",
                    "ssro_sample_count",
                    "subsurface_scatter_quality",
                    "alpha_transmission",
                    "pom_quality",
                    "timecycle_quality",
                    "lens_flares_screen_res_div_exponent",
                ],
            ),
            (
                "look.section.untested_engine",
                &[
                    "async_compute_enabled",
                    "transfer_queues_enabled",
                    "vrs_enabled",
                    "map_msaa",
                    "desired_fps",
                    "graphics_quality_preset",
                    "texture_quality",
                    "sharpen_intensity",
                ],
            ),
        ],
    ),
    (
        "look.tab.shadows",
        &[
            (
                "look.section.rt_bvh",
                &[
                    "bvh_quality",
                    "rt_directional_shadows",
                    "rt_local_shadows",
                    "rt_lod_light_shadows",
                    "rt_dynamic_shadows",
                ],
            ),
            (
                "look.section.raster_shadows",
                &[
                    "directional_shadow_quality",
                    "local_shadow_quality",
                    "shadow_soft_shadows",
                    "shadow_grass_shadows",
                    "shadow_alpha_shadow_quality",
                    "shadow_alpha_tinted_shadows",
                    "shadow_long_shadows",
                    "shadow_particle_shadows",
                    "directional_screen_space_shadow_quality",
                    "world_height_shadow_quality",
                ],
            ),
        ],
    ),
    (
        "look.tab.textures",
        &[
            (
                "look.section.tex_streaming",
                &[
                    "texture_streaming_quality",
                    "texture_upgrades_a_frame",
                    "texture_level_bias",
                    "decoration_texture_shift",
                    "people_texture_limit",
                    "people_props_texture_limit",
                    "vehicle_texture_limit",
                    "weapon_texture_limit",
                ],
            ),
            (
                "look.section.tex_lod",
                &[
                    "texture_distance_all",
                    "texture_distance_high_mat",
                    "texture_distance_medium_mat",
                    "texture_distance_low_mat",
                    "texture_distance_buildings",
                    "texture_distance_objects",
                    "texture_distance_hd_models",
                    "texture_distance_lone_hd",
                    "texture_distance_distant",
                    "texture_distance_far_1",
                    "texture_distance_far_2",
                    "texture_distance_far_3",
                    "texture_distance_far_4",
                ],
            ),
        ],
    ),
    (
        "look.tab.water",
        &[
            (
                "look.section.water",
                &[
                    "water_quality",
                    "water_lighting_quality",
                    "water_reflection_res_x",
                    "water_reflection_res_y",
                    "water_reflection_ssr",
                    "water_simulation_quality",
                    "water_surface_wave_sim_quality",
                    "water_tessellation_quality",
                ],
            ),
            (
                "look.section.volumetrics",
                &[
                    "volumetrics_quality",
                    "volumetrics_lighting_quality",
                    "volumetrics_raymarch_resolution_unclamped",
                ],
            ),
        ],
    ),
];

/// Position of an untested setting in [`UNTESTED_LAYOUT`] for classic-menu sorting.
pub(super) fn untested_order(key: &str) -> usize {
    let mut idx = 0usize;
    for (_, sections) in UNTESTED_LAYOUT {
        for (_, keys) in *sections {
            for &k in *keys {
                if !k.starts_with(['+', '*']) {
                    if k == key {
                        return idx;
                    }
                    idx += 1;
                }
            }
        }
    }
    usize::MAX
}

#[cfg(test)]
fn untested_tab(key: &str) -> usize {
    for (ti, (_, sections)) in UNTESTED_LAYOUT.iter().enumerate() {
        for (_, keys) in *sections {
            if keys.contains(&key) {
                return ti;
            }
        }
    }
    0
}

fn star_item(k: &str) -> Option<Item> {
    match k {
        "*style" => Some(Item::Style),
        "*see" => Some(Item::See),
        "*text" => Some(Item::Text),
        "*heap" => Some(Item::Heap),
        "*restart" => Some(Item::Restart),
        "*factory_reset" => Some(Item::FactoryReset),
        "*export" => Some(Item::Export),
        "*import" => Some(Item::Import),
        "*keyboard_driving" => Some(Item::KeyboardDriving),
        "*console" => Some(Item::Console),
        _ => None,
    }
}

fn multiframe_mode(s: &State) -> &'static str {
    let i = super::extra::start("mfg_mode").unwrap();
    super::extra::STARTS[i].values[super::extra::current(s, i)].0
}

fn push_layout_item(
    k: &str,
    page: Page,
    s: &State,
    find: &impl Fn(&str) -> Option<usize>,
    placed: &mut [bool],
) -> Option<Item> {
    if let Some(item) = star_item(k) {
        return Some(item);
    }
    if let Some(key) = k.strip_prefix('+') {
        if match key {
            "fsr_version" => match multiframe_mode(s) {
                "FSR" => super::extra::current(s, super::extra::start("mfg_fsr_rate").unwrap()) != 0,
                "Off" => opt_of(s, "upscaler").and_then(value_of) != Some(2.0),
                _ => true,
            },
            "mfg_rate" => multiframe_mode(s) != "DLSS",
            "mfg_fsr_rate" => multiframe_mode(s) != "FSR",
            "fg_backend" | "mfg_unlocker" => multiframe_mode(s) != "Off",
            _ => false,
        } {
            return None;
        }
        let idx = super::extra::start(key);
        debug_assert!(
            idx.is_some() && larp_game::settings::SETTINGS.iter().all(|s| s.key != key),
            "unknown or non-marker start key {k}"
        );
        return idx.map(Item::Start);
    }
    debug_assert!(!k.starts_with('*'), "unknown marker {k}");
    let o = find(k).filter(|&o| s.opts[o].def.page == page)?;
    placed[o] = true;
    // Profile overrides must not resurface under Other or in search.
    if matches!(k, "upscaler" | "frame_generator" | "frame_generation") && multiframe_mode(s) != "Off" {
        return None;
    }
    Some(Item::Opt(o))
}

/// The tabs with the options there are, every option in one of them.
fn tabs(s: &State) -> Vec<Tab> {
    catalogue(s, crate::world::enabled())
}

pub(super) fn focus_multiframe(s: &mut State) -> bool {
    let pages = tabs(s);
    let Some(tab) = pages.iter().position(|t| t.name == "look.tab.performance") else { return false };
    let look = &mut s.menu.look;
    if look.tab == tab && look.in_category { return false; }
    look.reset_nav();
    look.tab = tab;
    look.row.resize(pages.len(), 0);
    look.in_category = true;
    s.menu.note = None;
    true
}

fn catalogue(s: &State, cheats: bool) -> Vec<Tab> {
    let find = |key: &str| s.opts.iter().position(|o| o.def.key == key);
    let mut placed = vec![false; s.opts.len()];
    let mut tabs: Vec<Tab> = LAYOUT
        .iter()
        .filter(|(name, _)| cheats || *name != "look.tab.cheats")
        .map(|(name, sections)| Tab {
            name,
            sections: sections
                .iter()
                .map(|(title, keys)| Section {
                    title,
                    items: keys
                        .iter()
                        .filter_map(|&k| {
                            let page = if *name == "look.tab.cheats" { Page::World } else { Page::Picture };
                            push_layout_item(k, page, s, &find, &mut placed)
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    // Tested options this layout does not name: under "Other" in the first tab.
    let other: Vec<Item> = (0..s.opts.len())
        .filter(|&o| !placed[o] && s.opts[o].def.page == Page::Picture)
        .map(Item::Opt)
        .collect();
    tabs[0].sections.push(Section { title: "look.section.other", items: other });

    if let Some(tab) = tabs.iter_mut().find(|tab| tab.name == "look.tab.cheats") {
        let items = s.opts.iter().enumerate()
            .filter(|(i, opt)| !placed[*i] && opt.def.page == Page::World)
            .map(|(i, _)| Item::Opt(i))
            .collect();
        tab.sections.push(Section { title: "look.section.other", items });
        for section in &mut tab.sections {
            let mut rows = Vec::new();
            for item in section.items.drain(..) {
                if let Item::Opt(i) = item && matches!(s.opts[i].def.key, "player" | "vehicle") {
                    rows.extend((0..s.opts[i].def.choices.len()).map(|choice| Item::Action(i, choice)));
                } else {
                    // A shortcut to the existing zero-star command, beside the level picker.
                    if let Item::Opt(i) = item && s.opts[i].def.key == "wanted" {
                        rows.push(Item::Action(i, 0));
                    }
                    rows.push(item);
                }
            }
            section.items = rows;
        }
    }

    let untested_start = tabs.len();
    for (name, sections) in UNTESTED_LAYOUT {
        tabs.push(Tab {
            name,
            sections: sections
                .iter()
                .map(|(title, keys)| Section {
                    title,
                    items: keys
                        .iter()
                        .filter_map(|&k| push_layout_item(k, Page::Untested, s, &find, &mut placed))
                        .collect(),
                })
                .collect(),
        });
    }
    // Any future untested options not explicitly named in UNTESTED_LAYOUT.
    let extra_untested: Vec<Item> = (0..s.opts.len())
        .filter(|&o| !placed[o] && s.opts[o].def.page == Page::Untested)
        .map(Item::Opt)
        .collect();
    if !extra_untested.is_empty()
        && let Some(engine_sec) = tabs[untested_start]
            .sections
            .iter_mut()
            .find(|sec| sec.title == "look.section.untested_engine")
    {
        engine_sec.items.extend(extra_untested);
    }

    for t in &mut tabs {
        t.sections.retain(|s| !s.items.is_empty());
    }
    tabs.retain(|t| !t.sections.is_empty());
    tabs
}

impl Tab {
    fn section_at(&self, row: usize) -> usize {
        let mut end = 0;
        self.sections.iter().position(|section| {
            end += section.items.len();
            row < end
        }).unwrap_or(0)
    }

    fn first_row(&self, section: usize) -> usize {
        self.sections[..section].iter().map(|s| s.items.len()).sum()
    }
}

fn rows(tab: &Tab) -> Vec<Item> {
    tab.sections.iter().flat_map(|s| s.items.iter().copied()).collect()
}

fn t(key: &str) -> &str {
    larp_core::i18n::text(key)
}

// Momentary actions have no inherited value. Map visible rows directly
// to the actual choices. Persistent preferences keep their automatic option.
fn momentary(opt: &super::Opt) -> bool {
    !opt.def.target.kept() && opt.def.target.layer_default() == Some("none")
}

fn switch_state(opt: &super::Opt) -> Option<bool> {
    let [off, on] = opt.def.choices else { return None };
    if off.text != "off" || on.text != "on" || opt.env.is_some() { return None; }
    match opt.wanted {
        Some(i) => Some(i == 1),
        None => match opt.def.target.layer_default() {
            Some("off") => Some(false),
            Some("on") => Some(true),
            _ => opt.title.and_then(|v| {
                if v == on.value { Some(true) } else if v == off.value { Some(false) } else { None }
            }),
        },
    }
}

const PAGE_SIZE: usize = 14;

fn page_step(index: usize, count: usize, back: bool) -> usize {
    let pages = count.div_ceil(PAGE_SIZE);
    if pages < 2 { return index; }
    let next = (index / PAGE_SIZE + if back { pages - 1 } else { 1 }) % pages;
    (next * PAGE_SIZE + index % PAGE_SIZE).min(count - 1)
}

fn value_label(opt: &super::Opt) -> String {
    if momentary(opt) {
        let n = opt.def.choices.len();
        if opt.def.key == "wanted" {
            return format!("1–{}", n.saturating_sub(1));
        }
        if opt.def.key.starts_with("spawn_") {
            return larp_core::i18n::format("look.models", &[&n]);
        }
        return format!("{}  ·  {n}", t("look.options"));
    }
    let display = opt.display_text(None);
    if let Some((_, detail)) = display.split_once(" (")
        && let Some(inner) = detail.strip_suffix(')')
    {
        return inner.to_owned();
    }
    t("look.auto").to_owned()
}

fn command_label(opt: &super::Opt, choice: usize) -> String {
    if opt.def.key == "wanted" && choice == 0 {
        return t("look.clear_wanted").into();
    }
    let text = opt.display_text(Some(choice));
    let mut chars = text.chars();
    chars.next().map(|ch| ch.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

// Only MVFG offers five and six times the base rate. Preserve its saved
// multiplier while a different method is selected.
fn choice_count(s: &State, opt: &super::Opt) -> usize {
    if opt.def.key == "frame_generation" && opt_of(s, "frame_generator").and_then(value_of) != Some(3.0) {
        return opt.def.choices.len().min(4);
    }
    opt.def.choices.len()
}

/// How many values a row has and the index of the one it has, in the order
/// the help lists them; none for a row whose value is not chosen here.
fn values_of(s: &State, item: &Item) -> Option<(usize, usize)> {
    match *item {
        Item::Opt(o) if s.opts[o].env.is_none() => {
            let opt = &s.opts[o];
            if opt.def.key == "wanted" {
                Some((opt.def.choices.len() - 1, opt.wanted.unwrap_or(1).saturating_sub(1)))
            } else if momentary(opt) || opt.launch.is_some() {
                let n = choice_count(s, opt);
                Some((n, opt.wanted.unwrap_or(0).min(n.saturating_sub(1))))
            } else {
                let n = choice_count(s, opt);
                Some((n + 1, menu::index(opt.wanted).min(n)))
            }
        }
        Item::Style => Some((2, usize::from(menu::classic(s)))),
        Item::Text => Some((TEXTS.len(), TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0))),
        Item::Heap => {
            let now = super::extra::asked().or(super::extra::heap().flatten());
            Some((super::extra::HEAPS.len(), super::extra::HEAPS.iter().position(|&mb| Some(mb) == now).unwrap_or(0)))
        }
        Item::Start(i) if !super::extra::fixed(i) => Some((super::extra::STARTS[i].values.len(), super::extra::current(s, i))),
        Item::See => Some((menu::SEES.len(), menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(0))),
        Item::Console if !menu::console_fixed() => Some((2, usize::from(menu::series_s(s)))),
        Item::KeyboardDriving => Some((2, usize::from(mouse::keyboard_driving_wanted()))),
        _ => None,
    }
}

/// The row given its value `to`, an index as [`values_of`] counts.
fn set_to(s: &mut State, item: Item, to: usize) {
    match item {
        Item::Opt(o) => {
            // Zero is the independent Clear command. Picker row zero means one star.
            let to = to + usize::from(momentary(&s.opts[o]) || s.opts[o].launch.is_some())
                + usize::from(s.opts[o].def.key == "wanted");
            if menu::index(s.opts[o].wanted) != to || !s.opts[o].def.target.kept() {
                menu::change(s, o, menu::pick(to));
            }
        }
        Item::Style => {
            if (to == 1) != menu::classic(s) {
                menu::switch_style(s);
            }
        }
        Item::Text => menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0)),
        Item::Heap => {
            let mb = super::extra::HEAPS[to];
            let now = super::extra::asked().or(super::extra::heap().flatten());
            if Some(mb) != now && !super::extra::set_heap(mb) {
                s.menu.note = Some(t("look.heap.refused").to_owned());
            }
        }
        Item::Start(i) => {
            if super::extra::current(s, i) != to {
                super::extra::set(s, i, to);
            }
        }
        Item::See => menu::set_see(s, menu::SEES[to]),
        Item::Console => {
            if (to == 1) != menu::series_s(s) {
                menu::switch_console(s);
            }
        }
        Item::KeyboardDriving => menu::set_keyboard_driving(s, to != 0),
        Item::Action(..) | Item::Restart | Item::FactoryReset | Item::Export | Item::Import => {}
    }
}

/// The new look's share of a press: `act`, the actions pressed or repeating.
pub(super) fn act_on(s: &mut State, act: u32) {
    if s.menu.look.searching() {
        find_action(s, act);
        return;
    }
    let tabs = tabs(s);
    let n = tabs.len();
    s.menu.look.row.resize(n, 0);
    s.menu.look.tab = s.menu.look.tab.min(n - 1);
    let tab = s.menu.look.tab;
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row[tab].min(list.len().saturating_sub(1));
    let armed = s.menu.note.as_deref() == Some(t("look.restart.again"));
    let armed_factory_reset = s.menu.note.as_deref() == Some(t("look.factory_reset.again"));
    s.menu.note = None;
    // Reset the tab? Yes or no, nothing else.
    if s.menu.look.ask_reset {
        if act & CONFIRM != 0 {
            for item in &list {
                match *item {
                    Item::Opt(o) if s.opts[o].env.is_none() && s.opts[o].def.target.kept() => menu::change(s, o, None),
                    Item::Text => menu::set_value(s, "text", None),
                    Item::See => menu::set_see(s, menu::SEE_DEFAULT),
                    // The preset row is an action and the panel shown is what F9 shows now, not settings.
                    Item::Start(i) if !super::extra::fixed(i) && !matches!(super::extra::STARTS[i].key, "graphics_preset" | "panel_shown") => {
                        super::extra::set(s, i, super::extra::default_of(&super::extra::STARTS[i]));
                    }
                    Item::KeyboardDriving if mouse::keyboard_driving_wanted() => menu::set_keyboard_driving(s, false),
                    _ => {}
                }
            }
            s.menu.look.ask_reset = false;
        } else if act & BACK != 0 {
            s.menu.look.ask_reset = false;
        }
        return;
    }
    // Choosing from the row's list: up and down move, Enter takes, back leaves.
    if let Some(k) = s.menu.look.choosing {
        let Some((n, _)) = list.get(at).and_then(|i| values_of(s, i)) else {
            s.menu.look.choosing = None;
            return;
        };
        if n == 0 || k >= n {
            s.menu.look.choosing = None;
        } else if act & (NEXT_PAGE | PREV_PAGE) != 0 {
            s.menu.look.choosing = Some(page_step(k, n, act & PREV_PAGE != 0));
        } else if act & (UP | DOWN | LEFT | RIGHT) != 0 {
            let delta = if n > 7 && act & (LEFT | RIGHT) != 0 { 7 } else { 1 };
            let next = if act & (UP | LEFT) != 0 { (k + n - delta) % n } else { (k + delta) % n };
            s.menu.look.choosing = Some(next);
        } else if act & CONFIRM != 0 {
            s.menu.look.choosing = None;
            set_to(s, list[at], k);
        } else if act & BACK != 0 {
            s.menu.look.choosing = None;
        }
        return;
    }
    // Jump to a section without cycling a value or triggering a one-shot action.
    if act & (PREV_PAGE | NEXT_PAGE) != 0 {
        let page = &tabs[tab];
        let count = page.sections.len();
        let delta = if act & PREV_PAGE != 0 { count - 1 } else { 1 };
        s.menu.look.row[tab] = page.first_row((page.section_at(at) + delta) % count);
        s.menu.look.in_category = true;
        return;
    }
    // The sidebar previews categories without editing their values.
    if !s.menu.look.in_category {
        if act & UP != 0 {
            s.menu.look.tab = (tab + n - 1) % n;
        } else if act & DOWN != 0 {
            s.menu.look.tab = (tab + 1) % n;
        } else if act & CONFIRM != 0 {
            s.menu.look.in_category = true;
        } else if act & BACK != 0 {
            menu::close(s);
        }
        return;
    }
    if act & UP != 0 {
        s.menu.look.row[tab] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.look.row[tab] = (at + 1) % list.len();
    } else if act & RESET_ALL != 0 && tabs[tab].name != "look.tab.cheats" {
        s.menu.look.ask_reset = true;
    } else if act & (CONFIRM | LEFT | RIGHT) != 0
        && let Some(&Item::Opt(o)) = list.get(at)
        && let Some(on) = switch_state(&s.opts[o])
    {
        menu::change(s, o, Some(usize::from(!on)));
    } else if act & CONFIRM != 0
        && let Some((n, now)) = list.get(at).and_then(|i| values_of(s, i))
        && n > 2
    {
        s.menu.look.choosing = Some(now.min(n - 1));
    } else if act & (LEFT | RIGHT | CONFIRM | RESET) != 0 {
        let back = act & LEFT != 0;
        match list.get(at) {
            Some(Item::Export) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::export(s));
                }
            }
            Some(Item::Import) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::start_import(s));
                }
            }
            Some(Item::Restart) => {
                if act & CONFIRM != 0 {
                    if !armed {
                        s.menu.note = Some(t("look.restart.again").to_owned());
                    } else if !super::extra::restart() {
                        s.menu.note = Some(t("look.restart.failed").to_owned());
                    }
                }
            }
            Some(Item::FactoryReset) => {
                if act & CONFIRM != 0 {
                    if !armed_factory_reset {
                        s.menu.note = Some(t("look.factory_reset.again").to_owned());
                    } else {
                        s.menu.note = Some(super::extra::factory_reset_note(super::extra::factory_reset(s)));
                    }
                }
            }
            Some(Item::Style) => {
                if act & RESET == 0 || menu::classic(s) {
                    menu::switch_style(s);
                }
            }
            Some(Item::Text) => {
                let now = TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0);
                let n = TEXTS.len();
                let to = if act & RESET != 0 { 0 } else if back { (now + n - 1) % n } else { (now + 1) % n };
                menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0));
            }
            Some(Item::Heap) => {
                if act & RESET == 0 {
                    let now = super::extra::asked().or(super::extra::heap().flatten());
                    let to = match now {
                        Some(1024) if !back => 2048,
                        Some(2048) if back => 1024,
                        Some(mb @ (1024 | 2048)) => mb,
                        _ => if back { 2048 } else { 1024 },
                    };
                    if Some(to) != now && !super::extra::set_heap(to) {
                        s.menu.note = Some(t("look.heap.refused").to_owned());
                    }
                }
            }
            Some(&Item::Start(i)) if super::extra::STARTS[i].key == "graphics_preset" => {
                if act & CONFIRM != 0 {
                    super::extra::toggle_performance_preset(s);
                } else if act & RIGHT != 0 {
                    super::extra::apply_performance_preset(s);
                } else if act & (RESET | LEFT) != 0 {
                    super::extra::restore_performance_preset(s);
                }
            }
            Some(&Item::Start(i)) if super::extra::fixed(i) => {
                s.menu.note = Some(t("look.start.fixed").to_owned());
            }
            Some(&Item::Start(i)) => {
                let n = super::extra::STARTS[i].values.len();
                let now = super::extra::current(s, i);
                let default = super::extra::default_of(&super::extra::STARTS[i]);
                let to = if act & RESET != 0 { default } else if back { (now + n - 1) % n } else { (now + 1) % n };
                super::extra::set(s, i, to);
            }
            Some(Item::See) => {
                let now = menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(2);
                let count = menu::SEES.len();
                let to = if act & RESET != 0 {
                    menu::SEE_DEFAULT
                } else {
                    menu::SEES[if back { (now + count - 1) % count } else { (now + 1) % count }]
                };
                menu::set_see(s, to);
            }
            Some(Item::Console) if menu::console_fixed() => {
                s.menu.note = Some(t("look.console.cli").to_owned());
            }
            Some(Item::Console) => {
                if act & RESET == 0 || menu::series_s(s) {
                    menu::switch_console(s);
                }
            }
            Some(Item::KeyboardDriving) => {
                let now = usize::from(mouse::keyboard_driving_wanted());
                let to = if act & RESET != 0 { 0 } else { 1 - now };
                if to != now {
                    menu::set_keyboard_driving(s, to != 0);
                }
            }
            Some(&Item::Action(o, choice)) => {
                if act & CONFIRM != 0 {
                    menu::change(s, o, Some(choice));
                    s.menu.note = Some(format!("{}  ·  Requested", command_label(&s.opts[o], choice)));
                }
            }
            Some(&Item::Opt(o)) => match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
                Some(var) => s.menu.note = Some(larp_core::i18n::format("menu.note.fixed_by_env", &[&var.trim_start_matches("LARP_")])),
                None if act & RESET != 0 => menu::change(s, o, None),
                // An action is not stepped through (each step would act):
                // its list opens, as with Enter.
                None if !s.opts[o].def.target.kept() => {
                    s.menu.look.choosing = values_of(s, &Item::Opt(o)).map(|(_, current)| current);
                }
                None => {
                    let Some((count, now)) = values_of(s, &Item::Opt(o)) else { return };
                    let next = if back { (now + count - 1) % count } else { (now + 1) % count };
                    set_to(s, Item::Opt(o), next);
                }
            },
            None => {}
        }
    } else if act & BACK != 0 {
        s.menu.look.in_category = false;
    }
}

/// A row's control at the right of the list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    /// Off or on, as a switch.
    Switch(bool),
    /// A single press triggers a command directly.
    Run,
    /// Opens a list of actions without applying anything while browsing.
    Browse,
    /// One of a list, with optional left and right shortcuts.
    Choice,
}

/// A line of the list as it is laid out.
#[derive(Clone)]
struct Line {
    label: String,
    value: String,
    values: Vec<String>,
    control: Control,
    dim: bool,
}

/// What the picture shows, read from the state under its lock, so that the
/// painting (at the present) needs nothing of it.
#[derive(Clone)]
struct View {
    search: Option<Finder>,
    cheats: bool,
    in_category: bool,
    sony: bool,
    timing: Option<&'static str>,
    chinese: bool,
    title: String,
    tabs: Vec<(Option<String>, String)>,
    sections: Vec<String>,
    section: usize,
    first_row: usize,
    tab: usize,
    lines: Vec<Line>,
    picked: usize,
    help_title: String,
    help_text: String,
    options: Vec<(String, bool)>,
    /// The option the cursor is on while a value is chosen from the list.
    pub(super) choosing: Option<usize>,
    notes: Vec<String>,
    foot_note: Option<String>,
    pad: bool,
    ask_reset: bool,
    see: u8,
    /// The text's own scale (letters and button prompts, not the layout).
    text: f32,
    words: Words,
}

/// The look's own words in the language shown.
#[derive(Clone)]
struct Words {
    options: String,
    buttons: [(String, char); 4],
    reset_title: String,
    reset_text: String,
    yes: String,
    no: String,
}

fn upper(text: &str, chinese: bool) -> String {
    if chinese { text.to_owned() } else { text.to_uppercase() }
}

/// The sizes of the new look's text: kept value, message key, scale (as Darner's).
const TEXTS: [(&str, &str, f32); 4] =
    [("small", "look.text.small", 1.0), ("medium", "look.text.medium", 1.12), ("large", "look.text.large", 1.25), ("xlarge", "look.text.xlarge", 1.4)];

fn text_size(s: &State) -> (&'static str, &'static str, f32) {
    let kept = menu::value(s, "text");
    TEXTS.iter().copied().find(|t| Some(t.0) == kept.as_deref()).unwrap_or(TEXTS[0])
}

/// The text size kept in the menu's file, by its name (`small` when none).
pub(super) fn text_name(s: &State) -> &'static str {
    text_size(s).0
}

/// The names of the text sizes, the default first.
pub(super) fn text_names() -> Vec<&'static str> {
    TEXTS.iter().map(|t| t.0).collect()
}

fn heap_name(mb: Option<u32>) -> String {
    match mb {
        Some(mb) => format!("{mb} MiB"),
        None => format!("512 MiB ({})", t("look.heap.driver_default")),
    }
}

fn console_name(series_s: bool) -> &'static str {
    if series_s { "Xbox Series S" } else { "Xbox Series X" }
}

// Match explicit prompt choices. Probe HID once for automatic controller icons.
fn sony_prompts() -> bool {
    static SONY: OnceLock<bool> = OnceLock::new();
    *SONY.get_or_init(|| {
        match std::env::var("LARP_PROMPTS")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "playstation" | "ps" | "dualsense" => true,
            "xbox" => false,
            _ => crate::modules::gameinput::playstation_pad_present(),
        }
    })
}

fn view(s: &State) -> View {
    let chinese = larp_core::i18n::language().starts_with("zh");
    let tabs = tabs(s);
    let tab = s.menu.look.tab.min(tabs.len() - 1);
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row.get(tab).copied().unwrap_or(0).min(list.len().saturating_sub(1));
    let style_words = [t("look.menu_style.new").to_owned(), t("look.menu_style.classic").to_owned()];
    let console_words = [console_name(false).to_owned(), console_name(true).to_owned()];
    let mut lines = Vec::new();
    let section = tabs[tab].section_at(at);
    let first_row = tabs[tab].first_row(section);
    let picked = at - first_row;
    let needs_restart = |item: &Item| match *item {
        Item::Opt(i) => {
            let opt = &s.opts[i];
            opt.env.is_none() && opt.wanted != opt.running && matches!(opt.when(s.live), When::Start(_))
        }
        Item::KeyboardDriving => mouse::keyboard_driving_wanted() != crate::vehicle::keyboard_driving(),
        Item::Console => !menu::console_fixed() && menu::series_s(s) != (crate::console::current() == crate::console::Console::SeriesS),
        Item::Heap => super::extra::asked().is_some_and(|a| Some(Some(a)) != super::extra::heap()),
        _ => false,
    };
    let pending_any = list.iter().any(needs_restart);
    for item in &tabs[tab].sections[section].items {
        lines.push(match *item {
            Item::Style => Line {
                label: t("look.menu_style.label").to_owned(),
                value: style_words[usize::from(menu::classic(s))].clone(),
                values: style_words.to_vec(),
                control: Control::Choice,
                dim: false,
            },
            Item::Export => Line {
                label: t("look.share.export.label").to_owned(),
                value: t("look.share.export.value").to_owned(),
                values: vec![t("look.share.export.value").to_owned()],
                control: Control::Choice,
                dim: false,
            },
            Item::Import => Line {
                label: t("look.share.import.label").to_owned(),
                value: t("look.share.import.value").to_owned(),
                values: vec![t("look.share.import.value").to_owned()],
                control: Control::Choice,
                dim: false,
            },
            Item::Restart => Line {
                label: t("look.restart.label").to_owned(),
                value: t("look.restart.value").to_owned(),
                values: vec![t("look.restart.value").to_owned()],
                control: Control::Choice,
                dim: false,
            },
            Item::FactoryReset => Line {
                label: t("look.factory_reset.label").to_owned(),
                value: t("look.factory_reset.value").to_owned(),
                values: vec![t("look.factory_reset.value").to_owned()],
                control: Control::Choice,
                dim: false,
            },
            Item::KeyboardDriving => {
                let on = mouse::keyboard_driving_wanted();
                Line {
                    label: t("controls.keyboard_driving.label").to_owned(),
                    value: t(if on { "menu.choice.on" } else { "menu.choice.off" }).to_owned(),
                    values: vec![t("menu.choice.off").to_owned(), t("menu.choice.on").to_owned()],
                    control: Control::Switch(on),
                    dim: false,
                }
            }
            Item::Text => Line {
                label: t("look.text.label").to_owned(),
                value: t(text_size(s).1).to_owned(),
                values: TEXTS.iter().map(|x| t(x.1).to_owned()).collect(),
                control: Control::Choice,
                dim: false,
            },
            Item::Heap => {
                let read = super::extra::heap();
                let shown = super::extra::asked().map(Some).or(read);
                Line {
                    label: t("look.heap.label").to_owned(),
                    value: shown.map_or_else(|| t("look.heap.unknown").to_owned(), heap_name),
                    values: super::extra::HEAPS.iter().map(|&mb| heap_name(Some(mb))).collect(),
                    control: Control::Choice,
                    dim: read.is_none(),
                }
            }
            Item::Start(i) => {
                let o = &super::extra::STARTS[i];
                let at = super::extra::current(s, i);
                let fixed = super::extra::fixed(i);
                let values: Vec<String> = super::extra::STARTS[i].values.iter().map(|v| super::extra::name(v.1).to_owned()).collect();
                let off_on = o.values.len() == 2 && o.values.iter().all(|v| v.1.starts_with("menu.choice.o"));
                Line {
                    label: t(&format!("look.start.{}.label", o.key)).to_owned(),
                    value: values[at].clone(),
                    control: if off_on { Control::Switch(o.values[at].1 == "menu.choice.on") } else { Control::Choice },
                    values,
                    dim: fixed,
                }
            }
            Item::See => Line {
                label: t("look.see.label").to_owned(),
                value: format!("{} %", menu::see(s)),
                values: menu::SEES.iter().map(|v| format!("{v} %")).collect(),
                control: Control::Choice,
                dim: false,
            },
            Item::Console => {
                let chosen = menu::series_s(s);
                Line {
                    label: t("look.console.label").to_owned(),
                    value: console_words[usize::from(chosen)].clone(),
                    values: console_words.to_vec(),
                    control: Control::Choice,
                    dim: menu::console_fixed(),
                }
            }
            Item::Action(o, choice) => Line {
                label: command_label(&s.opts[o], choice), value: t("look.run").into(), values: Vec::new(),
                control: Control::Run, dim: false,
            },
            Item::Opt(o) => {
                let opt = &s.opts[o];
                let label = menu::setting_label(opt.def).to_owned();
                match &opt.env {
                    Some((text, _)) => Line {
                        label,
                        value: text.clone(),
                        values: vec![text.clone()],
                        control: Control::Choice,
                        dim: true,
                    },
                    None if momentary(opt) => Line {
                        label,
                        value: value_label(opt),
                        values: Vec::new(),
                        control: Control::Browse,
                        dim: false,
                    },
                    None => {
                        let values: Vec<String> = std::iter::once(value_label(opt))
                            .chain((0..choice_count(s, opt)).map(|i| opt.display_text(Some(i))))
                            .collect();
                        let control = switch_state(opt).map_or(Control::Choice, Control::Switch);
                        let values: Vec<String> = values.into_iter().enumerate().map(|(j, v)| with_size(s, opt, j.checked_sub(1), v)).collect();
                        let value = values[menu::index(opt.wanted).min(values.len() - 1)].clone();
                        Line { label, value, values, control, dim: unused(s, opt) }
                    }
                }
            }
        });
    }
    let timing = match list.get(at) {
        Some(&Item::Opt(o)) if s.opts[o].env.is_none() => Some(match s.opts[o].when(s.live) {
            When::Now => "LIVE",
            When::Reset => "FRAME RESET",
            When::Start(_) => "RELAUNCH",
        }),
        _ => None,
    };
    let (help_title, help_text, options, mut notes) = match list.get(at) {
        Some(Item::Style) => (
            t("look.menu_style.label").to_owned(),
            t("look.menu_style.about").to_owned(),
            vec![(style_words[0].clone(), !menu::classic(s)), (style_words[1].clone(), menu::classic(s))],
            Vec::new(),
        ),
        Some(Item::Export) => (
            t("look.share.export.label").to_owned(),
            larp_core::i18n::format("look.share.export.about", &[&super::share::FILE_NAME]),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Import) => (
            t("look.share.import.label").to_owned(),
            t("look.share.import.about").to_owned(),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Restart) => (
            t("look.restart.label").to_owned(),
            t("look.restart.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::FactoryReset) => (
            t("look.factory_reset.label").to_owned(),
            t("look.factory_reset.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::KeyboardDriving) => (
            t("controls.keyboard_driving.label").to_owned(),
            t("controls.about.keyboard_driving").to_owned(),
            vec![
                (t("menu.choice.off").to_owned(), !mouse::keyboard_driving_wanted()),
                (t("menu.choice.on").to_owned(), mouse::keyboard_driving_wanted()),
            ],
            Vec::new(),
        ),
        Some(Item::Text) => (
            t("look.text.label").to_owned(),
            t("look.text.about").to_owned(),
            TEXTS.iter().map(|x| (t(x.1).to_owned(), x.0 == text_size(s).0)).collect(),
            Vec::new(),
        ),
        Some(Item::Heap) => {
            let read = super::extra::heap();
            let mut notes = vec![t("look.heap.admin").to_owned()];
            if read.is_none() {
                notes.push(t("look.heap.unknown").to_owned());
            }
            if let Some(a) = super::extra::asked() {
                notes.push(format!("\t{}", larp_core::i18n::format("look.heap.asked", &[&heap_name(Some(a))])));
            }
            (
                t("look.heap.label").to_owned(),
                t("look.heap.about").to_owned(),
                super::extra::HEAPS.iter().map(|&mb| (heap_name(Some(mb)), read == Some(Some(mb)))).collect(),
                notes,
            )
        }
        Some(&Item::Start(i)) => {
            let o = &super::extra::STARTS[i];
            let at = super::extra::current(s, i);
            let mut notes = if matches!(
                o.key,
                "display_mode"
                    | "graphics_preset"
                    | "ds_trigger_strength"
                    | "ds_lightbar"
                    | "haptics_gain"
            ) || o.key.starts_with("panel_")
                || (o.key == "ds_haptics" && crate::modules::gameinput::dualsense_haptics_live())
            {
                Vec::new()
            } else {
                vec![t("look.console.next").to_owned()]
            };
            if o.store == super::extra::Store::Launcher {
                notes = vec!["Quit and reopen through Launch ZonX.exe to apply.".to_owned()];
            }
            if super::extra::fixed(i) {
                notes.push(larp_core::i18n::format("look.start.fixed_by", &[&o.first.unwrap_or("")]));
            }
            (
                t(&format!("look.start.{}.label", o.key)).to_owned(),
                t(&format!("look.start.{}.about", o.key)).to_owned(),
                super::extra::STARTS[i].values.iter().enumerate().map(|(j, v)| (super::extra::name(v.1).to_owned(), j == at)).collect(),
                notes,
            )
        }
        Some(Item::See) => (
            t("look.see.label").to_owned(),
            t("look.see.about").to_owned(),
            menu::SEES.iter().map(|&v| (format!("{v} %"), v == menu::see(s))).collect(),
            Vec::new(),
        ),
        Some(Item::Console) => {
            let chosen = menu::series_s(s);
            let running = crate::console::current() == crate::console::Console::SeriesS;
            let mut notes = vec![t("look.console.next").to_owned()];
            if menu::console_fixed() {
                notes.push(t("look.console.cli").to_owned());
            }
            notes.push(format!("\t{}", larp_core::i18n::format("menu.status.this_run", &[&console_name(running)])));
            (
                t("look.console.label").to_owned(),
                t("look.console.about").to_owned(),
                vec![(console_words[0].clone(), !chosen), (console_words[1].clone(), chosen)],
                notes,
            )
        }
        Some(&Item::Action(o, choice)) => (
            command_label(&s.opts[o], choice),
            if s.opts[o].def.key == "wanted" {
                t("look.clear_wanted_help").into()
            } else {
                "Press once to run this action. Press again to repeat.".into()
            },
            Vec::new(), Vec::new(),
        ),
        Some(&Item::Opt(o)) => {
            let opt = &s.opts[o];
            let mut options = Vec::new();
            if !momentary(opt) && opt.launch.is_none() {
                let key = if opt.def.target.layer_default().is_some() { "look.default.layer_name" } else { "look.default.title_name" };
                let fallback = value_label(opt);
                let name = if !opt.def.target.kept() || fallback == t(key) || fallback == t("look.auto") {
                    fallback
                } else {
                    format!("{}  ·  {fallback}", t(key))
                };
                options.push((with_size(s, opt, None, name), opt.wanted.is_none()));
            }
            let start = usize::from(opt.def.key == "wanted");
            let count = choice_count(s, opt);
            let selected = opt.wanted.map(|v| v.min(count.saturating_sub(1)));
            options.extend((start..count).map(|i| (with_size(s, opt, Some(i), opt.display_text(Some(i))), !momentary(opt) && selected == Some(i))));
            let mut notes = Vec::new();
            if matches!(opt.def.key, "scaling_mode" | "upscaler_mode") {
                let (w, h) = output_size(s);
                notes.push(larp_core::i18n::format("look.res.output", &[&format!("{w} × {h}")]));
                if unused(s, opt) {
                    notes.push(t(if opt.def.key == "scaling_mode" { "look.res.unused_upscaler" } else { "look.res.needs_upscaler" }).to_owned());
                }
            }
            match (&opt.env, opt.def.env) {
                (Some((text, _)), Some(var)) => notes.push(larp_core::i18n::format("menu.effect.env", &[&var.trim_start_matches("LARP_"), text])),
                _ => {
                    let when = opt.when(s.live);
                    let soon = matches!(when, When::Now | When::Reset);
                    let running = if opt.wanted != opt.running && !soon {
                        larp_core::i18n::format("menu.status.this_run", &[&opt.display_text(opt.running)])
                    } else {
                        super::ours_status(opt.def.target)
                    };
                    // A line after a tab: plain help under the pink note, in white.
                    notes.push(format!("{}\t{running}", super::file::when_localized(when)));
                }
            }
            if s.manager.is_none() && opt.def.target.in_block() {
                notes.push(t("menu.status.no_hooks").to_owned());
            }
            (menu::setting_label(opt.def).to_owned(), menu::setting_about(opt.def).to_owned(), options, notes)
        }
        None => (String::new(), String::new(), Vec::new(), Vec::new()),
    };
    if UNTESTED_LAYOUT.iter().any(|(name, _)| *name == tabs[tab].name) {
        notes.insert(0, "Warning! Only change advanced graphics settings if you understand what they do.".into());
    }
    let select_key = match list.get(at) {
        Some(Item::Action(..)) => "look.run",
        Some(Item::Opt(o)) if momentary(&s.opts[*o]) => {
            if s.menu.look.choosing.is_none() { "look.browse" }
            else if s.opts[*o].def.key.starts_with("spawn_") { "look.spawn" }
            else { "look.foot.select" }
        }
        _ => "look.foot.select",
    };
    let foot_note = match &s.menu.note {
        Some(note) => Some(note.clone()),
        None if tabs[tab].name == "look.tab.cheats" => Some(t("look.session").to_owned()),
        None if pending_any => Some(t("look.pending_restart").to_owned()),
        None => None,
    };
    View {
        search: s.menu.look.search.clone(),
        cheats: tabs[tab].name == "look.tab.cheats",
        timing,
        in_category: s.menu.look.in_category,
        sony: s.menu.look.pad && sony_prompts(),
        chinese,
        title: t("look.title").trim_start_matches("ZONX ").trim_end_matches(" ZONX").to_owned(),
        tabs: tabs.iter().map(|page| {
            let group = match page.name {
                "look.tab.display" => Some("look.group.video"),
                "look.tab.controls" => Some("look.group.game"),
                "look.tab.quality" => Some("look.group.advanced"),
                _ => None,
            };
            (group.map(|k| upper(t(k), chinese)), upper(t(page.name), chinese))
        }).collect(),
        sections: tabs[tab].sections.iter().map(|section| {
            if section.title == "look.section.smoother" {
                let mode = multiframe_mode(s);
                if matches!(mode, "FSR" | "DLSS") {
                    let rate = super::extra::start(if mode == "FSR" { "mfg_fsr_rate" } else { "mfg_rate" }).unwrap();
                    let token = super::extra::STARTS[rate].values[super::extra::current(s, rate)].0;
                    let extra = token.as_bytes()[0] - b'1';
                    if extra == 0 {
                        return "Upscaling only".to_owned();
                    }
                    if mode == "FSR" && extra == 1 {
                        return "FSR 2x   /   AMD".to_owned();
                    }
                    return format!("{mode}   /   XeFG {}x", extra + 1);
                }
            }
            t(section.title).to_owned()
        }).collect(),
        section,
        first_row,
        tab,
        lines,
        picked,
        help_title: upper(&help_title, chinese),
        help_text,
        options,
        choosing: s.menu.look.choosing,
        notes,
        foot_note,
        pad: s.menu.look.pad,
        ask_reset: s.menu.look.ask_reset,
        see: menu::see(s),
        text: text_size(s).2,
        words: Words {
            options: t("look.options").to_owned(),
            buttons: [
                (upper(t("look.foot.reset_all"), chinese), 'Y'),
                (upper(t("look.foot.reset_default"), chinese), 'X'),
                (upper(t(select_key), chinese), 'A'),
                (upper(t("look.foot.back"), chinese), 'B'),
            ],
            reset_title: upper(t("look.reset.title"), chinese),
            reset_text: format!("{} · {}", t(tabs[tab].name), t("look.reset.text")),
            yes: upper(t("look.reset.yes"), chinese),
            no: upper(t("look.reset.no"), chinese),
        },
    }
}

fn opt_of<'a>(s: &'a State, key: &str) -> Option<&'a super::Opt> {
    s.opts.iter().find(|o| o.def.key == key)
}

/// The value an option has in the file (the environment's first), if any.
fn value_of(opt: &super::Opt) -> Option<f64> {
    match &opt.env {
        Some((_, v)) => Some(*v),
        None => opt.wanted.map(|i| opt.def.choices[i].value),
    }
}

/// The output size chosen (at the next start), else the console's default.
fn output_size(s: &State) -> (u32, u32) {
    match opt_of(s, "resolution").and_then(value_of) {
        Some(v) => larp_game::settings::size_of(v),
        None if crate::console::current() == crate::console::Console::SeriesS => (1920, 1080),
        None => (3840, 2160),
    }
}

/// Whether DLSS or FSR upscales (the default is the layer's DLSS or FSR).
fn upscaler_on(s: &State) -> bool {
    opt_of(s, "upscaler").and_then(value_of).is_none_or(|v| v != 0.0)
}

/// Whether the option does nothing as the others stand.
fn unused(s: &State, opt: &super::Opt) -> bool {
    match opt.def.key {
        "scaling_mode" => upscaler_on(s),
        "upscaler_mode" => !upscaler_on(s),
        _ => false,
    }
}

/// The render size of a value of the render scale or of the upscaler's mode,
/// after its name: "2/3 · 1280 × 720".
fn with_size(s: &State, opt: &super::Opt, pick: Option<usize>, text: String) -> String {
    let (w, h) = output_size(s);
    let size = match opt.def.key {
        "scaling_mode" => {
            let i = match pick {
                Some(i) => Some(i),
                None => opt.title.map(|v| v as usize),
            };
            i.and_then(|i| opt.def.choices.get(i)).and_then(|c| {
                let (a, b) = c.text.split_once('/')?;
                let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
                Some(((w as f64 * a / b).round() as u32, (h as f64 * a / b).round() as u32))
            })
        }
        "upscaler_mode" => {
            let r = match &opt.env {
                Some((_, v)) => *v,
                None => pick.map_or(0.5, |i| opt.def.choices[i].value),
            };
            let side = |x: u32| (((x as f64 * r) / 16.0).round() as u32 * 16).max(16);
            Some((side(w), side(h)))
        }
        _ => None,
    };
    match size {
        Some((a, b)) => format!("{text} · {a} × {b}"),
        None => text,
    }
}

/// Normalized rectangle inside the painted look picture (`[0..=1]` on both axes).
#[derive(Clone, Copy, Debug, PartialEq)]
struct HitRect {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl HitRect {
    fn from_px(x0: f32, y0: f32, x1: f32, y1: f32, w: f32, h: f32) -> Self {
        Self {
            x0: (x0 / w).clamp(0.0, 1.0),
            y0: (y0 / h).clamp(0.0, 1.0),
            x1: (x1 / w).clamp(0.0, 1.0),
            y1: (y1 / h).clamp(0.0, 1.0),
        }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowHit {
    row_index: usize,
    rect: HitRect,
    left_arrow: Option<HitRect>,
    right_arrow: Option<HitRect>,
    switch: Option<HitRect>,
}

/// Interactive hit-map built directly from [`paint_with_hits`] coordinates so
/// mouse hover and clicks stay aligned with the rendered UI across resolutions,
/// text sizes, languages, and ultrawide aspect-squeeze ratios.
#[derive(Clone, Debug, Default)]
struct LookHitMap {
    find: Option<HitRect>,
    results: Vec<(usize, HitRect)>,
    ask_reset: bool,
    reset_yes: Option<HitRect>,
    reset_no: Option<HitRect>,
    tabs: Vec<(usize, HitRect)>,
    sections: Vec<(usize, HitRect)>,
    rows: Vec<RowHit>,
    options: Vec<(usize, HitRect)>,
    pages: Vec<(u32, HitRect)>,
    picker: Option<(usize, usize)>,
    foot_buttons: Vec<(char, HitRect)>,
}

static HIT_MAP: Mutex<Option<LookHitMap>> = Mutex::new(None);

pub(super) fn clear_hits() {
    *HIT_MAP.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn map_to_picture_in_rect(nx: f32, ny: f32, rect: [f32; 4]) -> Option<(f32, f32)> {
    let [x0, y0, x1, y1] = rect;
    let rw = x1 - x0;
    let rh = y1 - y0;
    if rw <= 0.0 || rh <= 0.0 || nx < x0 || nx > x1 || ny < y0 || ny > y1 {
        return None;
    }
    Some(((nx - x0) / rw, (ny - y0) / rh))
}

fn map_to_picture(nx: f32, ny: f32) -> Option<(f32, f32)> {
    let layout = larp_gpu::overlay::middle_layout()?;
    map_to_picture_in_rect(nx, ny, layout.rect)
}

/// Handles a left mouse click in the new look. Returns `true` if the menu state
/// changed and should be repainted (while open).
pub(super) fn on_mouse_click(s: &mut State, nx: f32, ny: f32) -> bool {
    let Some((px, py)) = map_to_picture(nx, ny) else {
        return false;
    };
    let Some(map) = HIT_MAP.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
        return false;
    };
    click_picture(s, &map, px, py)
}

fn click_picture(s: &mut State, map: &LookHitMap, px: f32, py: f32) -> bool {
    s.menu.look.pad = false;
    if let Some(search) = s.menu.look.search.as_mut() {
        if let Some((i,_)) = map.results.iter().find(|(_,r)| r.contains(px,py)) {
            search.selected = *i;
            find_action(s, CONFIRM);
        } else if !map.find.is_some_and(|r| r.contains(px,py)) {
            find_action(s, BACK);
        }
        return true;
    }
    if !s.menu.look.ask_reset && map.find.is_some_and(|r| r.contains(px,py)) {
        let find = find_rows(s, String::new());
        return update_search(s, Some(find));
    }
    if map.ask_reset || s.menu.look.ask_reset {
        if map.reset_yes.is_some_and(|r| r.contains(px, py)) {
            act_on(s, CONFIRM);
            return true;
        }
        if map.reset_no.is_some_and(|r| r.contains(px, py)) {
            act_on(s, BACK);
            return true;
        }
        return false;
    }
    let tabs_vec = tabs(s);
    if tabs_vec.is_empty() {
        return false;
    }
    s.menu.look.row.resize(tabs_vec.len(), 0);
    for &(tab_idx, rect) in &map.tabs {
        if rect.contains(px, py) && tab_idx < tabs_vec.len() {
            if !s.menu.look.in_category || s.menu.look.tab != tab_idx || s.menu.look.choosing.is_some() {
                s.menu.look.in_category = true;
                s.menu.look.tab = tab_idx;
                s.menu.look.choosing = None;
                s.menu.note = None;
                return true;
            }
            return false;
        }
    }
    let tab = s.menu.look.tab.min(tabs_vec.len() - 1);
    for &(section, rect) in &map.sections {
        if rect.contains(px, py) && section < tabs_vec[tab].sections.len() {
            s.menu.look.row[tab] = tabs_vec[tab].first_row(section);
            s.menu.look.in_category = true;
            s.menu.look.choosing = None;
            s.menu.note = None;
            return true;
        }
    }
    let list = rows(&tabs_vec[tab]);
    let at = s.menu.look.row[tab].min(list.len().saturating_sub(1));
    // Ignore stale picker hits after a page/row change or a double click.
    if map.picker != s.menu.look.choosing.map(|_| (tab, at)) { return false; }
    for &(action, rect) in &map.pages {
        if rect.contains(px, py) {
            act_on(s, action);
            return true;
        }
    }
    for &(opt_idx, rect) in &map.options {
        if rect.contains(px, py) {
            if let Some(&item) = list.get(at) {
                if let Item::Start(i) = item
                    && super::extra::STARTS[i].key == "graphics_preset"
                {
                    s.menu.look.choosing = None;
                    if opt_idx == 0 {
                        super::extra::apply_performance_preset(s);
                    } else {
                        super::extra::restore_performance_preset(s);
                    }
                    return true;
                }
                if let Some((count, _)) = values_of(s, &item)
                    && opt_idx < count
                {
                    s.menu.look.choosing = None;
                    s.menu.note = None;
                    s.menu.look.in_category = true;
                    set_to(s, item, opt_idx);
                    return true;
                }
            }
            return false;
        }
    }
    for r in &map.rows {
        if r.rect.contains(px, py) && r.row_index < list.len() {
            let was_selected = s.menu.look.in_category && s.menu.look.row[tab] == r.row_index;
            s.menu.look.in_category = true;
            s.menu.look.row[tab] = r.row_index;
            s.menu.look.choosing = None;
            if r.left_arrow.is_some_and(|a| a.contains(px, py)) {
                act_on(s, LEFT);
                return true;
            }
            if r.right_arrow.is_some_and(|a| a.contains(px, py)) {
                act_on(s, RIGHT);
                return true;
            }
            let opens_list = values_of(s, &list[r.row_index]).is_some_and(|(count, _)| count > 2)
                || matches!(list[r.row_index], Item::Opt(o) if momentary(&s.opts[o]));
            if matches!(list[r.row_index], Item::Action(..)) || r.switch.is_some_and(|sw| sw.contains(px, py)) || was_selected || opens_list {
                act_on(s, CONFIRM);
                return true;
            }
            s.menu.note = None;
            return true;
        }
    }
    for &(key, rect) in &map.foot_buttons {
        if rect.contains(px, py) {
            let act = match key {
                'Y' => RESET_ALL,
                'X' => RESET,
                'A' => CONFIRM,
                _ => BACK,
            };
            act_on(s, act);
            return true;
        }
    }
    false
}

/// Shows the menu as it stands in the new look, from the next present on.
/// False if it cannot be (the caller shows the classic panel).
pub(super) fn show(s: &State) -> bool {
    if s.opts.is_empty() {
        return false;
    }
    static GDI_OK: OnceLock<bool> = OnceLock::new();
    if matches!(GDI_OK.get(), Some(false)) {
        return false;
    }
    let v = view(s);
    // Probe GDI capability once rather than rasterizing 320x180 on every key press.
    if !*GDI_OK.get_or_init(|| paint(&v, 320, 180).is_some()) {
        return false;
    }
    clear_hits();
    larp_gpu::overlay::show_painted(Arc::new(move |w, h| {
        let mut hits = LookHitMap::default();
        let Some(pic) = paint_with_hits(&v, w, h, Some(&mut hits)) else {
            clear_hits();
            return None;
        };
        *HIT_MAP.lock().unwrap_or_else(|e| e.into_inner()) = Some(hits);
        Some(pic)
    }));
    true
}

// ---------------------------------------------------------------- painting

type Rgb = (u8, u8, u8);

const WHITE: Rgb = (250, 248, 246);
const IVORY: Rgb = (255, 196, 146);
const LILAC: Rgb = (188, 186, 201);
const INK: Rgb = (23, 19, 26);
const PINK: Rgb = (255, 137, 111);
const DIM: Rgb = (174, 171, 190);

const TITLE_FACE: &str = "Segoe UI";
const HEAD_FACE: &str = "Segoe UI";
const BODY_FACE: &str = "Segoe UI";
const CHINESE_FACE: &str = "Microsoft YaHei UI";

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    clr_used: u32,
    clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[repr(C)]
struct GdiSize {
    cx: i32,
    cy: i32,
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    fn DeleteDC(hdc: *mut c_void) -> i32;
    fn CreateDIBSection(
        hdc: *mut c_void,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: *mut c_void,
        offset: u32,
    ) -> *mut c_void;
    fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
    fn DeleteObject(object: *mut c_void) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> *mut c_void;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn TextOutW(hdc: *mut c_void, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, count: i32, size: *mut GdiSize) -> i32;
    fn GdiFlush() -> i32;
}

const TRANSPARENT: i32 = 1;
const ANTIALIASED_QUALITY: u32 = 4;
const DEFAULT_CHARSET: u32 = 1;

type Font = (&'static str, u32, i32);

/// A DIB section to paint on: shapes into its pixels, text with GDI as it
/// comes (GDI leaves the alpha byte of the pixels it touched at 0, which
/// [`Canvas::finish`] makes solid).
struct Canvas {
    dc: *mut c_void,
    bitmap: *mut c_void,
    old: *mut c_void,
    bits: *mut u8,
    w: i32,
    h: i32,
    fonts: HashMap<Font, *mut c_void>,
    chinese: bool,
}

impl Canvas {
    fn new(w: u32, h: u32, chinese: bool) -> Option<Canvas> {
        let info = BitmapInfo {
            header: BitmapInfoHeader {
                size: size_of::<BitmapInfoHeader>() as u32,
                width: w as i32,
                height: -(h as i32),
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_pels_per_meter: 0,
                y_pels_per_meter: 0,
                clr_used: 0,
                clr_important: 0,
            },
            colors: [0],
        };
        // SAFETY: a DC and a DIB section of our own, released in `drop`.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT);
            Some(Canvas { dc, bitmap, old, bits: bits.cast(), w: w as i32, h: h as i32, fonts: HashMap::new(), chinese })
        }
    }

    fn px(&mut self) -> &mut [u8] {
        // SAFETY: the DIB section's pixels, 4 bytes each, ours while the canvas lives; GDI's
        // drawing so far is finished first.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize)
        }
    }

    fn font(&mut self, (face, px, weight): Font) -> *mut c_void {
        let face = if self.chinese { CHINESE_FACE } else { face };
        *self.fonts.entry((face, px, weight)).or_insert_with(|| {
            let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
            // SAFETY: a font of our own, deleted in `drop`.
            unsafe { CreateFontW(-(px as i32), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, name.as_ptr()) }
        })
    }

    fn width(&mut self, text: &str, font: Font) -> f32 {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = GdiSize { cx: 0, cy: 0 };
        // SAFETY: our DC and font; the text and size are ours.
        unsafe {
            SelectObject(self.dc, f);
            GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut size);
        }
        size.cx as f32
    }

    /// Text at `x` with its middle at `mid`.
    fn text(&mut self, x: f32, mid: f32, text: &str, font: Font, (r, g, b): Rgb) {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let top = mid - font.1 as f32 * if font.0 == BODY_FACE { 0.70 } else { 0.62 };
        // SAFETY: our DC and font; the text is ours.
        unsafe {
            SelectObject(self.dc, f);
            SetTextColor(self.dc, u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16);
            TextOutW(self.dc, x.round() as i32, top.round() as i32, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn text_right(&mut self, right: f32, mid: f32, text: &str, font: Font, rgb: Rgb) {
        let w = self.width(text, font);
        self.text(right - w, mid, text, font, rgb);
    }

    /// `text` cut with "…" to fit `room`.
    fn fitted(&mut self, text: &str, font: Font, room: f32) -> String {
        if self.width(text, font) <= room {
            return text.to_owned();
        }
        let chars: Vec<char> = text.chars().collect();
        for n in (0..chars.len()).rev() {
            let cut = chars[..n].iter().collect::<String>().trim_end().to_owned() + "…";
            if self.width(&cut, font) <= room {
                return cut;
            }
        }
        String::new()
    }

    /// `text` broken into lines no wider than `room`.
    fn wrap(&mut self, text: &str, font: Font, room: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        let cjk = text.chars().any(|c| larp_core::i18n::char_width(c) > 1);
        let pieces: Vec<String> =
            if cjk { text.chars().map(String::from).collect() } else { text.split_whitespace().map(|w| format!("{w} ")).collect() };
        for p in pieces {
            let next = format!("{line}{p}");
            if !line.is_empty() && self.width(next.trim_end(), font) > room {
                lines.push(line.trim_end().to_owned());
                line = p;
            } else {
                line = next;
            }
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_owned());
        }
        lines
    }

    /// `rgb` over pixel `(x, y)` by `a`; `solid`: the pixel becomes as solid as that much of it.
    fn put(px: &mut [u8], w: i32, h: i32, x: i32, y: i32, (r, g, b): Rgb, a: f32, solid: bool) {
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let a = a.min(1.0);
        let i = (y * w + x) as usize * 4;
        let p = &mut px[i..i + 4];
        p[0] = mix(p[0], b, a);
        p[1] = mix(p[1], g, a);
        p[2] = mix(p[2], r, a);
        if solid {
            let old = if p[3] == 0 { 255.0 } else { f32::from(p[3]) };
            p[3] = (old + (255.0 - old) * a).round().clamp(1.0, 255.0) as u8;
        }
    }

    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rgb: Rgb, a: f32, solid: bool) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
            let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
            for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
                let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, rgb, a * cx * cy, solid);
            }
        }
    }

    fn gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, left: Rgb, right: Rgb) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        let span = (x1 - x0).max(1.0);
        for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
            let t = ((x as f32 + 0.5 - x0) / span).clamp(0.0, 1.0);
            let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
            let c = mix_rgb(left, right, t);
            for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
                let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, c, cx * cy, true);
            }
        }
    }

    fn outline(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, rgb: Rgb, a: f32) {
        self.rect(x0, y0, x1, y0 + t, rgb, a, true);
        self.rect(x0, y1 - t, x1, y1, rgb, a, true);
        self.rect(x0, y0 + t, x0 + t, y1 - t, rgb, a, true);
        self.rect(x1 - t, y0 + t, x1, y1 - t, rgb, a, true);
    }

    /// A shape by its signed distance (negative inside) over its box, smoothed at the edge.
    fn shape(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), rgb: Rgb, a: f32, solid: bool, d: impl Fn(f32, f32) -> f32) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32 - 1).max(0)..(y1.ceil() as i32 + 1).min(h) {
            for x in (x0.floor() as i32 - 1).max(0)..(x1.ceil() as i32 + 1).min(w) {
                let cover = (0.5 - d(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    Self::put(px, w, h, x, y, rgb, a * cover, solid);
                }
            }
        }
    }

    fn capsule(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: Rgb) {
        let r = h / 2.0;
        let (ax, bx, cy) = (x + r, x + w - r, y + r);
        self.shape((x, y, x + w, y + h), rgb, 1.0, true, |px, py| {
            let qx = px.clamp(ax, bx);
            ((px - qx).powi(2) + (py - cy).powi(2)).sqrt() - r
        });
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, rgb: Rgb) {
        self.shape((cx - r, cy - r, cx + r, cy + r), rgb, 1.0, true, |px, py| ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r);
    }

    fn ring(&mut self, cx: f32, cy: f32, r: f32, t: f32, rgb: Rgb) {
        self.shape((cx - r - t, cy - r - t, cx + r + t, cy + r + t), rgb, 1.0, true, |px, py| {
            (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs() - t / 2.0
        });
    }

    fn line(&mut self, (ax, ay): (f32, f32), (bx, by): (f32, f32), t: f32, rgb: Rgb) {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let r = t / 2.0;
        let b = (ax.min(bx) - r, ay.min(by) - r, ax.max(bx) + r, ay.max(by) + r);
        self.shape(b, rgb, 1.0, true, |px, py| {
            let s = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
            ((px - ax - s * dx).powi(2) + (py - ay - s * dy).powi(2)).sqrt() - r
        });
    }

    /// A chevron pointing left or right, its middle at `(x, y)`, `h` high.
    fn chevron(&mut self, x: f32, y: f32, h: f32, right: bool, rgb: Rgb) {
        let w = h * 0.45 * if right { 1.0 } else { -1.0 };
        let t = (h * 0.13).max(1.4);
        self.line((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y), t, rgb);
        self.line((x + w / 2.0, y), (x - w / 2.0, y + h / 2.0), t, rgb);
    }

    /// The picture as RGBA: GDI's letters (alpha left at 0) made solid.
    fn finish(mut self) -> Vec<[u8; 4]> {
        self.px().chunks_exact(4).map(|p| [p[2], p[1], p[0], if p[3] == 0 { 255 } else { p[3] }]).collect()
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: objects created by `new` and `font`, deselected before deletion.
        unsafe {
            SelectObject(self.dc, self.old);
            for &f in self.fonts.values() {
                DeleteObject(f);
            }
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn mix(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round().clamp(0.0, 255.0) as u8
}

fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (mix(a.0, b.0, t), mix(a.1, b.1, t), mix(a.2, b.2, t))
}

/// The reference's measures scaled into the picture: `k` reference pixels to one, and the
/// 16:9 area's corner.
#[derive(Clone, Copy)]
struct Geo {
    k: f32,
    ox: f32,
    oy: f32,
    /// The text's own scale ([`TEXTS`]).
    text: f32,
}

impl Geo {
    fn x(&self, v: f32) -> f32 {
        self.ox + v * self.k
    }
    fn y(&self, v: f32) -> f32 {
        self.oy + v * self.k
    }
    fn s(&self, v: f32) -> f32 {
        v * self.k
    }
    fn px(&self, v: f32) -> u32 {
        (v * self.k * self.text).round().max(8.0) as u32
    }
}

/// A row's control at the right of the list, its middle at `mid`.
#[allow(clippy::too_many_arguments)]
fn draw_control(
    c: &mut Canvas,
    geo: Geo,
    control: Control,
    value: &str,
    values: &[String],
    mid: f32,
    arrow_right: f32,
    picked: bool,
    dim: bool,
    font: Font,
    label_end: f32,
    yes_no: (&str, &str),
) {
    let ink = if dim { DIM } else if picked { IVORY } else { WHITE };
    let chevron_h = geo.s(17.0);
    match control {
        Control::Switch(on) => {
            // The word, then the switch at the right.
            let (x, wd, ht) = (geo.x(arrow_right - 55.0), geo.s(61.0), geo.s(28.0));
            let track = if on { PINK } else { (96, 95, 116) };
            c.capsule(x, mid - ht / 2.0, wd, ht, track);
            let r = ht / 2.0 - geo.s(3.0);
            let cx = if on { x + wd - ht / 2.0 } else { x + ht / 2.0 };
            c.disc(cx, mid, r, WHITE);
            c.text_right(geo.x(arrow_right - 78.0), mid, if on { yes_no.0 } else { yes_no.1 }, font, ink);
        }
        Control::Run => {
            c.text_right(geo.x(arrow_right), mid, value, font, if picked { PINK } else { WHITE });
        }
        Control::Browse => {
            let end = geo.x(arrow_right - 35.0);
            c.text_right(end, mid, value, font, if picked { IVORY } else { LILAC });
            c.chevron(geo.x(arrow_right), mid, chevron_h, true, PINK);
        }
        Control::Choice => {
            let left = geo.x(arrow_right - 54.0);
            let right = geo.x(arrow_right);
            let end = if values.len() > 1 { left - geo.s(42.0) } else { right };
            let room = (end - label_end - geo.s(20.0)).max(geo.s(40.0));
            let shown = c.fitted(value, font, room);
            c.text_right(end, mid, &shown, font, ink);
            if values.len() > 1 {
                c.chevron(left, mid, chevron_h, false, ink);
                c.chevron(right, mid, chevron_h, true, ink);
            }
        }
    }
}

/// A button's word and its key at the foot, ending at `right`. Where it begins.
#[allow(clippy::too_many_arguments)]
fn foot_button(c: &mut Canvas, geo: Geo, right: f32, mid: f32, word: &str, key: char, v: &View, px: u32) -> f32 {
    let r = geo.s(17.0) * geo.text;
    let gap = geo.s(14.0) * geo.text;
    let key_font = (HEAD_FACE, geo.px(19.0), 400);
    let boxed = |c: &mut Canvas, k: &str| {
        let kw = c.width(k, key_font);
        let key_w = kw + geo.s(22.0);
        c.outline(right - key_w, mid - r, right, mid + r, geo.s(2.0).max(1.0), WHITE, 1.0);
        c.text(right - key_w + geo.s(11.0), mid, k, key_font, WHITE);
        key_w
    };
    let key_w = if v.pad {
        let cx = right - r;
        c.ring(cx, mid, r - geo.s(1.0), geo.s(2.2), WHITE);
        if v.sony {
            // Centre each symbol geometrically, independent of the installed font.
            let d = r * 0.41;
            let stroke = (r * 0.13).max(1.0);
            match key {
                'A' => {
                    c.line((cx - d, mid - d), (cx + d, mid + d), stroke, WHITE);
                    c.line((cx - d, mid + d), (cx + d, mid - d), stroke, WHITE);
                }
                'B' => c.ring(cx, mid, d * 1.22, stroke, WHITE),
                'X' => c.outline(cx - d, mid - d, cx + d, mid + d, stroke, WHITE, 1.0),
                _ => {
                    let top = (cx, mid - d * 1.3);
                    let left = (cx - d * 1.15, mid + d * 0.85);
                    let right = (cx + d * 1.15, mid + d * 0.85);
                    c.line(top, left, stroke, WHITE);
                    c.line(left, right, stroke, WHITE);
                    c.line(right, top, stroke, WHITE);
                }
            }
        } else {
            let k = key.to_string();
            let kf = (HEAD_FACE, geo.px(22.0), 600);
            let kw = c.width(&k, kf);
            c.text(cx - kw / 2.0, mid, &k, kf, WHITE);
        }
        2.0 * r
    } else {
        boxed(
            c,
            match key {
                'A' => "ENTER",
                'X' => "SPACE",
                'Y' => "F",
                _ => "ESC",
            },
        )
    };
    let font = (HEAD_FACE, px, 400);
    let ww = c.width(word, font);
    let x = right - key_w - gap - ww;
    c.text(x, mid, word, font, WHITE);
    x
}

/// The picture of `v` for an output `w` x `h`.
fn paint(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    paint_with_hits(v, w, h, None)
}

/// The picture of `v` for an output `w` x `h`, optionally populating `hits` with
/// the exact normalized hit-rectangles of every interactive element drawn.
fn paint_with_hits(v: &View, w: u32, h: u32, mut hits: Option<&mut LookHitMap>) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 64 || h < 36 {
        return None;
    }
    let (fw_px, fh_px) = (w as f32, h as f32);
    if let Some(hm) = hits.as_deref_mut() {
        *hm = LookHitMap { ask_reset: v.ask_reset, ..Default::default() };
    }
    let mut c = Canvas::new(w, h, v.chinese)?;
    let k = (w as f32 / 1920.0).min(h as f32 / 1080.0) * 0.90;
    let geo = Geo { k, ox: (w as f32 - 1920.0 * k) / 2.0, oy: (h as f32 - 1080.0 * k) / 2.0, text: v.text };
    // Fill the three surfaces by scanline, leaving the game visible at the edges.
    let alpha = (255.0 * (1.0 - f32::from(v.see) / 100.0)).round().max(1.0) as u8;
    let left = geo.x(0.0).max(0.0) as usize;
    let right = (geo.x(1920.0) as usize).min(w as usize);
    let rail = geo.x(286.0) as usize;
    for (y, row) in c.px().chunks_exact_mut(w as usize * 4).enumerate() {
        let inside = (geo.y(0.0)..geo.y(1080.0)).contains(&(y as f32));
        let body = (geo.y(106.0)..geo.y(962.0)).contains(&(y as f32));
        for (x, p) in row.chunks_exact_mut(4).enumerate() {
            let rgba = if !inside || x < left || x >= right {
                [0, 0, 0, 1]
            } else if !body {
                [38, 30, 31, alpha]
            } else if x < rail {
                [24, 17, 17, alpha]
            } else {
                [30, 20, 19, alpha]
            };
            p.copy_from_slice(&rgba);
        }
    }
    let line_t = geo.s(1.5).max(1.0);
    let tab_font = (TITLE_FACE, geo.px(22.0), 600);
    let heading_font = (HEAD_FACE, geo.px(29.0), 600);
    let label_font = (BODY_FACE, geo.px(24.0), 500);
    let help_font = (BODY_FACE, geo.px(23.0), 400);
    let brand = (TITLE_FACE, geo.px(40.0), 900);
    let brand_x = geo.x(34.0);
    c.text(brand_x, geo.y(53.0), "ZON", brand, WHITE);
    let suffix_x = brand_x + c.width("ZON", brand);
    c.text(suffix_x, geo.y(53.0), "X", brand, PINK);
    let version = larp_gpu::build_name().trim_start_matches("ZonX ");
    let version = c.fitted(version, tab_font, geo.s(108.0));
    let version_x = suffix_x + c.width("X", brand) + geo.s(14.0);
    c.text(version_x, geo.y(57.0), &version, tab_font, DIM);
    c.text(geo.x(310.0), geo.y(53.0), &v.title, heading_font, WHITE);
    let page_x = geo.x(310.0) + c.width(&v.title, heading_font) + geo.s(38.0);
    c.chevron(page_x, geo.y(53.0), geo.s(19.0), true, DIM);
    c.text(page_x + geo.s(35.0), geo.y(53.0), &v.tabs[v.tab].1, heading_font, IVORY);
    let find_rect = |x0,y0,x1,y1| HitRect::from_px(geo.x(x0), geo.y(y0), geo.x(x1), geo.y(y1), fw_px, fh_px);
    c.capsule(geo.x(1210.0), geo.y(21.0), geo.s(675.0), geo.s(64.0), (26, 26, 39));
    let hint = c.fitted(t("look.find"), label_font, geo.s(452.0));
    c.text(geo.x(1242.0), geo.y(53.0), &hint, label_font, WHITE);
    c.text_right(geo.x(1855.0), geo.y(53.0), "Ctrl + F", tab_font, IVORY);
    if let Some(hm) = hits.as_deref_mut() {
        hm.find = Some(find_rect(1210.0,21.0,1885.0,85.0));
    }
    for y in [105.0, 962.0] {
        c.rect(
            geo.x(0.0),
            geo.y(y),
            geo.x(1920.0),
            geo.y(y) + line_t,
            WHITE,
            0.16,
            false,
        );
    }
    let groups = v.tabs.iter().filter(|(group, _)| group.is_some()).count();
    let step = ((770.0 - 50.0 * groups as f32) / v.tabs.len().max(1) as f32).min(60.0);
    let mut rail_y = 120.0;
    for (i, (group, name)) in v.tabs.iter().enumerate() {
        if let Some(group) = group {
            let font = (HEAD_FACE, geo.px(19.0), 600);
            let label = c.fitted(group, font, geo.s(230.0));
            c.text(geo.x(30.0), geo.y(rail_y + 24.0), &label, font, IVORY);
            rail_y += 50.0;
        }
        let y = geo.y(rail_y);
        rail_y += step;
        let bottom = y + geo.s(step - 4.0);
        let active = i == v.tab;
        if active {
            c.rect(
                geo.x(12.0),
                y,
                geo.x(274.0),
                bottom,
                PINK,
                if v.in_category { 0.16 } else { 1.0 },
                !v.in_category,
            );
            c.rect(geo.x(12.0), y, geo.x(17.0), bottom, PINK, 1.0, true);
        }
        let mid = (y + bottom) / 2.0;
        let tab_ink = if active && !v.in_category {
            INK
        } else if active {
            PINK
        } else {
            LILAC
        };
        let label = c.fitted(name, tab_font, geo.s(228.0));
        c.text(geo.x(32.0), mid, &label, tab_font, tab_ink);
        if let Some(hm) = hits.as_deref_mut() {
            hm.tabs
                .push((i, HitRect::from_px(geo.x(12.0), y, geo.x(274.0), bottom, fw_px, fh_px)));
        }
    }
    let arrows = ("Segoe UI Symbol", geo.px(25.0), 600);
    c.text(
        geo.x(35.0),
        geo.y(922.0),
        "↑   ↓",
        arrows,
        if v.in_category { DIM } else { PINK },
    );
    if v.in_category && (v.choosing.is_some() || v.lines.get(v.picked).is_some_and(|l| !matches!(l.control, Control::Browse | Control::Run))) {
        c.text(geo.x(161.0), geo.y(922.0), "←   →", arrows, PINK);
    }
    // The top strip navigates sections while the picker page arrows navigate long lists. Give longer translated names more space.
    let shortcut = if v.sony { "L1 / R1" } else if v.pad { "LB / RB" } else { "Q / E" };
    let section_font = (HEAD_FACE, geo.px(23.0), 600);
    let widths: Vec<_> = v.sections.iter().map(|name| c.width(name, section_font) + geo.s(48.0)).collect();
    let strip_hint = if v.choosing.is_some() || v.sections.len() <= 1 { "" } else { shortcut };
    let room = geo.s(1560.0) - c.width(strip_hint, tab_font);
    let total = widths.iter().sum::<f32>().max(1.0);
    let mut x = geo.x(310.0);
    let (y0, y1) = (geo.y(113.0), geo.y(185.0));
    c.rect(geo.x(286.0), geo.y(106.0), geo.x(1920.0), y1, (21, 20, 31), 0.85, false);
    for (i, (name, width)) in v.sections.iter().zip(widths).enumerate() {
        let span = width * (room / total).min(1.0) + (room - total).max(0.0) / v.sections.len() as f32;
        let active = i == v.section;
        if active {
            c.rect(x, y0, x + span, y1, PINK, 0.10, false);
            c.rect(x, y1 - geo.s(4.0), x + span, y1, PINK, 1.0, true);
        }
        let label = c.fitted(name, section_font, (span - geo.s(16.0)).max(0.0));
        let center = x + (span - c.width(&label, section_font)) / 2.0;
        c.text(center, (y0 + y1) / 2.0, &label, section_font, if active { IVORY } else { LILAC });
        if let Some(hm) = hits.as_deref_mut() {
            hm.sections.push((i, HitRect::from_px(x, y0, x + span, y1, fw_px, fh_px)));
        }
        x += span;
    }
    c.text_right(geo.x(1884.0), (y0 + y1) / 2.0, strip_hint, tab_font, DIM);

    let top = 207.0;
    let left = 316.0;
    let right = 1882.0;
    let arrow = right - 34.0;
    let yes_no = (t("menu.choice.on"), t("menu.choice.off"));
    let row_h = if v.cheats && geo.text <= 1.15 { 54.0 } else { 63.0 };
    let row_box = row_h - 5.0;
    let rect = |x0, y0, x1, y1| HitRect::from_px(geo.x(x0), geo.y(y0), geo.x(x1), geo.y(y1), fw_px, fh_px);
    let muted_panel = (32, 32, 45);
    let focus_panel = (66, 45, 50);
    let bottom = 777.0;
    let chooser = v.choosing.filter(|&k| k < v.options.len());
    if let Some(cursor) = chooser {
        if let Some(hm) = hits.as_deref_mut() {
            hm.picker = Some((v.tab, v.first_row + v.picked));
        }
        let count = v.options.len();
        let pages = count.div_ceil(PAGE_SIZE);
        let page = cursor / PAGE_SIZE;
        let heading = c.fitted(&v.help_title, heading_font, geo.s(1040.0));
        c.text(geo.x(left), geo.y(244.0), &heading, heading_font, WHITE);
        if pages > 1 {
            let progress = format!("{}  /  {}", page + 1, pages);
            c.text_right(geo.x(right - 97.0), geo.y(244.0), &progress, tab_font, WHITE);
            c.text_right(geo.x(right - 278.0), geo.y(244.0), shortcut, tab_font, DIM);
            for (x, action) in [(right - 224.0, PREV_PAGE), (right - 30.0, NEXT_PAGE)] {
                c.capsule(geo.x(x - 27.0), geo.y(219.0), geo.s(54.0), geo.s(50.0), focus_panel);
                c.chevron(geo.x(x), geo.y(244.0), geo.s(18.0), action == NEXT_PAGE, PINK);
                if let Some(hm) = hits.as_deref_mut() {
                    hm.pages.push((action, rect(x - 30.0, 215.0, x + 30.0, 273.0)));
                }
            }
        } else {
            c.text_right(geo.x(right), geo.y(244.0), &v.words.options, tab_font, DIM);
        }
        let start = page * PAGE_SIZE;
        let width = if count > 7 { (right - left - 18.0) / 2.0 } else { right - left };
        for (i, (name, current)) in v.options.iter().enumerate().skip(start).take(PAGE_SIZE) {
            let x = left + ((i - start) / 7) as f32 * (width + 18.0);
            let y = 287.0 + ((i - start) % 7) as f32 * 68.0;
            let focused = i == cursor;
            let ink = if focused { INK } else if *current { IVORY } else { WHITE };
            c.rect(geo.x(x), geo.y(y), geo.x(x + width), geo.y(y + 61.0), if focused { PINK } else { muted_panel }, 1.0, true);
            let font = (BODY_FACE, geo.px(24.0), if focused { 700 } else { 500 });
            let text = c.fitted(name, font, geo.s(width - 96.0));
            c.text(geo.x(x + 24.0), geo.y(y + 30.0), &text, font, ink);
            if *current {
                c.text_right(geo.x(x + width - 25.0), geo.y(y + 30.0), "✓", arrows, ink);
            }
            if let Some(hm) = hits.as_deref_mut() {
                hm.options.push((i, rect(x, y, x + width, y + 61.0)));
            }
        }
    } else {
        const ROWS_SHOWN: usize = 9;
        let first = v.picked.saturating_sub(ROWS_SHOWN - 1);
        for (i, line) in v.lines.iter().enumerate().skip(first).take(ROWS_SHOWN) {
            let y = top + (i - first) as f32 * row_h;
            let mid = geo.y(y + row_box * 0.5);
            let picked = v.in_category && i == v.picked;
            let ink = if line.dim { DIM } else { WHITE };
            c.rect(geo.x(left), geo.y(y), geo.x(right), geo.y(y + row_box), if picked { focus_panel } else { muted_panel }, 0.96, false);
            if picked {
                c.rect(geo.x(left), geo.y(y), geo.x(left + 6.0), geo.y(y + row_box), PINK, 1.0, true);
            }
            let font = if picked { (BODY_FACE, geo.px(24.0), 700) } else { label_font };
            let name = c.fitted(&line.label, font, geo.s(818.0));
            c.text(geo.x(left + 26.0), mid, &name, font, ink);
            let end = geo.x(left + 26.0) + c.width(&name, font);
            draw_control(&mut c, geo, line.control, &line.value, &line.values, mid, arrow, picked, line.dim, label_font, end, yes_no);
            if let Some(hm) = hits.as_deref_mut() {
                let area = |a,b| rect(a, y, b, y + row_box);
                let (left_arrow, right_arrow, switch) = match line.control {
                    Control::Switch(_) => (None, None, Some(area(arrow - 166.0, right))),
                    Control::Choice if line.values.len() > 1 => (
                        Some(area(arrow - 81.0, arrow - 27.0)), Some(area(arrow - 27.0, right)), None),
                    _ => (None, None, None),
                };
                hm.rows.push(RowHit { row_index: v.first_row + i, rect: area(left, right), left_arrow, right_arrow, switch });
            }
        }
        if v.lines.len() > ROWS_SHOWN {
            let unit = (bottom - top) / v.lines.len() as f32;
            c.rect(geo.x(right + 12.0), geo.y(top + unit * first as f32), geo.x(right + 17.0),
                geo.y(top + unit * (first + ROWS_SHOWN) as f32), PINK, 1.0, true);
        }
    }

    // One persistent help area keeps descriptions and timing beside the focused setting.
    c.rect(geo.x(left), geo.y(bottom + 8.0), geo.x(right), geo.y(bottom + 10.0), WHITE, 0.18, false);
    let tag = v.timing.unwrap_or("");
    let tag_width = c.width(tag, tab_font);
    c.text_right(geo.x(right), geo.y(819.0), tag, tab_font, PINK);
    let heading = chooser.map(|i| v.options[i].0.as_str()).unwrap_or(&v.help_title);
    let heading = c.fitted(heading, tab_font, geo.s(right - left - 40.0) - tag_width);
    c.text(geo.x(left), geo.y(819.0), &heading, tab_font, IVORY);
    let detail = v.help_text.trim();
    let help = c.wrap(detail, help_font, geo.s(right - left));
    let dy = 30.0 * geo.text;
    let room = if v.notes.is_empty() { 90.0 } else { 62.0 };
    let max_lines = ((room / dy).floor() as usize).max(1);
    let mut yy = 859.0;
    for (i, text) in help.iter().take(max_lines).enumerate() {
        let line = if i + 1 == max_lines && help.len() > max_lines {
            c.fitted(&format!("{text}…"), help_font, geo.s(right - left))
        } else { text.clone() };
        c.text(geo.x(left), geo.y(yy), &line, help_font, WHITE);
        yy += dy;
    }
    let note = v.notes.iter().map(|n| n.trim().replace('\t', "  ")).filter(|n| !n.is_empty()).collect::<Vec<_>>().join("   ·   ");
    let font = (BODY_FACE, geo.px(20.0), 500);
    let note = c.fitted(&note, font, geo.s(right - left));
    c.text(geo.x(left), geo.y(932.0), &note, font, LILAC);

    // The foot: what the menu says, and the buttons.
    let foot_mid = geo.y(1036.0);
    let foot_px = geo.px(24.0);
    let foot_half_h = geo.s(24.0) * geo.text;
    let mut right = geo.x(1884.0);
    for (word, key) in v.words.buttons.iter().rev() {
        let action = v.lines.get(v.picked).is_some_and(|l| matches!(l.control, Control::Browse | Control::Run));
        if (!v.in_category || v.choosing.is_some() || action) && matches!(*key, 'X' | 'Y') { continue; }
        let btn_right = right;
        right = foot_button(&mut c, geo, right, foot_mid, word, *key, v, foot_px);
        if let Some(hm) = hits.as_deref_mut() {
            hm.foot_buttons.push((
                *key,
                HitRect::from_px(right - geo.s(6.0), foot_mid - foot_half_h, btn_right + geo.s(6.0), foot_mid + foot_half_h, fw_px, fh_px),
            ));
        }
        right -= geo.s(36.0);
    }
    if let Some(note) = &v.foot_note {
        let f = (BODY_FACE, geo.px(24.0), 400);
        let beside = right - geo.x(33.0);
        let (mid, room) = if c.width(note, f) <= beside { (foot_mid, beside) } else { (geo.y(990.0), geo.s(1851.0)) };
        let note = c.fitted(note, f, room);
        c.text(geo.x(33.0), mid, &note, f, PINK);
    }

    // Reset the tab? Over all of it.
    if v.ask_reset {
        c.rect(0.0, 0.0, w as f32, h as f32, (0x72, 0x3A, 0x60), 1.0, true);
        let big = (HEAD_FACE, geo.px(80.0), 400);
        let mut yy = 448.0;
        for l in c.wrap(&v.words.reset_title, big, geo.s(900.0)) {
            c.text(geo.x(480.0), geo.y(yy), &l, big, WHITE);
            yy += 86.0;
        }
        let ly = yy - 86.0 + 53.0;
        c.gradient(geo.x(480.0), geo.y(ly), geo.x(1130.0), geo.y(ly) + geo.s(2.0).max(1.0), PINK, mix_rgb(PINK, (0x72, 0x3A, 0x60), 0.8));
        let mut ty = ly + 45.0;
        for l in c.wrap(&v.words.reset_text, help_font, geo.s(620.0)) {
            c.text(geo.x(480.0), geo.y(ty), &l, help_font, WHITE);
            ty += 39.0;
        }
        let mut right = geo.x(1884.0);
        let no_right = right;
        right = foot_button(&mut c, geo, right, foot_mid, &v.words.no, 'B', v, foot_px);
        let no_left = right;
        right -= geo.s(36.0);
        let yes_right = right;
        let yes_left = foot_button(&mut c, geo, right, foot_mid, &v.words.yes, 'A', v, foot_px);
        if let Some(hm) = hits.as_deref_mut() {
            hm.reset_no = Some(HitRect::from_px(no_left - geo.s(6.0), foot_mid - foot_half_h, no_right + geo.s(6.0), foot_mid + foot_half_h, fw_px, fh_px));
            hm.reset_yes = Some(HitRect::from_px(yes_left - geo.s(6.0), foot_mid - foot_half_h, yes_right + geo.s(6.0), foot_mid + foot_half_h, fw_px, fh_px));
        }
    }
    if let Some(find) = &v.search {
        // The modal owns the entire hit map, including the area behind the results.
        if let Some(hm) = hits.as_deref_mut() {
            *hm = LookHitMap {find: Some(find_rect(320.,106.,1600.,962.)), ..Default::default()};
        }
        c.rect(geo.x(0.),geo.y(0.),geo.x(1920.),geo.y(1080.),(5,5,12),0.76,false);
        c.rect(geo.x(320.),geo.y(106.),geo.x(1600.),geo.y(962.),(26,26,39),1.,true);
        let query = if find.query.is_empty() { t("look.find").into() } else { format!("{}|", find.query) };
        let query = c.fitted(&query, heading_font, geo.s(930.));
        c.text(geo.x(366.),geo.y(169.),&query,heading_font,WHITE);
        let count = find.results.len();
        let position = format!("{}  /  {}", (find.selected + 1).min(count), count);
        c.text_right(geo.x(1550.),geo.y(169.),&position,tab_font,IVORY);
        c.rect(geo.x(360.),geo.y(216.),geo.x(1560.),geo.y(219.),PINK,1.,true);
        if count == 0 { c.text(geo.x(366.),geo.y(285.),t("look.no_matches"),label_font,WHITE); }
        let first = find.selected.saturating_sub(3).min(count.saturating_sub(7));
        for (i,dest) in find.results.iter().enumerate().skip(first).take(7) {
            let y = 244. + (i-first) as f32 * 87.;
            let active = i == find.selected;
            c.rect(geo.x(350.),geo.y(y),geo.x(1570.),geo.y(y+81.),if active {focus_panel} else {muted_panel},1.,true);
            if active { c.rect(geo.x(350.),geo.y(y),geo.x(356.),geo.y(y+81.),PINK,1.,true); }
            let name = c.fitted(&dest.name, label_font, geo.s(685.));
            let mut location = dest.path.as_str();
            if c.width(location, tab_font) > geo.s(438.) {
                location = location.split("  /  ").next().unwrap_or(location);
            }
            let path = c.fitted(location, tab_font, geo.s(438.));
            c.text(geo.x(380.),geo.y(y+40.),&name,label_font,if active {IVORY} else {WHITE});
            c.text_right(geo.x(1542.),geo.y(y+40.),&path,tab_font,LILAC);
            if let Some(hm) = hits.as_deref_mut() {
                hm.results.push((i,find_rect(350.,y,1570.,y+81.)));
            }
        }
        let keys = c.fitted(t("look.find_keys"), tab_font, geo.s(1180.));
        c.text(geo.x(364.),geo.y(903.),&keys,tab_font,WHITE);
    }
    Some((w, h, c.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untested_tabs() {
        assert_eq!(untested_tab("shadow_soft_shadows"), 1);
        assert_eq!(untested_tab("rt_local_shadows"), 1);
        assert_eq!(untested_tab("water_quality"), 3);
        assert_eq!(untested_tab("texture_distance_hd_models"), 2);
        assert_eq!(untested_tab("object_detail_distance"), 0);
        assert_eq!(untested_tab("lighting_quality"), 0);
    }

    fn validate_layout_table(
        layout_name: &str,
        layout: &[(&str, &[(&str, &[&str])])],
        expected_page: Page,
    ) -> Vec<&'static str> {
        validate_layout_table_with(layout_name, layout, expected_page, |k| super::super::extra::start(k).is_some())
    }

    fn validate_layout_table_with(
        layout_name: &str,
        layout: &[(&str, &[(&str, &[&str])])],
        expected_page: Page,
        has_start: impl Fn(&str) -> bool,
    ) -> Vec<&'static str> {
        let mut seen = Vec::new();
        let mut seen_markers = Vec::new();
        for (_, sections) in layout {
            for (_, keys) in *sections {
                for &k in *keys {
                    if let Some(start_key) = k.strip_prefix('+') {
                        assert!(
                            has_start(start_key),
                            "unknown start marker {k} in {layout_name}"
                        );
                        assert!(
                            larp_game::settings::SETTINGS.iter().all(|s| s.key != start_key),
                            "marker {k} in {layout_name} points to non-marker setting {start_key}"
                        );
                        assert!(
                            !seen_markers.contains(&k),
                            "marker {k} placed twice in {layout_name}"
                        );
                        seen_markers.push(k);
                        continue;
                    }
                    if k.starts_with('*') {
                        assert!(
                            star_item(k).is_some(),
                            "unknown marker {k} in {layout_name}"
                        );
                        assert!(
                            !seen_markers.contains(&k),
                            "marker {k} placed twice in {layout_name}"
                        );
                        seen_markers.push(k);
                        continue;
                    }
                    assert!(!seen.iter().any(|&s| s == k), "setting {k} placed twice in {layout_name}");
                    let setting = larp_game::settings::SETTINGS
                        .iter()
                        .find(|s| s.key == k)
                        .unwrap_or_else(|| panic!("unknown key {k} in {layout_name}"));
                    // The catalogue includes a separate page for session-only actions.
                    let page_ok = setting.page == expected_page
                        || (expected_page == Page::Picture && setting.page == Page::World);
                    assert!(
                        page_ok,
                        "key {k} in {layout_name} belongs to {:?}, expected {:?}",
                        setting.page, expected_page
                    );
                    seen.push(setting.key);
                }
            }
        }
        seen
    }

    #[test]
    fn every_tested_key_in_layout_resolves_to_a_picture_setting_or_marker() {
        validate_layout_table("LAYOUT", LAYOUT, Page::Picture);
    }

    #[test]
    fn every_untested_setting_is_explicitly_placed_once_in_untested_layout() {
        let seen = validate_layout_table("UNTESTED_LAYOUT", UNTESTED_LAYOUT, Page::Untested);
        for s in larp_game::settings::SETTINGS.iter().filter(|s| s.page == Page::Untested) {
            assert!(seen.contains(&s.key), "untested setting {} missing from UNTESTED_LAYOUT", s.key);
        }
    }

    #[test]
    fn tabs_place_every_option_including_fallbacks() {
        let opts = larp_game::settings::SETTINGS
            .iter()
            .map(|def| super::super::Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                launch: None, env: None,
            })
            .collect();
        let s = State {
            path: std::path::PathBuf::new(),
            file: super::super::file::File::parse(""),
            opts,
            menu: super::super::menu::Menu::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let built = tabs(&s);
        let mut placed_indices = Vec::new();
        let mut fallback_other = Vec::new();
        for t in &built {
            for sec in &t.sections {
                for item in &sec.items {
                    if let Item::Opt(o) | Item::Action(o, 0) = *item {
                        if matches!(*item, Item::Action(..)) && s.opts[o].def.key == "wanted" {
                            continue; // Shortcut, counted under its picker.
                        }
                        placed_indices.push(o);
                        if sec.title == "look.section.other" {
                            fallback_other.push(s.opts[o].def.key);
                        }
                    }
                }
            }
        }
        // World options are placed only while the world page is on.
        let placeable = larp_game::settings::SETTINGS
            .iter()
            .filter(|d| d.page != Page::World || crate::world::enabled())
            .count();
        assert_eq!(placed_indices.len(), placeable);
        assert!(
            fallback_other.iter().all(|&k| matches!(k, "hud_placement" | "hud_scale")),
            "unexpected setting fell back to look.section.other: {fallback_other:?}"
        );
        let explicit_untested_count: usize = UNTESTED_LAYOUT
            .iter()
            .flat_map(|(_, sections)| sections.iter())
            .flat_map(|(_, keys)| keys.iter())
            .filter(|k| !k.starts_with(['+', '*']))
            .count();
        let total_untested = larp_game::settings::SETTINGS
            .iter()
            .filter(|def| def.page == Page::Untested)
            .count();
        assert_eq!(explicit_untested_count, total_untested);
    }

    #[test]
    #[should_panic(expected = "unknown key bogus_setting_key in TEST_LAYOUT")]
    fn layout_validator_rejects_unknown_setting_key() {
        let bad: &[(&str, &[(&str, &[&str])])] = &[("look.tab.display", &[("look.section.output", &["bogus_setting_key"])])];
        validate_layout_table("TEST_LAYOUT", bad, Page::Picture);
    }

    #[test]
    #[should_panic(expected = "unknown start marker +nonexistent_preset in TEST_LAYOUT")]
    fn layout_validator_rejects_unknown_plus_marker() {
        let bad: &[(&str, &[(&str, &[&str])])] = &[("look.tab.quality", &[("look.section.presets", &["+nonexistent_preset"])])];
        validate_layout_table("TEST_LAYOUT", bad, Page::Untested);
    }

    #[test]
    #[should_panic(expected = "marker +taa in TEST_LAYOUT points to non-marker setting taa")]
    fn layout_validator_rejects_plus_marker_for_non_marker_setting() {
        let bad: &[(&str, &[(&str, &[&str])])] = &[("look.tab.graphics", &[("look.section.detail", &["+taa"])])];
        validate_layout_table_with("TEST_LAYOUT", bad, Page::Picture, |k| k == "taa");
    }

    #[test]
    fn start_markers_do_not_collide_with_settings_keys() {
        for start in super::super::extra::STARTS {
            assert!(
                larp_game::settings::SETTINGS.iter().all(|s| s.key != start.key),
                "start marker {} collides with SETTINGS key",
                start.key
            );
        }
    }

    #[test]
    fn untested_order_follows_cpu_gpu_layout() {
        assert!(untested_order("object_detail_distance") < untested_order("global_illumination_quality"));
        assert!(untested_order("global_illumination_quality") < untested_order("bvh_quality"));
        assert!(untested_order("bvh_quality") < untested_order("directional_shadow_quality"));
        assert!(untested_order("directional_shadow_quality") < untested_order("texture_streaming_quality"));
        assert!(untested_order("texture_streaming_quality") < untested_order("texture_distance_all"));
        assert!(untested_order("texture_distance_all") < untested_order("water_quality"));
        assert!(untested_order("water_quality") < untested_order("volumetrics_quality"));
        assert_eq!(untested_order("nonexistent_setting"), usize::MAX);
    }

    #[test]
    fn the_display_tab_has_the_hdr_and_screen_effect_rows_and_each_is_an_option() {
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display tab");
        let section = |title: &str| display.1.iter().find(|(t, _)| *t == title).map(|(_, keys)| *keys);
        assert_eq!(section("look.section.image"), Some(&["gamma", "exposure", "hdr", "hdr_paper_white", "hdr_peak_nits"][..]));
        assert_eq!(section("look.section.effects"), Some(&["vignette", "film_grain", "lens_flares", "depth_of_field", "dark_edges",
            "motion_blur", "motion_blur_limit", "motion_blur_scale"][..]));
        for key in ["hdr", "hdr_paper_white", "hdr_peak_nits", "vignette", "film_grain", "lens_flares", "motion_blur"] {
            assert!(larp_game::settings::SETTINGS.iter().any(|s| s.key == key), "{key} is no option");
            assert!(
                LAYOUT.iter().flat_map(|(_, sections)| sections.iter()).any(|(_, keys)| keys.contains(&key)),
                "{key} has no row"
            );
        }
    }

    #[test]
    fn controls_tab_includes_keyboard_driving_toggle() {
        let controls = LAYOUT
            .iter()
            .find(|(tab, _)| *tab == "look.tab.controls")
            .expect("controls tab");
        assert!(
            controls
                .1
                .iter()
                .any(|(_, items)| items.contains(&"*keyboard_driving"))
        );
    }

    #[test]
    fn resetting_a_tab_resets_its_menu_rows_too() {
        let dir = std::env::temp_dir().join(format!("larp-reset-tab-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = State {
            path: dir.join("options.ini"),
            file: super::super::file::File::parse(""),
            opts: vec![],
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        s.menu.look.in_category = true;
        s.menu.look.tab = tabs(&s).iter().position(|t| t.name == "look.tab.system").unwrap();
        menu::set_value(&mut s, "text", Some(TEXTS[1].0));
        menu::set_see(&mut s, 60);
        act_on(&mut s, RESET_ALL);
        act_on(&mut s, CONFIRM);
        assert_eq!(text_size(&s).0, TEXTS[0].0);
        assert_eq!(menu::see(&s), menu::SEE_DEFAULT);
        // A start option whose default is not its first value.
        s.menu.look.tab = tabs(&s).iter().position(|t| t.name == "look.tab.hud").unwrap();
        menu::set_value(&mut s, "panel_scale", Some("50"));
        act_on(&mut s, RESET_ALL);
        act_on(&mut s, CONFIRM);
        assert_eq!(menu::value(&s, "panel_scale"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn sample(ask_reset: bool) -> View {
        let row = |label: &str, control| Line {
            label: label.into(),
            value: "b".into(),
            values: vec!["a".into(), "b".into()],
            control,
            dim: false,
        };
        View {
            search: None,
            cheats: false,
            timing: None,
            in_category: true,
            sony: false,
            chinese: false,
            title: "ZONX SETTINGS".into(),
            tabs: (0..7).map(|i| (None, format!("TAB NUMBER {i}"))).collect(),
            sections: vec!["Section".into()],
            section: 0,
            first_row: 0,
            tab: 5,
            lines: vec![row("one", Control::Choice), row("two", Control::Switch(true))],
            picked: 0,
            help_title: "T".into(),
            help_text: "some help text that wraps".into(),
            options: vec![("a".into(), true), ("b".into(), false)],
            choosing: None,
            notes: vec!["note\tplain".into()],
            foot_note: Some("pending".into()),
            pad: false,
            ask_reset,
            see: 20,
            text: 1.0,
            words: Words {
                options: "Options".into(),
                buttons: [('Y', "RESET ALL"), ('X', "RESET"), ('A', "SELECT"), ('B', "BACK")].map(|(k, w)| (w.to_owned(), k)),
                reset_title: "RESET?".into(),
                reset_text: "text".into(),
                yes: "YES".into(),
                no: "NO".into(),
            },
        }
    }

    #[test]
    fn paints() {
        for ask in [false, true] {
            let (w, h, px) = paint(&sample(ask), 1280, 720).expect("painted");
            assert_eq!(px.len(), (w * h) as usize);
            assert!(px.iter().any(|p| p[3] == 255));
        }
        // The background is see-through.
        let (_, _, px) = paint(&sample(false), 1280, 720).unwrap();
        assert!(px.iter().any(|p| p[3] == 204));
    }

    #[test]
    fn paint_with_hits_records_tabs_rows_controls_options_footer_and_reset_dialog() {
        for (w, h) in [(1920, 1080), (3440, 1440)] {
            let mut hits = LookHitMap::default();
            let _ = paint_with_hits(&sample(false), w, h, Some(&mut hits)).expect("painted");
            assert!(!hits.ask_reset);
            assert_eq!(hits.tabs.len(), 7);
            assert!(!hits.tabs.is_empty(), "visible tabs at {w}x{h}");
            assert_eq!(hits.rows.len(), 2, "two data rows at {w}x{h}");
            assert_eq!(hits.rows[0].row_index, 0);
            assert!(hits.rows[0].left_arrow.is_some());
            assert!(hits.rows[0].right_arrow.is_some());
            assert!(hits.rows[0].switch.is_none());
            assert_eq!(hits.rows[1].row_index, 1);
            assert!(hits.rows[1].switch.is_some());
            assert!(hits.options.is_empty());
            let mut picker = sample(false);
            picker.choosing = Some(0);
            let mut pick_hits = LookHitMap::default();
            paint_with_hits(&picker, w, h, Some(&mut pick_hits)).unwrap();
            assert!(pick_hits.rows.is_empty());
            assert_eq!(pick_hits.options.len(), 2);
            assert_eq!(hits.foot_buttons.len(), 4);
            // Left and right arrows are horizontally ordered and disjoint.
            let la = hits.rows[0].left_arrow.unwrap();
            let ra = hits.rows[0].right_arrow.unwrap();
            assert!(la.x1 <= ra.x0 + 1e-4);

            let mut reset_hits = LookHitMap::default();
            let _ = paint_with_hits(&sample(true), w, h, Some(&mut reset_hits)).expect("painted");
            assert!(reset_hits.ask_reset);
            let yes = reset_hits.reset_yes.expect("yes button");
            let no = reset_hits.reset_no.expect("no button");
            assert!(yes.x1 < no.x0, "YES sits left of NO at {w}x{h}");
        }
    }

    fn preview_state() -> State {
        State {
            path: std::path::PathBuf::new(),
            file: super::super::file::File::parse(&super::super::file::default_text()),
            opts: larp_game::settings::SETTINGS
                .iter()
                .map(|def| super::super::Opt { def, wanted: None, running: None, queued: None, title: None, launch: None, env: None })
                .collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        }
    }

    #[test]
    fn cheats_contain_only_session_actions_and_never_hide_saved_settings() {
        let s = preview_state();
        for enabled in [false, true] {
            let pages = catalogue(&s, enabled);
            assert_eq!(pages.iter().any(|t| t.name == "look.tab.cheats"), enabled);
            let mut seen = Vec::new();
            for page in &pages {
                for item in rows(page) {
                    assert!(!seen.contains(&item), "duplicate {item:?}");
                    seen.push(item);
                    let is_cheat = page.name == "look.tab.cheats";
                    match item {
                        Item::Opt(i) | Item::Action(i, _) => {
                            assert_eq!(s.opts[i].def.page == Page::World, is_cheat);
                            assert_eq!(s.opts[i].def.target.kept(), !is_cheat);
                        }
                        _ => assert!(!is_cheat),
                    }
                }
            }
            for (i, o) in s.opts.iter().enumerate() {
                assert_eq!(seen.contains(&Item::Opt(i)) || seen.contains(&Item::Action(i, 0)), enabled || o.def.page != Page::World, "{}", o.def.key);
            }
        }
    }

    #[test]
    fn multiframe_tab_shares_launcher_choices_and_limits_rates() {
        let mut s = preview_state();
        let dir = std::env::temp_dir().join(format!("zonx-mfg-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin/zonx.ps1"), "").unwrap();
        let ini = dir.join("launcher.ini");
        std::fs::write(&ini, "RESOLUTION=2560x1600\nMFG_MODE=FSR 4\nMFG_RATE=5x\n").unwrap();
        s.path = dir.join("data/7952987A/settings.ini");
        assert!(focus_multiframe(&mut s));
        let v = view(&s);
        assert_eq!(v.lines.len(), 5);
        assert!(matches!(rows(&tabs(&s)[s.menu.look.tab])[3], Item::Opt(i) if s.opts[i].def.key == "antilag2"));
        assert_eq!(v.lines[2].values, ["Auto", "3.1", "4.x"]);
        act_on(&mut s, DOWN);
        act_on(&mut s, DOWN);
        act_on(&mut s, RIGHT);
        assert_eq!(view(&s).lines[2].value, "3.1");
        act_on(&mut s, UP);
        act_on(&mut s, UP);
        assert_eq!(v.lines[0].values, ["Custom", "FSR", "DLSS + OptiScaler"]);
        assert_eq!(v.lines[1].value, "2x");
        assert_eq!(v.lines[1].values, ["2x", "3x", "4x"]);
        act_on(&mut s, DOWN);
        for expected in ["3x", "4x", "2x", "3x"] {
            act_on(&mut s, RIGHT);
            assert_eq!(view(&s).lines[1].value, expected);
            assert_eq!(view(&s).lines.len(), if expected == "2x" { 5 } else { 4 });
        }
        act_on(&mut s, UP);
        act_on(&mut s, RIGHT);
        let v = view(&s);
        assert_eq!(v.lines[1].value, "4x");
        assert_eq!(v.lines[1].values, ["1x", "2x", "3x", "4x"]);
        act_on(&mut s, DOWN);
        act_on(&mut s, RIGHT);
        assert_eq!(view(&s).lines[1].value, "1x");
        act_on(&mut s, UP);
        let text = std::fs::read_to_string(&ini).unwrap();
        assert!(text.contains("RESOLUTION=2560x1600") && text.contains("MFG_MODE=DLSS"));
        assert!(text.contains("FSR_VERSION=3.1"));
        assert!(text.contains("MFG_RATE=1x") && text.contains("MFG_FSR_RATE=3x"));
        act_on(&mut s, RIGHT);
        assert_eq!(view(&s).lines[0].value, "Custom");
        assert!(view(&s).lines.len() > 2);
        act_on(&mut s, RIGHT);
        assert_eq!(view(&s).lines[1].value, "3x");
        std::fs::remove_file(ini).unwrap();
        std::fs::remove_file(dir.join("bin/zonx.ps1")).unwrap();
        std::fs::remove_dir(dir.join("bin")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn every_visible_setting_has_explanatory_help() {
        let mut s = preview_state();
        let pages = tabs(&s);
        s.menu.look.row.resize(pages.len(), 0);
        for (page, tab) in pages.iter().enumerate() {
            s.menu.look.tab = page;
            for (row, item) in rows(tab).iter().enumerate() {
                s.menu.look.row[page] = row;
                let v = view(&s);
                let help = v.help_text.trim();
                assert!(!help.is_empty() && !help.starts_with("look.") && help != v.help_title, "{item:?}");
                assert!(help.chars().any(char::is_alphabetic), "{item:?} has only numbers");
            }
        }
    }

    #[test]
    fn section_shortcuts_jump_to_the_correct_rows_without_changing_values() {
        let mut s = preview_state();
        for (i, page) in tabs(&s).iter().enumerate() {
            s.menu.look.tab = i;
            s.menu.look.in_category = false;
            act_on(&mut s, PREV_PAGE);
            assert!(s.menu.look.in_category);
            assert_eq!(view(&s).section, page.sections.len() - 1);
            let mut start = 0;
            for (j, section) in page.sections.iter().enumerate() {
                act_on(&mut s, NEXT_PAGE);
                let v = view(&s);
                assert_eq!(v.section, j);
                assert_eq!(v.first_row, start);
                assert_eq!(v.lines.len(), section.items.len());
                assert_eq!(v.picked, 0);
                assert_eq!(s.menu.look.row[i], start);
                start += section.items.len();
            }
        }
        assert!(s.opts.iter().all(|o| o.wanted.is_none() && o.queued.is_none()));
    }

    #[test]
    fn switch_defaults_resolve_before_the_first_click() {
        let s = preview_state();
        let mut opt = s.opts.into_iter().find(|o| o.def.key == "weather_frozen").unwrap();
        assert_eq!(switch_state(&opt), Some(false));
        opt.wanted = Some(1);
        assert_eq!(switch_state(&opt), Some(true));
    }

    #[test]
    fn picker_paging_reaches_every_model_including_an_incomplete_last_page() {
        for n in 1..160 {
            for cursor in 0..n {
                for backwards in [true, false] {
                    let next = page_step(cursor, n, backwards);
                    assert!(next < n);
                    if n > PAGE_SIZE { assert_ne!(cursor / PAGE_SIZE, next / PAGE_SIZE); }
                }
            }
        }
    }

    #[test]
    fn vehicle_picker_starts_on_a_model_and_browsing_has_no_side_effects() {
        let mut s = preview_state();
        let pages = tabs(&s);
        let Some(tab) = pages.iter().position(|tab| tab.name == "look.tab.cheats") else { return };
        let list = rows(&pages[tab]);
        let at = list.iter().position(|i| matches!(*i, Item::Opt(o) if s.opts[o].def.key == "spawn_cars")).unwrap();
        s.menu.look.tab = tab;
        s.menu.look.row = vec![0; pages.len()];
        s.menu.look.row[tab] = at;
        s.menu.look.in_category = true;
        act_on(&mut s, CONFIRM);
        let v = view(&s);
        assert_eq!(v.choosing, Some(0));
        assert_eq!(v.options.len(), larp_game::vehicles::CARS.len());
        assert!(v.options[0].0.contains("Buccaneer"));
        assert!(!v.lines[v.picked].value.contains("none"));
        act_on(&mut s, NEXT_PAGE);
        assert_eq!(s.menu.look.choosing, Some(PAGE_SIZE));
        act_on(&mut s, PREV_PAGE);
        assert_eq!(s.menu.look.choosing, Some(0));
        act_on(&mut s, BACK);
        assert!(s.menu.look.choosing.is_none());
        assert!(s.opts.iter().all(|o| o.wanted.is_none() && o.queued.is_none()));
    }

    #[test]
    fn search_navigates_without_applying_and_esc_restores_the_original_focus() {
        let mut s = preview_state();
        let start = s.file.text();
        let search = search_keys(&s, &[0x11,0x46], &[0x11]);
        assert!(update_search(&mut s, search));
        for key in b"FRAME G" {
            let update = search_keys(&s, &[*key], &[]);
            assert!(update_search(&mut s, update));
            assert!(search_keys(&s, &[*key], &[*key]).is_none());
        }
        assert_eq!(s.menu.look.search.as_ref().unwrap().query, "frame g");
        assert!(!s.menu.look.search.as_ref().unwrap().results.is_empty());
        act_on(&mut s, BACK);
        assert!(s.menu.look.search.is_none());
        assert_eq!(s.menu.look.tab, 0);
        s.menu.look.search = Some(find_rows(&s, "frame generation method".into()));
        let mut hits = LookHitMap::default();
        paint_with_hits(&view(&s), 1280,720,Some(&mut hits)).unwrap();
        assert!(!hits.results.is_empty() && hits.rows.is_empty() && hits.tabs.is_empty());
        act_on(&mut s, CONFIRM);
        let page = s.menu.look.tab;
        assert!(matches!(rows(&tabs(&s)[page])[s.menu.look.row[page]], Item::Opt(i)
            if s.opts[i].def.key == "frame_generator"));
        assert_eq!(s.file.text(),start);
    }

    #[test]
    fn search_highlights_vehicle_without_spawning() {
        let mut s = preview_state();
        if !crate::world::enabled() { return; }
        s.menu.look.search = Some(find_rows(&s, "buccaneer".into()));
        act_on(&mut s, CONFIRM);
        let v = view(&s);
        assert!(v.options[v.choosing.unwrap()].0.to_lowercase().contains("buccaneer"));
        act_on(&mut s, BACK);
        assert!(s.opts.iter().all(|o| o.wanted.is_none() && o.queued.is_none()));
    }

    #[test]
    fn clear_wanted_is_one_press_and_keeps_the_level_picker_and_toggle() {
        let mut s = preview_state();
        let pages = tabs(&s);
        let Some(tab) = pages.iter().position(|tab| tab.name == "look.tab.cheats") else { return };
        let list = rows(&pages[tab]);
        let at = list.iter().position(|item| matches!(*item,
            Item::Action(i, 0) if s.opts[i].def.key == "wanted")).unwrap();
        assert!(matches!(list[at+1], Item::Opt(i) if s.opts[i].def.key == "wanted"));
        let Item::Opt(toggle) = list[at+2] else { panic!("missing Never wanted") };
        assert_eq!(s.opts[toggle].def.key, "never_wanted");
        s.menu.look.tab = tab;
        s.menu.look.row = vec![0; pages.len()];
        s.menu.look.row[tab] = at;
        s.menu.look.in_category = true;
        let old = s.file.text();
        let before = crate::world::queued_clears();
        for press in 1..=2 {
            act_on(&mut s, CONFIRM);
            assert!(s.menu.look.choosing.is_none());
            assert_eq!(crate::world::queued_clears(), before + press);
        }
        assert!(s.opts[toggle].wanted.is_none());
        act_on(&mut s, DOWN);
        act_on(&mut s, CONFIRM);
        assert_eq!(s.menu.look.choosing, Some(0));
        act_on(&mut s, DOWN);
        act_on(&mut s, BACK);
        assert_eq!(crate::world::queued_clears(), before + 2);
        act_on(&mut s, CONFIRM);
        assert_eq!(view(&s).options.iter().map(|(name,_)| name.as_str()).collect::<Vec<_>>(), ["1","2","3","4","5","6"]);
        let sixes = crate::world::queued_sixes();
        act_on(&mut s, UP);
        act_on(&mut s, CONFIRM);
        assert_eq!(crate::world::queued_sixes(), sixes + 1);
        assert_eq!(s.file.text(), old);
    }

    #[test]
    fn single_press_commands_repeat_without_editing_preferences() {
        let mut s = preview_state();
        let pages = tabs(&s);
        let Some(tab) = pages.iter().position(|tab| tab.name == "look.tab.cheats") else { return };
        let list = rows(&pages[tab]);
        let at = list.iter().position(|item| matches!(*item,
            Item::Action(i, 0) if s.opts[i].def.key == "player")).unwrap();
        s.menu.look.tab = tab;
        s.menu.look.row = vec![0; pages.len()];
        s.menu.look.row[tab] = at;
        s.menu.look.in_category = true;
        let old = s.file.text();
        let before = crate::world::queued_heals();
        act_on(&mut s, RIGHT);
        assert_eq!(crate::world::queued_heals(), before);
        for press in 1..=2 {
            act_on(&mut s, CONFIRM);
            assert!(s.menu.look.choosing.is_none());
            assert_eq!(crate::world::queued_heals(), before + press);
        }
        assert_eq!(s.file.text(), old);
    }

    #[test]
    fn actions_are_direct_and_advanced_pages_show_the_warning() {
        let mut s = preview_state();
        let pages = catalogue(&s, true);
        let cheat = pages.iter().find(|t| t.name == "look.tab.cheats").unwrap();
        assert_eq!(rows(cheat).iter().filter(|i| matches!(i, Item::Action(..))).count(), 9);
        assert!(cheat.sections.iter().all(|section| section.items.len() <= 9));
        let all = tabs(&s);
        s.menu.look.row.resize(all.len(), 0);
        for (i,page) in all.iter().enumerate() {
            if UNTESTED_LAYOUT.iter().any(|(key,_)| *key == page.name) {
                s.menu.look.tab = i;
                assert!(view(&s).notes[0].starts_with("Warning!"));
            }
        }
    }

    #[test]
    fn long_lists_keep_the_chosen_value_visible_above_the_footer() {
        let mut v = sample(false);
        v.text = 1.4;
        v.help_text = "A long description ".repeat(100);
        v.options = (0..100).map(|i| (i.to_string(), i == 0)).collect();
        v.choosing = Some(99);
        v.first_row = 16;
        let mut hits = LookHitMap::default();
        paint_with_hits(&v, 1280, 720, Some(&mut hits)).unwrap();
        assert!(hits.rows.is_empty());
        assert_eq!(hits.picker, Some((v.tab, 16 + v.picked)));
        assert_eq!(hits.pages.len(), 2);
        let (index, rect) = hits.options.last().unwrap();
        assert_eq!(*index, 99);
        assert!(rect.y1 < 0.85);
    }

    #[test]
    fn sidebar_navigation_keeps_each_category_selection_for_keys_and_pad() {
        for pad in [false, true] {
            let mut s = preview_state();
            s.menu.look.pad = pad;
            let count = tabs(&s).len();
            act_on(&mut s, UP);
            assert_eq!(s.menu.look.tab, count - 1);
            act_on(&mut s, DOWN);
            assert_eq!(s.menu.look.tab, 0);
            act_on(&mut s, CONFIRM);
            assert!(s.menu.look.in_category);
            act_on(&mut s, DOWN);
            assert_eq!(s.menu.look.row[0], 1);
            act_on(&mut s, BACK);
            assert!(!s.menu.look.in_category);
            act_on(&mut s, CONFIRM);
            assert_eq!(s.menu.look.row[0], 1);
            assert_eq!(view(&s).pad, pad);
            act_on(&mut s, UP);
            assert_eq!(s.menu.look.row[0], 0);
            act_on(&mut s, RESET_ALL);
            assert!(s.menu.look.ask_reset);
            act_on(&mut s, BACK);
            assert!(!s.menu.look.ask_reset);
        }
    }

    #[test]
    fn mouse_can_open_a_picker_from_a_pad_rendered_menu() {
        let mut s = preview_state();
        s.menu.look.pad = true;
        s.menu.look.row = vec![0; tabs(&s).len()];
        let mut hits = LookHitMap::default();
        paint_with_hits(&view(&s), 1280, 720, Some(&mut hits)).expect("pad menu");
        let row = hits.rows[1];
        let r = row.rect;
        assert!(click_picture(&mut s, &hits, (r.x0 + r.x1) / 2., (r.y0 + r.y1) / 2.));
        assert_eq!(s.menu.look.row[0], row.row_index);
        assert!(s.menu.look.choosing.is_some());
        assert!(!s.menu.look.pad);
        act_on(&mut s, BACK);
        assert!(s.menu.look.choosing.is_none());
    }

    #[test]
    fn every_real_tab_has_exact_non_overlapping_hit_rects_for_all_visible_controls() {
        let mut s = preview_state();
        let all_tabs = tabs(&s);
        assert!(!all_tabs.is_empty(), "expected at least one settings tab");
        s.menu.look.row.resize(all_tabs.len(), 0);

        for tab_idx in 0..all_tabs.len() {
            s.menu.look.tab = tab_idx;
            let v = view(&s);
            let mut hits = LookHitMap::default();
            let _ = paint_with_hits(&v, 1920, 1080, Some(&mut hits)).expect("painted tab");

            let expected_rows: Vec<_> = v.lines.iter().take(9).enumerate()
                .map(|(i, line)| (i, line.control, line.values.len())).collect();
            assert_eq!(hits.sections.len(), all_tabs[tab_idx].sections.len());
            for pair in hits.sections.windows(2) {
                assert!(pair[0].1.x1 <= pair[1].1.x0);
            }
            assert!(
                !expected_rows.is_empty(),
                "tab {tab_idx} ({}) should have visible controls",
                all_tabs[tab_idx].name
            );
            assert_eq!(
                hits.rows.len(),
                expected_rows.len(),
                "tab {tab_idx} ({}) hit-rect count drifted from visible rows",
                all_tabs[tab_idx].name
            );
            for (pair_idx, (hit, &(exp_idx, exp_ctrl, exp_vals))) in
                hits.rows.iter().zip(&expected_rows).enumerate()
            {
                assert_eq!(hit.row_index, exp_idx, "tab {tab_idx} row {pair_idx} index");
                assert!(
                    hit.rect.x0 >= 0.0 && hit.rect.x0 < hit.rect.x1 && hit.rect.x1 <= 1.0,
                    "tab {tab_idx} row {exp_idx} x bounds: {:?}",
                    hit.rect
                );
                assert!(
                    hit.rect.y0 >= 0.0 && hit.rect.y0 < hit.rect.y1 && hit.rect.y1 <= 1.0,
                    "tab {tab_idx} row {exp_idx} y bounds: {:?}",
                    hit.rect
                );
                if pair_idx > 0 {
                    assert!(
                        hits.rows[pair_idx - 1].rect.y1 <= hit.rect.y0 + 1e-4,
                        "tab {tab_idx} rows overlap vertically"
                    );
                }
                match exp_ctrl {
                    Control::Switch(_) => {
                        assert!(hit.switch.is_some(), "tab {tab_idx} row {exp_idx} missing switch rect");
                        assert!(hit.left_arrow.is_none() && hit.right_arrow.is_none());
                    }
                    Control::Choice if exp_vals > 1 => {
                        assert!(hit.left_arrow.is_some() && hit.right_arrow.is_some(), "tab {tab_idx} row {exp_idx} missing cycle arrows");
                        assert!(hit.switch.is_none());
                    }
                    Control::Run | Control::Browse | Control::Choice => {
                        assert!(hit.switch.is_none() && hit.left_arrow.is_none() && hit.right_arrow.is_none());
                    }
                }
            }

            assert!(
                hits.tabs.iter().any(|&(idx, _)| idx == tab_idx),
                "active tab {tab_idx} missing from tab hit rects"
            );
            assert_eq!(hits.tabs.len(), v.tabs.len());
            for w_pair in hits.tabs.windows(2) {
                assert!(w_pair[0].1.y1 <= w_pair[1].1.y0 + 1e-4, "tab {tab_idx} sidebar rects overlap");
            }
            assert_eq!(hits.foot_buttons.len(), 2, "tab {tab_idx} footer button count");
        }
    }

    #[test]
    fn ultrawide_and_letterbox_client_coords_map_cleanly_and_bars_miss() {
        // 32:9 pillarboxed middle rect [0.25..0.75] x [0..1]
        let uw = [0.25, 0.0, 0.75, 1.0];
        assert_eq!(map_to_picture_in_rect(0.10, 0.50, uw), None);
        assert_eq!(map_to_picture_in_rect(0.90, 0.50, uw), None);
        let (u, v) = map_to_picture_in_rect(0.50, 0.50, uw).unwrap();
        assert!((u - 0.5).abs() < 1e-5 && (v - 0.5).abs() < 1e-5);
        let (u_l, _) = map_to_picture_in_rect(0.375, 0.25, uw).unwrap();
        assert!((u_l - 0.25).abs() < 1e-5);

        // 16:10 letterboxed middle rect [0..1] x [0.05..0.95]
        let lb = [0.0, 0.05, 1.0, 0.95];
        assert_eq!(map_to_picture_in_rect(0.50, 0.02, lb), None);
        assert_eq!(map_to_picture_in_rect(0.50, 0.98, lb), None);
        let (u, v) = map_to_picture_in_rect(0.50, 0.50, lb).unwrap();
        assert!((u - 0.5).abs() < 1e-5 && (v - 0.5).abs() < 1e-5);
    }

    /// A picture of the look in `LARP_MENU_SHOT` (a .ppm file), to compare with Darner's.
    #[test]
    #[ignore = "writes a picture; run with LARP_MENU_SHOT"]
    fn look_picture() {
        let Some(path) = std::env::var_os("LARP_MENU_SHOT") else { return };
        let mut s = preview_state();
        if let Ok(mode) = std::env::var("ZONX_MFG_PREVIEW") {
            s.menu.launcher.set(HashMap::from([("mfg_mode".to_owned(), mode), ("mfg_rate".to_owned(), "4x".to_owned())])).unwrap();
        }
        let pages = tabs(&s);
        s.menu.look.row = vec![0; pages.len()];
        if let Ok(page) = std::env::var("LARP_SHOT_PAGE") {
            s.menu.look.tab = pages.iter().position(|tab| tab.name == page).expect("unknown preview page");
        }
        let row = std::env::var("LARP_SHOT_ROW").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        s.menu.look.row[s.menu.look.tab] = row;
        s.menu.look.in_category = std::env::var_os("LARP_SHOT_SIDEBAR").is_none();
        s.menu.look.pad = std::env::var_os("LARP_SHOT_PAD").is_some();
        if std::env::var_os("LARP_SHOT_CHOOSER").is_some() {
            act_on(&mut s, CONFIRM);
        }
        if let Ok(q) = std::env::var("ZONX_FIND_PREVIEW") {
            s.menu.look.search = Some(find_rows(&s, q));
        }
        let (w, h, px) = paint(&view(&s), 1280, 720).unwrap();
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in px {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, ppm).unwrap();
    }
}
