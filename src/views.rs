use std::time::Instant;

use crate::library::{wallpaper_key, ResolutionPreset, QualityPreset};
use crate::state::{Action, AppState, Modal, SortBy, Tab, ToastKind};
use crate::text::{Align, FontId, TextRenderer};
use crate::theme::*;
use crate::ui::{TextureKey, Ui, UiKey};
use crate::wallpaper::WallpaperSettings;

pub const ICON_SEARCH: &str = "\u{E721}";
pub const ICON_SETTINGS: &str = "\u{E713}";
pub const ICON_FILTER: &str = "\u{E71C}";
pub const ICON_CHEVRON_DOWN: &str = "\u{E70D}";
pub const ICON_CHEVRON_UP: &str = "\u{E70E}";
pub const ICON_FOLDER_OPEN: &str = "\u{E838}";
pub const ICON_SAVE: &str = "\u{E74E}";
pub const ICON_ADD: &str = "\u{E710}";
pub const ICON_CLOSE: &str = "\u{E8BB}";
pub const ICON_MINIMIZE: &str = "\u{E921}";
pub const ICON_MAXIMIZE: &str = "\u{E922}";
pub const ICON_RESTORE: &str = "\u{E923}";
pub const ICON_MONITOR: &str = "\u{E7F4}";
pub const ICON_PHONE: &str = "\u{E8EA}";
pub const ICON_PLAY: &str = "\u{E768}";
pub const ICON_UPLOAD: &str = "\u{E898}";
pub const ICON_REPAIR: &str = "\u{E90F}";
pub const ICON_PICTURE: &str = "\u{E8B9}";
pub const ICON_CHECK: &str = "\u{E73E}";
pub const ICON_INFO: &str = "\u{E946}";
pub const ICON_WARNING: &str = "\u{E7BA}";
pub const ICON_DELETE: &str = "\u{E74D}";
pub const ICON_CHEVRON_RIGHT: &str = "\u{E76C}";
pub const ICON_LIGHTNING: &str = "\u{E945}";
pub const ICON_EXPLORE: &str = "\u{E8FD}";
pub const ICON_SORT: &str = "\u{E8CB}";
pub const ICON_POWER: &str = "\u{E7E8}";
pub const ICON_REFRESH: &str = "\u{E72C}";
pub const ICON_STOP: &str = "\u{E71A}";

const TITLE_H: f32 = 32.0;
const BOTTOM_H: f32 = 84.0;
const PREVIEW_W: f32 = 318.0;
const GRID_TOP: f32 = 170.0;
const CARD_W: f32 = 126.0;
const CARD_THUMB_H: f32 = 92.0;
const CARD_LABEL_H: f32 = 38.0;
const CARD_H: f32 = 130.0;
const CARD_GAP: f32 = 8.0;
const ROW_GAP: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnStyle {
    Accent,
    Dark,
    Ghost,
    Danger,
    Tab,
    TabSelected,
    TitleGhost,
    TitleClose,
    BlueChevron,
    SmallDark,
}

fn icon_glyph(ui: &mut Ui, tr: &mut TextRenderer, glyph: &str, center_x: f32, center_y: f32, size: f32, color: [f32; 4]) {
    ui.text_centered_y(glyph, center_x, center_y, size, color, FontId::Icons, Align::Center, None, tr);
}

fn button_colors(style: BtnStyle, hovered: bool, pressed: bool) -> ([f32; 4], [f32; 4], [f32; 4], f32) {
    match style {
        BtnStyle::Accent => {
            let fill = if pressed { ACCENT_PRESSED } else if hovered { ACCENT_HOVER } else { ACCENT };
            (fill, [0.0; 4], TEXT_ON_ACCENT, 3.0)
        }
        BtnStyle::Dark => {
            let fill = if pressed { BG_BUTTON_PRESSED } else if hovered { BG_BUTTON_HOVER } else { BG_BUTTON };
            (fill, BORDER, TEXT, 3.0)
        }
        BtnStyle::Ghost => {
            let fill = if pressed { rgba(255, 255, 255, 0.05) } else if hovered { rgba(255, 255, 255, 0.09) } else { rgba(255, 255, 255, 0.0) };
            (fill, [0.0; 4], TEXT, 3.0)
        }
        BtnStyle::Danger => {
            let fill = if pressed { rgba(120, 40, 48, 1.0) } else if hovered { rgba(160, 55, 65, 1.0) } else { rgba(122, 46, 53, 1.0) };
            (fill, rgba(200, 90, 100, 0.8), TEXT_BRIGHT, 3.0)
        }
        BtnStyle::Tab => {
            let fill = if pressed { BG_TAB } else if hovered { BG_TAB_HOVER } else { BG_TAB };
            (fill, BORDER, TEXT, 3.0)
        }
        BtnStyle::TabSelected => {
            let fill = if hovered { ACCENT_HOVER } else { ACCENT };
            (fill, [0.0; 4], TEXT_ON_ACCENT, 3.0)
        }
        BtnStyle::TitleGhost => {
            let fill = if pressed { rgba(255, 255, 255, 0.05) } else if hovered { rgba(255, 255, 255, 0.11) } else { rgba(255, 255, 255, 0.0) };
            (fill, [0.0; 4], rgba(232, 240, 244, 1.0), 0.0)
        }
        BtnStyle::TitleClose => {
            let fill = if pressed { rgba(160, 30, 30, 1.0) } else if hovered { rgba(196, 43, 28, 1.0) } else { rgba(255, 255, 255, 0.0) };
            (fill, [0.0; 4], TEXT_BRIGHT, 0.0)
        }
        BtnStyle::BlueChevron => {
            let fill = if pressed { ACCENT_PRESSED } else if hovered { ACCENT_HOVER } else { ACCENT };
            (fill, [0.0; 4], TEXT_ON_ACCENT, 0.0)
        }
        BtnStyle::SmallDark => {
            let fill = if pressed { BG_BUTTON_PRESSED } else if hovered { BG_BUTTON_HOVER } else { rgba(30, 48, 59, 0.95) };
            (fill, BORDER, TEXT, 3.0)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_button(ui: &mut Ui, tr: &mut TextRenderer, id: u64, rect: [f32; 4], label: &str, icon: Option<&str>, style: BtnStyle, enabled: bool) -> bool {
    let resp = ui.interact(id, rect);
    let hovered = resp.hovered && enabled;
    let pressed = resp.pressed && enabled;
    if hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let (fill, border, text_color, radius) = button_colors(style, hovered, pressed);
    let (fill, text_color) = if enabled { (fill, text_color) } else { (with_alpha(fill, 0.45), with_alpha(text_color, 0.45)) };
    if fill[3] > 0.001 {
        ui.rect(rect, fill, radius);
    }
    if border[3] > 0.001 {
        ui.outline(rect, border, radius, 1.0);
    }
    let center_y = rect[1] + rect[3] * 0.5;
    let text_size = 12.5;
    let icon_size = 14.0;
    let gap = 7.0;
    let text_w = if label.is_empty() { 0.0 } else { ui.text_width(label, text_size, FontId::Bold, tr) };
    let icon_w = if icon.is_some() { icon_size } else { 0.0 };
    let total = icon_w + if icon.is_some() && !label.is_empty() { gap } else { 0.0 } + text_w;
    let start_x = rect[0] + (rect[2] - total) * 0.5;
    let mut x = start_x;
    if let Some(g) = icon {
        icon_glyph(ui, tr, g, x + icon_size * 0.5, center_y, icon_size, text_color);
        x += icon_size + if label.is_empty() { 0.0 } else { gap };
    }
    if !label.is_empty() {
        ui.text_centered_y(label, x, center_y, text_size, text_color, FontId::Bold, Align::Left, None, tr);
    }
    resp.clicked && enabled
}

#[allow(clippy::too_many_arguments)]
fn draw_icon_button(ui: &mut Ui, tr: &mut TextRenderer, id: u64, rect: [f32; 4], glyph: &str, style: BtnStyle, icon_size: f32) -> bool {
    let resp = ui.interact(id, rect);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let (fill, border, text_color, radius) = button_colors(style, resp.hovered, resp.pressed);
    if fill[3] > 0.001 {
        ui.rect(rect, fill, radius);
    }
    if border[3] > 0.001 {
        ui.outline(rect, border, radius, 1.0);
    }
    icon_glyph(ui, tr, glyph, rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, icon_size, text_color);
    resp.clicked
}

fn draw_toggle(ui: &mut Ui, id: u64, rect: [f32; 4], value: bool) -> bool {
    let resp = ui.interact(id, rect);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let track = [rect[0], rect[1] + (rect[3] - 20.0) * 0.5, 38.0, 20.0];
    let fill = if value { ACCENT } else { rgba(255, 255, 255, 0.14) };
    ui.rect(track, fill, 10.0);
    ui.outline(track, if value { ACCENT_HOVER } else { rgba(255, 255, 255, 0.12) }, 10.0, 1.0);
    let knob_x = if value { track[0] + 28.0 } else { track[0] + 10.0 };
    ui.rect([knob_x - 7.0, track[1] + 3.0, 14.0, 14.0], TEXT_BRIGHT, 7.0);
    resp.clicked
}

fn draw_slider(ui: &mut Ui, id: u64, rect: [f32; 4], value: f32, min: f32, max: f32) -> Option<f32> {
    let hit = [rect[0] - 6.0, rect[1] - 6.0, rect[2] + 12.0, rect[3] + 12.0];
    let resp = ui.interact(id, hit);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let t = ((value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let track_y = rect[1] + rect[3] * 0.5 - 3.0;
    ui.rect([rect[0], track_y, rect[2], 6.0], rgba(255, 255, 255, 0.10), 3.0);
    ui.rect([rect[0], track_y, rect[2] * t, 6.0], ACCENT, 3.0);
    let knob_x = rect[0] + rect[2] * t;
    let knob_y = rect[1] + rect[3] * 0.5;
    ui.rect([knob_x - 7.0, knob_y - 7.0, 14.0, 14.0], TEXT_BRIGHT, 7.0);
    ui.outline([knob_x - 7.0, knob_y - 7.0, 14.0, 14.0], ACCENT, 7.0, 1.5);
    if ui.is_active(id) && ui.input.mouse_down {
        let nt = ((ui.input.mouse.0 - rect[0]) / rect[2].max(1.0)).clamp(0.0, 1.0);
        return Some(min + nt * (max - min));
    }
    None
}

fn draw_pill(ui: &mut Ui, tr: &mut TextRenderer, x: f32, y: f32, text: &str, bg: [f32; 4], fg: [f32; 4], border: Option<[f32; 4]>) -> f32 {
    let tw = ui.text_width(text, 10.0, FontId::Bold, tr);
    let w = tw + 14.0;
    let h = 19.0;
    ui.rect([x, y, w, h], bg, 9.5);
    if let Some(b) = border {
        ui.outline([x, y, w, h], b, 9.5, 1.0);
    }
    ui.text_centered_y(text, x + w * 0.5, y + h * 0.5, 10.0, fg, FontId::Bold, Align::Center, None, tr);
    w
}

fn draw_section_label(ui: &mut Ui, tr: &mut TextRenderer, x: f32, y: f32, text: &str) {
    ui.text(text, x, y, 10.0, TEXT_MUTED, FontId::Bold, Align::Left, None, 1, tr);
}

fn draw_scrollbar(ui: &mut Ui, rect: [f32; 4], offset: f32, content_h: f32, view_h: f32) {
    if content_h <= view_h + 1.0 {
        return;
    }
    let track = [rect[0] + rect[2] - 4.0, rect[1], 4.0, rect[3]];
    ui.rect(track, rgba(255, 255, 255, 0.04), 2.0);
    let thumb_h = (view_h / content_h * rect[3]).max(24.0);
    let max_scroll = (content_h - view_h).max(1.0);
    let thumb_y = rect[1] + (offset / max_scroll) * (rect[3] - thumb_h);
    ui.rect([track[0], thumb_y, 4.0, thumb_h], rgba(110, 160, 185, 0.55), 2.0);
}

fn draw_modal_frame(ui: &mut Ui, tr: &mut TextRenderer, rect: [f32; 4], title: &str, subtitle: &str) -> bool {
    ui.shadow(rect, 8.0, 40.0, 12.0, rgba(0, 0, 0, 0.55));
    ui.rect(rect, BG_MODAL, 6.0);
    ui.outline(rect, BORDER, 6.0, 1.0);
    ui.rect([rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, 62.0], BG_MODAL_HEADER, 5.0);
    ui.rect([rect[0] + 1.0, rect[1] + 56.0, rect[2] - 2.0, 7.0], BG_MODAL_HEADER, 0.0);
    ui.rect([rect[0] + 1.0, rect[1] + 63.0, rect[2] - 2.0, 1.0], BORDER_SOFT, 0.0);
    ui.text(title, rect[0] + 24.0, rect[1] + 15.0, 19.0, TEXT_BRIGHT, FontId::Bold, Align::Left, None, 1, tr);
    ui.text(subtitle, rect[0] + 24.0, rect[1] + 40.0, 11.0, TEXT_DIM, FontId::Regular, Align::Left, Some(rect[2] - 90.0), 1, tr);
    let close_rect = [rect[0] + rect[2] - 42.0, rect[1] + 12.0, 28.0, 28.0];
    draw_icon_button(ui, tr, 0xC105E, close_rect, ICON_CLOSE, BtnStyle::Ghost, 13.0)
}

fn draw_modal_overlay(ui: &mut Ui) {
    ui.rect([0.0, 0.0, ui.width, ui.height], BG_OVERLAY, 0.0);
}

pub fn draw_app(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer) {
    state.tooltip = None;
    let width = ui.width;
    let height = ui.height;
    let left_right = width - PREVIEW_W - 24.0;
    let bottom_y = height - BOTTOM_H;

    if state.modal.is_some() {
        state.search_focused = false;
    }
    // Global escape handling.
    if ui.input.keys.contains(&UiKey::Escape) {
        if state.modal.is_some() {
            if state.modal == Some(Modal::Editor) {
                state.editor_draft = None;
                state.editor_index = None;
            }
            state.modal = None;
        } else if state.search_focused {
            state.search_focused = false;
        } else {
            state.filter_open = false;
            state.sort_open = false;
            state.quick_panel_open = false;
            state.context_menu = None;
        }
        ui.input.keys.retain(|k| *k != UiKey::Escape);
    }

    draw_title_bar(ui, state, tr, width);
    draw_header(ui, state, tr, width);
    draw_search_row(ui, state, tr, left_right);
    draw_content(ui, state, tr, left_right, bottom_y);
    draw_bottom_bar(ui, state, tr, width, height, bottom_y);
    draw_popovers(ui, state, tr, width, left_right);
    draw_modals(ui, state, tr, width, height);
    draw_toast(ui, state, tr, width, height);
    draw_tooltip(ui, state, tr, width, height);
}

fn draw_title_bar(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32) {
    ui.rect([0.0, TITLE_H - 1.0, width, 1.0], rgba(255, 255, 255, 0.06), 0.0);
    ui.icon([10.0, 9.0, 14.0, 14.0], 1, WHITE);
    ui.text_centered_y("Rust engine ready  ·  4K / 120 FPS", 30.0, TITLE_H * 0.5, 11.0, rgba(220, 232, 238, 1.0), FontId::Regular, Align::Left, None, tr);
    ui.text_centered_y("DynamicWallpaper 1.0 - Rust Edition", width * 0.5, TITLE_H * 0.5, 12.0, rgba(236, 244, 248, 1.0), FontId::Regular, Align::Center, None, tr);

    let chevron = [width - 168.0, 0.0, 44.0, TITLE_H];
    let chev_resp = ui.interact(0xC1001, chevron);
    if chev_resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let (chev_fill, _, chev_text, _) = button_colors(BtnStyle::BlueChevron, chev_resp.hovered, chev_resp.pressed);
    ui.rect(chevron, chev_fill, 0.0);
    icon_glyph(ui, tr, ICON_CHEVRON_RIGHT, chevron[0] + 17.0, TITLE_H * 0.5, 12.0, chev_text);
    icon_glyph(ui, tr, ICON_CHEVRON_RIGHT, chevron[0] + 26.0, TITLE_H * 0.5, 12.0, chev_text);
    if chev_resp.clicked {
        state.quick_panel_open = !state.quick_panel_open;
        state.filter_open = false;
        state.sort_open = false;
    }
    let min_rect = [width - 124.0, 0.0, 40.0, TITLE_H];
    if draw_icon_button(ui, tr, 0xC1002, min_rect, ICON_MINIMIZE, BtnStyle::TitleGhost, 12.0) {
        state.push_action(Action::Minimize);
    }
    let max_rect = [width - 84.0, 0.0, 40.0, TITLE_H];
    let max_icon = if state.maximized { ICON_RESTORE } else { ICON_MAXIMIZE };
    if draw_icon_button(ui, tr, 0xC1003, max_rect, max_icon, BtnStyle::TitleGhost, 12.0) {
        state.push_action(Action::Maximize);
    }
    let close_rect = [width - 44.0, 0.0, 44.0, TITLE_H];
    if draw_icon_button(ui, tr, 0xC1004, close_rect, ICON_CLOSE, BtnStyle::TitleClose, 12.0) {
        state.push_action(Action::Close);
    }
}

fn draw_header(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32) {
    let monitor_name = state.target_monitor().name;
    ui.text(&monitor_name, 14.0, 42.0, 30.0, TEXT_BRIGHT, FontId::Regular, Align::Left, None, 1, tr);
    let choose_rect = [160.0, 50.0, 122.0, 28.0];
    let resp = ui.interact(0xC2001, choose_rect);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    ui.rect(choose_rect, if resp.hovered { rgba(38, 62, 80, 0.95) } else { rgba(31, 54, 74, 0.92) }, 3.0);
    ui.outline(choose_rect, if resp.hovered { BORDER_BRIGHT } else { rgba(58, 86, 104, 1.0) }, 3.0, 1.0);
    ui.text_centered_y("Choose display", choose_rect[0] + 12.0, choose_rect[1] + choose_rect[3] * 0.5, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    icon_glyph(ui, tr, ICON_CHEVRON_DOWN, choose_rect[0] + choose_rect[2] - 14.0, choose_rect[1] + choose_rect[3] * 0.5, 10.0, TEXT_DIM);
    if resp.clicked {
        state.push_action(Action::OpenDisplays);
    }

    // Tabs
    let tab_y = 84.0;
    let tab_h = 32.0;
    let installed_rect = [14.0, tab_y, 112.0, tab_h];
    let discover_rect = [130.0, tab_y, 108.0, tab_h];
    let workshop_rect = [242.0, tab_y, 112.0, tab_h];

    let draw_tab = |ui: &mut Ui, tr: &mut TextRenderer, id: u64, rect: [f32; 4], label: &str, icon: Option<&str>, selected: bool, chevron: bool, steam: bool| -> bool {
        let resp = ui.interact(id, rect);
        if resp.hovered {
            ui.cursor = winit::window::CursorIcon::Pointer;
        }
        let (fill, border, text_color, radius) = button_colors(if selected { BtnStyle::TabSelected } else { BtnStyle::Tab }, resp.hovered, resp.pressed);
        ui.rect(rect, fill, radius);
        if border[3] > 0.001 {
            ui.outline(rect, border, radius, 1.0);
        }
        let cy = rect[1] + rect[3] * 0.5;
        let text_size = 12.5;
        let tw = ui.text_width(label, text_size, FontId::Bold, tr);
        let icon_w = if steam { 15.0 } else if icon.is_some() { 14.0 } else { 0.0 };
        let chev_w = if chevron { 12.0 } else { 0.0 };
        let gap = 7.0;
        let total = icon_w + if icon_w > 0.0 { gap } else { 0.0 } + tw + if chevron { 6.0 + chev_w } else { 0.0 };
        let mut x = rect[0] + (rect[2] - total) * 0.5;
        if steam {
            ui.icon([x, cy - 7.5, 15.0, 15.0], 0, text_color);
            x += 15.0 + gap;
        } else if let Some(g) = icon {
            icon_glyph(ui, tr, g, x + 7.0, cy, 14.0, text_color);
            x += 14.0 + gap;
        }
        ui.text_centered_y(label, x, cy, text_size, text_color, FontId::Bold, Align::Left, None, tr);
        x += tw;
        if chevron {
            icon_glyph(ui, tr, ICON_CHEVRON_DOWN, x + 10.0, cy, 9.0, text_color);
        }
        resp.clicked
    };

    if draw_tab(ui, tr, 0xC2101, installed_rect, "Installed", Some(ICON_FOLDER_OPEN), state.tab == Tab::Installed, true, false) {
        state.tab = Tab::Installed;
        state.filter_open = false;
        state.sort_open = false;
        ui.reset_scroll(0x5100);
    }
    if draw_tab(ui, tr, 0xC2102, discover_rect, "Discover", Some(ICON_EXPLORE), state.tab == Tab::Discover, false, false) {
        state.tab = Tab::Discover;
        state.filter_open = false;
        state.sort_open = false;
        ui.reset_scroll(0x5100);
    }
    if draw_tab(ui, tr, 0xC2103, workshop_rect, "Workshop", None, state.tab == Tab::Workshop, false, true) {
        state.tab = Tab::Workshop;
        state.filter_open = false;
        state.sort_open = false;
        ui.reset_scroll(0x5100);
    }

    // Right header controls
    let controls = [
        (0xC2201, "Mobile", ICON_PHONE, Action::OpenMobile, width - 360.0, 96.0),
        (0xC2202, "Displays", ICON_MONITOR, Action::OpenDisplays, width - 258.0, 104.0),
        (0xC2203, "Settings", ICON_SETTINGS, Action::OpenSettings, width - 148.0, 132.0),
    ];
    for (id, label, glyph, action, x, w) in controls {
        let rect = [x, tab_y, w, tab_h];
        let resp = ui.interact(id, rect);
        if resp.hovered {
            ui.cursor = winit::window::CursorIcon::Pointer;
            ui.rect(rect, rgba(255, 255, 255, 0.08), 3.0);
        }
        let cy = rect[1] + rect[3] * 0.5;
        let tw = ui.text_width(label, 12.5, FontId::Bold, tr);
        let total = 14.0 + 7.0 + tw;
        let start = rect[0] + (rect[2] - total) * 0.5;
        icon_glyph(ui, tr, glyph, start + 7.0, cy, 14.0, TEXT);
        ui.text_centered_y(label, start + 21.0, cy, 12.5, TEXT, FontId::Bold, Align::Left, None, tr);
        if resp.clicked {
            state.push_action(action);
        }
    }
}

fn draw_search_row(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, left_right: f32) {
    let y = 124.0;
    let h = 34.0;
    let search_rect = [14.0, y, 268.0, h];
    let resp = ui.interact(0xC3001, search_rect);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Text;
    }
    if resp.clicked {
        state.search_focused = true;
    } else if ui.input.mouse_pressed && !resp.hovered && state.search_focused {
        state.search_focused = false;
    }
    if state.search_focused {
        let mut changed = false;
        for ch in ui.input.text.chars() {
            if !ch.is_control() && state.search.chars().count() < 64 {
                state.search.push(ch);
                changed = true;
            }
        }
        for key in &ui.input.keys {
            match key {
                UiKey::Backspace => {
                    if ui.input.ctrl {
                        while let Some(c) = state.search.pop() {
                            if c == ' ' {
                                break;
                            }
                        }
                    } else {
                        state.search.pop();
                    }
                    changed = true;
                }
                UiKey::Delete => {
                    state.search.clear();
                    changed = true;
                }
                UiKey::Enter => {
                    state.search_focused = false;
                }
                _ => {}
            }
        }
        if changed {
            ui.reset_scroll(0x5100);
        }
    }
    let border = if state.search_focused { ACCENT } else if resp.hovered { BORDER_BRIGHT } else { BORDER };
    ui.rect(search_rect, BG_INPUT, 3.0);
    ui.outline(search_rect, border, 3.0, 1.0);
    let cy = y + h * 0.5;
    if state.search.is_empty() {
        ui.text_centered_y("Search", search_rect[0] + 12.0, cy, 13.0, rgba(138, 154, 163, 1.0), FontId::Regular, Align::Left, None, tr);
    } else {
        ui.set_clip([search_rect[0] + 8.0, search_rect[1] + 2.0, search_rect[2] - 40.0, search_rect[3] - 4.0]);
        let (tw, _) = ui.text_centered_y(&state.search, search_rect[0] + 12.0, cy, 13.0, TEXT, FontId::Regular, Align::Left, None, tr);
        ui.clear_clip();
        if state.search_focused && (ui.time * 2.0) % 1.0 < 0.55 {
            let cx = (search_rect[0] + 12.0 + tw + 1.0).min(search_rect[0] + search_rect[2] - 34.0);
            ui.rect([cx, y + 8.0, 1.5, h - 16.0], ACCENT_HOVER, 0.0);
        }
    }
    icon_glyph(ui, tr, ICON_SEARCH, search_rect[0] + search_rect[2] - 20.0, cy, 15.0, if state.search_focused { TEXT } else { TEXT_DIM });

    // Filter button
    let filter_rect = [290.0, y, 122.0, h];
    let filter_active = state.filter_category.as_deref().map(|c| c != "All").unwrap_or(false);
    let filter_clicked = draw_button(ui, tr, 0xC3002, filter_rect, "Filter results", Some(ICON_FILTER), if filter_active { BtnStyle::Accent } else { BtnStyle::Dark }, true);
    if filter_clicked {
        state.filter_open = !state.filter_open;
        state.sort_open = false;
        state.quick_panel_open = false;
    }
    if filter_active {
        ui.rect([filter_rect[0] + filter_rect[2] - 10.0, filter_rect[1] + 5.0, 6.0, 6.0], TEXT_ON_ACCENT, 3.0);
    }

    // Sort button
    let sort_rect = [left_right - 230.0, y, 230.0, h];
    let sort_resp = ui.interact(0xC3003, sort_rect);
    if sort_resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    ui.rect(sort_rect, if sort_resp.hovered { BG_BUTTON_HOVER } else { BG_BUTTON }, 3.0);
    ui.outline(sort_rect, if state.sort_open { ACCENT } else { BORDER }, 3.0, 1.0);
    let scy = y + h * 0.5;
    icon_glyph(ui, tr, ICON_SORT, sort_rect[0] + 18.0, scy, 13.0, TEXT_DIM);
    ui.text_centered_y(state.sort.label(), sort_rect[0] + 34.0, scy, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    icon_glyph(ui, tr, if state.sort_asc { ICON_CHEVRON_UP } else { ICON_CHEVRON_DOWN }, sort_rect[0] + sort_rect[2] - 38.0, scy, 10.0, TEXT_DIM);
    icon_glyph(ui, tr, ICON_CHEVRON_DOWN, sort_rect[0] + sort_rect[2] - 18.0, scy, 10.0, TEXT_DIM);
    if sort_resp.clicked {
        state.sort_open = !state.sort_open;
        state.filter_open = false;
        state.quick_panel_open = false;
    }
}

fn draw_content(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, left_right: f32, bottom_y: f32) {
    let grid_rect = [14.0, GRID_TOP, left_right - 14.0, bottom_y - GRID_TOP - 12.0];
    let panel_rect = [left_right + 12.0, GRID_TOP, PREVIEW_W, bottom_y - GRID_TOP - 12.0];
    draw_grid(ui, state, tr, grid_rect);
    draw_preview_panel(ui, state, tr, panel_rect);
}

fn draw_grid(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, grid_rect: [f32; 4]) {
    let indices = state.filtered_indices();
    let cols = (((grid_rect[2] + CARD_GAP) / (CARD_W + CARD_GAP)).floor() as usize).max(1);
    let hero_h = if state.tab == Tab::Discover { 124.0 } else { 0.0 };
    let header_h = if state.tab == Tab::Workshop && !indices.is_empty() { 30.0 } else { 0.0 };
    let rows = if indices.is_empty() { 0 } else { (indices.len() + cols - 1) / cols };
    let content_h = hero_h + header_h + rows as f32 * (CARD_H + ROW_GAP) + 8.0;
    let scroll_delta = ui.take_scroll(grid_rect);
    let scroll_y = ui.scroll_offset(0x5100, scroll_delta, content_h, grid_rect[3]);
    ui.set_clip(grid_rect);
    let mut y = grid_rect[1] - scroll_y;

    if state.tab == Tab::Discover {
        let hero = [grid_rect[0], y, grid_rect[2], hero_h - 12.0];
        ui.shadow(hero, 5.0, 18.0, 6.0, rgba(0, 0, 0, 0.35));
        ui.rect_gradient(hero, rgba(32, 66, 86, 0.98), rgba(16, 32, 44, 0.98), 5.0);
        ui.outline(hero, rgba(88, 130, 154, 0.65), 5.0, 1.0);
        // Decorative accent circles.
        ui.rect([hero[0] + hero[2] - 150.0, hero[1] - 30.0, 190.0, 190.0], rgba(110, 160, 185, 0.10), 95.0);
        ui.rect([hero[0] + hero[2] - 92.0, hero[1] + 18.0, 96.0, 96.0], rgba(110, 160, 185, 0.12), 48.0);
        ui.text("WINTER COLLECTION", hero[0] + 22.0, hero[1] + 16.0, 10.0, rgba(170, 215, 235, 1.0), FontId::Bold, Align::Left, None, 1, tr);
        ui.text("Long nights, deep colors.", hero[0] + 22.0, hero[1] + 32.0, 22.0, TEXT_BRIGHT, FontId::Bold, Align::Left, None, 1, tr);
        ui.text("Hand-crafted 4K scenes tuned for 120 FPS and a 200 MB memory budget.", hero[0] + 22.0, hero[1] + 64.0, 11.5, TEXT_DIM, FontId::Regular, Align::Left, Some(hero[2] - 190.0), 1, tr);
        let play_rect = [hero[0] + 22.0, hero[1] + 78.0, 150.0, 28.0];
        if draw_button(ui, tr, 0xC4001, play_rect, "Play collection", Some(ICON_PLAY), BtnStyle::Accent, true) {
            let keys: Vec<String> = state.wallpapers.iter().filter(|w| w.built_in).map(wallpaper_key).collect();
            for key in keys {
                state.add_to_playlist(key);
            }
            state.playlist_settings.auto_rotate = true;
            state.playlist_index = 0;
            state.playlist_last_switch = Instant::now();
            state.push_action(Action::SaveLibrary);
            state.show_toast("Winter collection added to playlist", ToastKind::Success);
        }
        y += hero_h;
    }

    if state.tab == Tab::Workshop && !indices.is_empty() {
        ui.text(&format!("LOCAL WORKSHOP  ·  {} ITEMS", indices.len()), grid_rect[0], y + 4.0, 10.0, TEXT_MUTED, FontId::Bold, Align::Left, None, 1, tr);
        y += header_h;
    }

    if indices.is_empty() {
        ui.clear_clip();
        let center_x = grid_rect[0] + grid_rect[2] * 0.5;
        let center_y = grid_rect[1] + grid_rect[3] * 0.42;
        if state.tab == Tab::Workshop {
            icon_glyph(ui, tr, ICON_FOLDER_OPEN, center_x, center_y - 46.0, 52.0, rgba(110, 160, 185, 0.35));
            ui.text_centered("Your Workshop is empty", center_x, center_y + 8.0, 18.0, TEXT, FontId::Bold, None, tr);
            ui.text_centered("Import PNG, JPG, WebP, BMP or animated GIF wallpapers to build your local collection.", center_x, center_y + 36.0, 12.0, TEXT_DIM, FontId::Regular, Some(grid_rect[2] - 80.0), tr);
            let btn = [center_x - 90.0, center_y + 68.0, 180.0, 34.0];
            if draw_button(ui, tr, 0xC4010, btn, "Open Wallpaper", Some(ICON_UPLOAD), BtnStyle::Accent, true) {
                state.push_action(Action::ImportWallpaper);
            }
        } else {
            icon_glyph(ui, tr, ICON_SEARCH, center_x, center_y - 46.0, 48.0, rgba(110, 160, 185, 0.35));
            ui.text_centered("No wallpapers found", center_x, center_y + 8.0, 18.0, TEXT, FontId::Bold, None, tr);
            ui.text_centered("Try a different search or clear the active filter.", center_x, center_y + 36.0, 12.0, TEXT_DIM, FontId::Regular, None, tr);
            let btn = [center_x - 80.0, center_y + 68.0, 160.0, 32.0];
            if draw_button(ui, tr, 0xC4011, btn, "Clear filters", Some(ICON_REFRESH), BtnStyle::Dark, true) {
                state.search.clear();
                state.filter_category = None;
                state.search_focused = false;
            }
        }
        return;
    }

    for (pos, &idx) in indices.iter().enumerate() {
        let col = pos % cols;
        let row = pos / cols;
        let x = grid_rect[0] + col as f32 * (CARD_W + CARD_GAP);
        let cy = y + row as f32 * (CARD_H + ROW_GAP);
        let rect = [x, cy, CARD_W, CARD_H];
        if cy + CARD_H < grid_rect[1] - 4.0 || cy > grid_rect[1] + grid_rect[3] + 4.0 {
            continue;
        }
        draw_card(ui, state, tr, idx, rect);
    }
    ui.clear_clip();
    draw_scrollbar(ui, grid_rect, scroll_y, content_h, grid_rect[3]);
}

fn draw_card(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, idx: usize, rect: [f32; 4]) {
    let card_id = 0x6000 + idx as u64;
    let resp = ui.interact(card_id, rect);
    if resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    let selected = state.selected == Some(idx);
    let hovered = resp.hovered;
    let (id, title, author, kind, tags, accent) = {
        let w = &state.wallpapers[idx];
        (w.id, w.title.clone(), w.author.clone(), w.kind_label(), w.tags.clone(), w.accent)
    };
    if hovered || selected {
        ui.shadow(rect, 4.0, 12.0, 4.0, rgba(0, 0, 0, 0.35));
    }
    ui.rect(rect, if selected { rgba(24, 43, 55, 1.0) } else if hovered { BG_CARD_HOVER } else { BG_CARD }, 3.0);
    let thumb_rect = [rect[0], rect[1], CARD_W, CARD_THUMB_H];
    ui.image(thumb_rect, TextureKey::Thumb(id), [0.0, 0.0, 1.0, 1.0], if hovered || selected { WHITE } else { rgba(238, 244, 248, 1.0) }, 3.0);
    if hovered && !selected {
        ui.rect(thumb_rect, rgba(255, 255, 255, 0.045), 3.0);
    }
    // Label background overlaps the bottom rounded corners of the thumbnail.
    let label_rect = [rect[0], rect[1] + CARD_THUMB_H - 2.0, CARD_W, CARD_LABEL_H + 2.0];
    ui.rect(label_rect, if selected { rgba(27, 46, 58, 1.0) } else if hovered { rgba(24, 38, 48, 1.0) } else { BG_CARD_LABEL }, 3.0);
    // Badge
    let badge = if kind == "Procedural" { "4K" } else if kind == "GIF" { "GIF" } else if kind == "Video" { "VID" } else { "IMG" };
    let badge_w = ui.text_width(badge, 9.0, FontId::Bold, tr) + 10.0;
    ui.rect([rect[0] + 6.0, rect[1] + 6.0, badge_w, 16.0], rgba(8, 16, 22, 0.74), 3.0);
    ui.text_centered_y(badge, rect[0] + 6.0 + badge_w * 0.5, rect[1] + 14.0, 9.0, rgba(236, 246, 252, 1.0), FontId::Bold, Align::Center, None, tr);
    if selected {
        let check_rect = [rect[0] + CARD_W - 24.0, rect[1] + 6.0, 18.0, 18.0];
        ui.rect(check_rect, ACCENT, 9.0);
        icon_glyph(ui, tr, ICON_CHECK, check_rect[0] + 9.0, check_rect[1] + 9.0, 10.0, TEXT_ON_ACCENT);
    }
    ui.text(&title, rect[0] + 8.0, rect[1] + CARD_THUMB_H + 6.0, 12.0, if selected { TEXT_BRIGHT } else { TEXT }, FontId::Regular, Align::Left, Some(CARD_W - 16.0), 1, tr);
    let sub = if kind == "Procedural" { author } else { format!("{} · {}", kind, author) };
    ui.text(&sub, rect[0] + 8.0, rect[1] + CARD_THUMB_H + 22.0, 9.5, TEXT_MUTED, FontId::Regular, Align::Left, Some(CARD_W - 16.0), 1, tr);
    // Accent line on selected card.
    if selected {
        ui.rect([rect[0], rect[1] + CARD_THUMB_H + 4.0, 2.0, CARD_LABEL_H - 8.0], accent, 1.0);
    }
    ui.outline(rect, if selected { ACCENT } else if hovered { BORDER_BRIGHT } else { rgba(42, 67, 82, 0.55) }, 3.0, if selected { 2.0 } else { 1.0 });
    let _ = tags;

    if resp.clicked {
        state.selected = Some(idx);
        state.filter_open = false;
        state.sort_open = false;
        state.quick_panel_open = false;
        state.context_menu = None;
    }
    if resp.double_clicked {
        state.push_action(Action::ApplyDesktop(idx));
    }
    if resp.right_clicked {
        state.context_menu = Some((idx, ui.input.mouse.0, ui.input.mouse.1));
        state.filter_open = false;
        state.sort_open = false;
    }
}

fn draw_preview_panel(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, panel: [f32; 4]) {
    ui.rect(panel, rgba(10, 18, 24, 0.62), 4.0);
    ui.outline(panel, rgba(42, 67, 82, 0.55), 4.0, 1.0);
    let Some(idx) = state.selected else {
        ui.text_centered("Please select a wallpaper", panel[0] + panel[2] * 0.5, panel[1] + 30.0, 15.0, rgba(184, 199, 207, 1.0), FontId::Regular, None, tr);
        let cx = panel[0] + panel[2] * 0.5;
        let cy = panel[1] + panel[3] * 0.44;
        icon_glyph(ui, tr, ICON_PICTURE, cx, cy, 64.0, rgba(110, 160, 185, 0.13));
        ui.text_centered("Click a wallpaper to preview it.", cx, cy + 58.0, 12.0, rgba(127, 149, 161, 0.85), FontId::Regular, None, tr);
        ui.text_centered("Double-click to apply it to your desktop.", cx, cy + 78.0, 11.0, rgba(91, 113, 126, 0.9), FontId::Regular, None, tr);
        return;
    };
    if idx >= state.wallpapers.len() {
        state.selected = None;
        return;
    }
    let (id, title, author, description, kind, category, tags, accent, settings_parallax) = {
        let w = &state.wallpapers[idx];
        (w.id, w.title.clone(), w.author.clone(), w.description.clone(), w.kind_label(), w.category.clone(), w.tags.clone(), w.accent, w.settings.parallax)
    };
    let _ = settings_parallax;
    let is_video = state.wallpapers[idx].is_video();
    let pad = 12.0;
    let inner_w = panel[2] - pad * 2.0;
    let preview_h = inner_w * 9.0 / 16.0;
    let preview_rect = [panel[0] + pad, panel[1] + pad, inner_w, preview_h];
    ui.shadow(preview_rect, 4.0, 14.0, 5.0, rgba(0, 0, 0, 0.45));
    let preview_key = if is_video && state.applied != Some(idx) { TextureKey::Thumb(id) } else { TextureKey::Preview };
    ui.image(preview_rect, preview_key, [0.0, 0.0, 1.0, 1.0], WHITE, 4.0);
    ui.outline(preview_rect, rgba(88, 130, 154, 0.55), 4.0, 1.0);
    // Preview overlays
    draw_pill(ui, tr, preview_rect[0] + 8.0, preview_rect[1] + 8.0, if is_video { "VIDEO" } else { "4K" }, rgba(8, 16, 22, 0.72), TEXT_BRIGHT, None);
    let live_fps = state.live_fps();
    let fps_text = format!("{:.0} FPS", live_fps.max(0.0));
    let fps_w = ui.text_width(&fps_text, 10.0, FontId::Bold, tr) + 24.0;
    let fps_x = preview_rect[0] + preview_rect[2] - fps_w - 8.0;
    ui.rect([fps_x, preview_rect[1] + 8.0, fps_w, 19.0], rgba(8, 16, 22, 0.72), 9.5);
    ui.rect([fps_x + 8.0, preview_rect[1] + 15.0, 5.0, 5.0], SUCCESS, 2.5);
    ui.text_centered_y(&fps_text, fps_x + 17.0, preview_rect[1] + 17.5, 10.0, TEXT_BRIGHT, FontId::Bold, Align::Left, None, tr);

    let mut y = preview_rect[1] + preview_h + 12.0;
    let x = panel[0] + pad;
    let avail_h = panel[1] + panel[3] - y - 10.0;
    let compact = avail_h < 340.0;
    ui.text(&title, x, y, 18.0, TEXT_BRIGHT, FontId::Bold, Align::Left, Some(inner_w - 28.0), 1, tr);
    // Remove button for imported wallpapers.
    if !state.wallpapers[idx].built_in {
        let del_rect = [x + inner_w - 26.0, y - 2.0, 26.0, 26.0];
        if draw_icon_button(ui, tr, 0xC5001, del_rect, ICON_DELETE, BtnStyle::Ghost, 13.0) {
            state.push_action(Action::ShowToast("Removed from library".to_string()));
            state.wallpapers.remove(idx);
            state.selected = None;
            if let Some(applied) = state.applied {
                if applied == idx {
                    state.applied = None;
                    state.push_action(Action::StopDesktop);
                } else if applied > idx {
                    state.applied = Some(applied - 1);
                }
            }
            state.push_action(Action::SaveLibrary);
            return;
        }
    }
    y += 25.0;
    ui.text(&format!("{}  ·  {}  ·  {}", author, kind, category), x, y, 11.0, TEXT_DIM, FontId::Regular, Align::Left, Some(inner_w), 1, tr);
    y += 19.0;
    if !compact {
        let (_, dh) = ui.text(&description, x, y, 11.5, TEXT_DIM, FontId::Regular, Align::Left, Some(inner_w), 3, tr);
        y += dh + 4.0;
    }
    // Tags
    let mut tx = x;
    let mut ty = y;
    let mut count = 0usize;
    for tag in &tags {
        let tw = ui.text_width(tag, 10.0, FontId::Bold, tr) + 14.0;
        if tx + tw > x + inner_w && tx > x {
            tx = x;
            ty += 23.0;
        }
        if ty + 19.0 > panel[1] + panel[3] - 150.0 {
            break;
        }
        draw_pill(ui, tr, tx, ty, tag, ACCENT_SOFT, rgba(191, 224, 240, 1.0), Some(rgba(110, 160, 185, 0.35)));
        tx += tw + 6.0;
        count += 1;
        if count >= 4 {
            break;
        }
    }
    y = ty + 27.0;

    // Primary action row
    let applied = state.applied == Some(idx);
    let mut apply_clicked = false;
    let mut stop_clicked = false;
    if applied {
        let stop_w = 66.0;
        let apply_rect = [x, y, inner_w - stop_w - 8.0, 34.0];
        let stop_rect = [x + inner_w - stop_w, y, stop_w, 34.0];
        if draw_button(ui, tr, 0xC5010, apply_rect, "Applied to Desktop", Some(ICON_CHECK), BtnStyle::Accent, true) {
            apply_clicked = true;
        }
        if draw_button(ui, tr, 0xC5011, stop_rect, "Stop", None, BtnStyle::Dark, true) {
            stop_clicked = true;
        }
    } else {
        let apply_rect = [x, y, inner_w, 34.0];
        if draw_button(ui, tr, 0xC5010, apply_rect, "Apply to Desktop", Some(ICON_MONITOR), BtnStyle::Accent, true) {
            apply_clicked = true;
        }
    }
    y += 42.0;
    let half = (inner_w - 8.0) * 0.5;
    let edit_rect = [x, y, half, 30.0];
    let playlist_rect = [x + half + 8.0, y, half, 30.0];
    let mut edit_clicked = false;
    let mut playlist_clicked = false;
    if draw_button(ui, tr, 0xC5012, edit_rect, "Edit", Some(ICON_REPAIR), BtnStyle::Dark, true) {
        edit_clicked = true;
    }
    let in_playlist = state.is_in_playlist(&wallpaper_key(&state.wallpapers[idx]));
    if draw_button(ui, tr, 0xC5013, playlist_rect, if in_playlist { "In Playlist" } else { "Add to Playlist" }, Some(if in_playlist { ICON_CHECK } else { ICON_ADD }), BtnStyle::Dark, true) {
        playlist_clicked = true;
    }
    y += 40.0;

    // Stats card
    let stats_h = (panel[1] + panel[3] - y - 10.0).max(80.0);
    let stats_rect = [x, y, inner_w, stats_h];
    ui.rect(stats_rect, rgba(8, 16, 22, 0.62), 4.0);
    ui.outline(stats_rect, BORDER_SOFT, 4.0, 1.0);
    let sx = stats_rect[0] + 12.0;
    let mut sy = stats_rect[1] + 10.0;
    draw_section_label(ui, tr, sx, sy, "RENDER PIPELINE");
    sy += 20.0;
    let (rw, rh) = state.effective_render_size();
    let live_fps = state.live_fps();
    let frame_ms = if live_fps > 0.5 { 1000.0 / live_fps } else { state.stats.frame_time_ms };
    let rows: Vec<(&str, String)> = if compact {
        vec![
            ("Resolution", format!("{} × {}", rw, rh)),
            ("Live FPS", format!("{:.1}  /  {} target", live_fps, state.settings.fps_cap)),
            ("Memory", format!("{:.0} / {} MB", state.stats.memory_mb, state.settings.memory_budget_mb)),
        ]
    } else {
        vec![
            ("Resolution", format!("{} × {}", rw, rh)),
            ("Target FPS", format!("{} FPS", state.settings.fps_cap)),
            ("Live FPS", format!("{:.1} FPS", live_fps)),
            ("Frame time", format!("{:.1} ms", frame_ms)),
            ("Memory", format!("{:.0} / {} MB", state.stats.memory_mb, state.settings.memory_budget_mb)),
            ("GPU", state.stats.gpu_name.clone()),
            ("Backend", state.stats.backend.clone()),
            ("Quality", if is_video { "Source · 1080p".to_string() } else { format!("{}  ·  {:.0}%", state.settings.quality.short_label(), state.stats.effective_quality * 100.0) }),
        ]
    };
    for (label, value) in &rows {
        ui.text(label, sx, sy, 11.0, TEXT_MUTED, FontId::Regular, Align::Left, None, 1, tr);
        ui.text(value, sx + 82.0, sy, 11.0, TEXT, FontId::Regular, Align::Left, Some(inner_w - 94.0), 1, tr);
        sy += 19.0;
        if *label == "Memory" {
            let bar = [sx, sy - 2.0, inner_w - 24.0, 5.0];
            let ratio = (state.stats.memory_mb / state.settings.memory_budget_mb.max(1) as f32).clamp(0.0, 1.0);
            let bar_col = if ratio > 0.95 { DANGER } else if ratio > 0.8 { WARNING } else { SUCCESS };
            ui.rect(bar, rgba(255, 255, 255, 0.08), 2.5);
            ui.rect([bar[0], bar[1], bar[2] * ratio, bar[3]], bar_col, 2.5);
            sy += 10.0;
        }
    }
    if state.stats.memory_mb > state.settings.memory_budget_mb as f32 {
        icon_glyph(ui, tr, ICON_WARNING, sx + 6.0, sy + 6.0, 11.0, WARNING);
        ui.text("Memory guard active — quality reduced automatically", sx + 18.0, sy, 10.0, WARNING, FontId::Regular, Align::Left, Some(inner_w - 30.0), 1, tr);
    }

    if apply_clicked {
        state.push_action(Action::ApplyDesktop(idx));
    }
    if stop_clicked {
        state.push_action(Action::StopDesktop);
    }
    if edit_clicked {
        if is_video {
            state.show_toast("Video wallpapers play as-is — editing is disabled", ToastKind::Info);
        } else {
            state.push_action(Action::OpenEditor(idx));
        }
    }
    if playlist_clicked {
        let key = wallpaper_key(&state.wallpapers[idx]);
        if state.is_in_playlist(&key) {
            state.remove_from_playlist(&key);
            state.show_toast("Removed from playlist", ToastKind::Info);
        } else if state.add_to_playlist(key) {
            state.show_toast("Added to playlist", ToastKind::Success);
        }
        state.push_action(Action::SaveLibrary);
    }
    let _ = accent;
}

fn draw_bottom_bar(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32, bottom_y: f32) {
    ui.rect([0.0, bottom_y, width, 1.0], rgba(42, 67, 82, 0.55), 0.0);
    ui.rect_gradient([0.0, bottom_y + 1.0, width, BOTTOM_H - 1.0], rgba(11, 20, 26, 0.0), rgba(9, 16, 21, 0.75), 0.0);

    // Playlist label and icon buttons
    let label_rect = [14.0, bottom_y + 8.0, 88.0, 28.0];
    let label_resp = ui.interact(0xC6001, label_rect);
    if label_resp.hovered {
        ui.cursor = winit::window::CursorIcon::Pointer;
    }
    ui.text_centered_y("Playlist", 14.0, label_rect[1] + 14.0, 18.0, if label_resp.hovered { TEXT_BRIGHT } else { TEXT }, FontId::Regular, Align::Left, None, tr);
    if label_resp.clicked {
        state.push_action(Action::OpenPlaylist);
    }
    let btn_y = bottom_y + 8.0;
    let small = 28.0;
    let playlist_buttons = [
        (0xC6010, ICON_FOLDER_OPEN, "Load playlist", 0),
        (0xC6011, ICON_SAVE, "Save playlist", 1),
        (0xC6012, ICON_SETTINGS, "Playlist settings", 2),
        (0xC6013, ICON_ADD, "Add selected to playlist", 3),
    ];
    for (id, glyph, tip, kind) in playlist_buttons {
        let rect = [108.0 + kind as f32 * 32.0, btn_y, small, small];
        if draw_icon_button(ui, tr, id, rect, glyph, BtnStyle::SmallDark, 13.0) {
            match kind {
                0 => state.push_action(Action::LoadPlaylist),
                1 => state.push_action(Action::SavePlaylist),
                2 => state.push_action(Action::OpenPlaylist),
                _ => {
                    if let Some(idx) = state.selected {
                        let key = wallpaper_key(&state.wallpapers[idx]);
                        if state.add_to_playlist(key) {
                            state.show_toast("Added to playlist", ToastKind::Success);
                            state.push_action(Action::SaveLibrary);
                        } else {
                            state.show_toast("Already in playlist", ToastKind::Info);
                        }
                    } else {
                        state.show_toast("Select a wallpaper first", ToastKind::Warning);
                    }
                }
            }
        }
        if ui.is_hovered(rect) {
            state.tooltip = Some((tip.to_string(), rect[0], rect[1] + rect[3] + 6.0));
        }
    }

    // Bottom row buttons
    let row_y = height - 40.0;
    let editor_rect = [14.0, row_y, 256.0, 32.0];
    if draw_button(ui, tr, 0xC6020, editor_rect, "Wallpaper Editor", Some(ICON_REPAIR), BtnStyle::Accent, true) {
        if let Some(idx) = state.selected {
            if state.wallpapers[idx].is_video() {
                state.show_toast("Video wallpapers play as-is — editing is disabled", ToastKind::Info);
            } else {
                state.push_action(Action::OpenEditor(idx));
            }
        } else {
            state.show_toast("Select a wallpaper to edit", ToastKind::Warning);
        }
    }
    let open_rect = [278.0, row_y, 242.0, 32.0];
    if draw_button(ui, tr, 0xC6021, open_rect, "Open Wallpaper", Some(ICON_UPLOAD), BtnStyle::Dark, true) {
        state.push_action(Action::ImportWallpaper);
    }
    let ok_rect = [width - 206.0, row_y, 96.0, 32.0];
    if draw_button(ui, tr, 0xC6022, ok_rect, "OK", None, BtnStyle::Accent, true) {
        if let Some(idx) = state.selected {
            state.push_action(Action::ApplyDesktop(idx));
            state.push_action(Action::Minimize);
        } else if state.applied.is_some() {
            state.push_action(Action::Minimize);
        } else {
            state.show_toast("Select a wallpaper first", ToastKind::Warning);
        }
    }
    let cancel_rect = [width - 102.0, row_y, 88.0, 32.0];
    if draw_button(ui, tr, 0xC6023, cancel_rect, "Cancel", None, BtnStyle::Dark, true) {
        state.push_action(Action::Close);
    }

    // Center status line
    let (rw, rh) = state.effective_render_size();
    let status = format!("{} × {}  ·  {:.0} FPS  ·  {:.0} MB", rw, rh, state.live_fps(), state.stats.memory_mb);
    let sx = if width < 980.0 { width * 0.5 } else { ((520.0 + (width - 206.0)) * 0.5).clamp(560.0, width - 420.0) };
    ui.text_centered_y(&status, sx, row_y + 16.0, 11.0, rgba(127, 149, 161, 0.95), FontId::Regular, Align::Center, None, tr);
}

fn draw_popovers(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, left_right: f32) {
    let mut any_popover_hovered = false;
    let mouse_pressed = ui.input.mouse_pressed;

    if state.filter_open {
        let rect = [290.0, 164.0, 286.0, 178.0];
        if ui.is_hovered(rect) {
            any_popover_hovered = true;
        }
        ui.shadow(rect, 5.0, 20.0, 8.0, rgba(0, 0, 0, 0.45));
        ui.rect(rect, BG_MODAL, 5.0);
        ui.outline(rect, BORDER, 5.0, 1.0);
        draw_section_label(ui, tr, rect[0] + 14.0, rect[1] + 12.0, "FILTER BY CATEGORY");
        let cats = ["All", "Nature", "Sci-Fi", "Abstract", "Retro", "Space", "Imported"];
        let mut x = rect[0] + 14.0;
        let mut y = rect[1] + 36.0;
        for (i, cat) in cats.iter().enumerate() {
            let w = ui.text_width(cat, 11.0, FontId::Bold, tr) + 22.0;
            if x + w > rect[0] + rect[2] - 12.0 {
                x = rect[0] + 14.0;
                y += 32.0;
            }
            let chip = [x, y, w, 26.0];
            let selected = match &state.filter_category {
                Some(c) => c == cat,
                None => *cat == "All",
            };
            let resp = ui.interact(0x7000 + i as u64, chip);
            if resp.hovered {
                ui.cursor = winit::window::CursorIcon::Pointer;
            }
            ui.rect(chip, if selected { ACCENT } else if resp.hovered { BG_BUTTON_HOVER } else { BG_BUTTON }, 13.0);
            if !selected {
                ui.outline(chip, BORDER, 13.0, 1.0);
            }
            ui.text_centered_y(cat, chip[0] + chip[2] * 0.5, chip[1] + 13.0, 11.0, if selected { TEXT_ON_ACCENT } else { TEXT }, FontId::Bold, Align::Center, None, tr);
            if resp.clicked {
                state.filter_category = if *cat == "All" { None } else { Some((*cat).to_string()) };
                state.filter_open = false;
                ui.reset_scroll(0x5100);
            }
            x += w + 6.0;
        }
        let clear_rect = [rect[0] + 14.0, rect[1] + rect[3] - 34.0, 100.0, 24.0];
        if draw_button(ui, tr, 0x7010, clear_rect, "Clear filter", None, BtnStyle::Ghost, true) {
            state.filter_category = None;
            state.filter_open = false;
        }
    }

    if state.sort_open {
        let rect = [left_right - 230.0, 164.0, 230.0, 196.0];
        if ui.is_hovered(rect) {
            any_popover_hovered = true;
        }
        ui.shadow(rect, 5.0, 20.0, 8.0, rgba(0, 0, 0, 0.45));
        ui.rect(rect, BG_MODAL, 5.0);
        ui.outline(rect, BORDER, 5.0, 1.0);
        draw_section_label(ui, tr, rect[0] + 14.0, rect[1] + 12.0, "SORT WALLPAPERS BY");
        let options = [SortBy::Name, SortBy::RecentlyAdded, SortBy::Type, SortBy::Category];
        for (i, opt) in options.iter().enumerate() {
            let row = [rect[0] + 8.0, rect[1] + 32.0 + i as f32 * 32.0, rect[2] - 16.0, 28.0];
            let resp = ui.interact(0x7100 + i as u64, row);
            if resp.hovered {
                ui.cursor = winit::window::CursorIcon::Pointer;
            }
            if state.sort == *opt {
                ui.rect(row, ACCENT_SOFT, 3.0);
            } else if resp.hovered {
                ui.rect(row, BG_ROW_HOVER, 3.0);
            }
            ui.text_centered_y(opt.label(), row[0] + 10.0, row[1] + 14.0, 12.0, if state.sort == *opt { TEXT_BRIGHT } else { TEXT }, FontId::Regular, Align::Left, None, tr);
            if state.sort == *opt {
                icon_glyph(ui, tr, ICON_CHECK, row[0] + row[2] - 16.0, row[1] + 14.0, 12.0, ACCENT_HOVER);
            }
            if resp.clicked {
                state.sort = *opt;
                state.sort_open = false;
            }
        }
        let dir_rect = [rect[0] + 8.0, rect[1] + rect[3] - 38.0, rect[2] - 16.0, 28.0];
        if draw_button(ui, tr, 0x7110, dir_rect, if state.sort_asc { "Ascending" } else { "Descending" }, Some(if state.sort_asc { ICON_CHEVRON_UP } else { ICON_CHEVRON_DOWN }), BtnStyle::Ghost, true) {
            state.sort_asc = !state.sort_asc;
        }
    }

    if state.quick_panel_open {
        let rect = [width - 232.0, 36.0, 220.0, 164.0];
        if ui.is_hovered(rect) {
            any_popover_hovered = true;
        }
        ui.shadow(rect, 5.0, 20.0, 8.0, rgba(0, 0, 0, 0.45));
        ui.rect(rect, BG_MODAL, 5.0);
        ui.outline(rect, BORDER, 5.0, 1.0);
        let items = [
            ("Apply selected", ICON_MONITOR, 0),
            ("Stop desktop wallpaper", ICON_STOP, 1),
            ("Performance settings", ICON_SETTINGS, 2),
            ("Quit DynamicWallpaper", ICON_CLOSE, 3),
        ];
        for (i, (label, glyph, kind)) in items.iter().enumerate() {
            let row = [rect[0] + 8.0, rect[1] + 8.0 + i as f32 * 36.0, rect[2] - 16.0, 32.0];
            let resp = ui.interact(0x7200 + i as u64, row);
            if resp.hovered {
                ui.cursor = winit::window::CursorIcon::Pointer;
                ui.rect(row, BG_ROW_HOVER, 3.0);
            }
            icon_glyph(ui, tr, glyph, row[0] + 16.0, row[1] + 16.0, 13.0, TEXT_DIM);
            ui.text_centered_y(label, row[0] + 34.0, row[1] + 16.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
            if resp.clicked {
                state.quick_panel_open = false;
                match kind {
                    0 => {
                        if let Some(idx) = state.selected {
                            state.push_action(Action::ApplyDesktop(idx));
                        } else {
                            state.show_toast("Select a wallpaper first", ToastKind::Warning);
                        }
                    }
                    1 => state.push_action(Action::StopDesktop),
                    2 => state.push_action(Action::OpenSettings),
                    _ => state.push_action(Action::Quit),
                }
            }
        }
    }

    if let Some((idx, mx, my)) = state.context_menu {
        if idx < state.wallpapers.len() {
            let rect = [mx.min(width - 190.0).max(8.0), my.min(ui.height - 170.0).max(8.0), 184.0, 156.0];
            if ui.is_hovered(rect) {
                any_popover_hovered = true;
            }
            ui.shadow(rect, 5.0, 18.0, 6.0, rgba(0, 0, 0, 0.5));
            ui.rect(rect, BG_MODAL, 5.0);
            ui.outline(rect, BORDER, 5.0, 1.0);
            let imported = !state.wallpapers[idx].built_in;
            let items: Vec<(&str, &str, u8)> = if imported {
                vec![("Apply to desktop", ICON_MONITOR, 0), ("Edit wallpaper", ICON_REPAIR, 1), ("Add to playlist", ICON_ADD, 2), ("Remove from library", ICON_DELETE, 3)]
            } else {
                vec![("Apply to desktop", ICON_MONITOR, 0), ("Edit wallpaper", ICON_REPAIR, 1), ("Add to playlist", ICON_ADD, 2)]
            };
            for (i, (label, glyph, kind)) in items.iter().enumerate() {
                let row = [rect[0] + 6.0, rect[1] + 6.0 + i as f32 * 35.0, rect[2] - 12.0, 31.0];
                let resp = ui.interact(0x7300 + i as u64, row);
                if resp.hovered {
                    ui.cursor = winit::window::CursorIcon::Pointer;
                    ui.rect(row, BG_ROW_HOVER, 3.0);
                }
                icon_glyph(ui, tr, glyph, row[0] + 16.0, row[1] + 15.5, 13.0, if *kind == 3 { DANGER } else { TEXT_DIM });
                ui.text_centered_y(label, row[0] + 34.0, row[1] + 15.5, 12.0, if *kind == 3 { DANGER } else { TEXT }, FontId::Regular, Align::Left, None, tr);
                if resp.clicked {
                    state.context_menu = None;
                    match kind {
                        0 => state.push_action(Action::ApplyDesktop(idx)),
                        1 => {
                            if state.wallpapers[idx].is_video() {
                                state.show_toast("Video wallpapers play as-is — editing is disabled", ToastKind::Info);
                            } else {
                                state.push_action(Action::OpenEditor(idx));
                            }
                        }
                        2 => {
                            let key = wallpaper_key(&state.wallpapers[idx]);
                            if state.add_to_playlist(key) {
                                state.show_toast("Added to playlist", ToastKind::Success);
                                state.push_action(Action::SaveLibrary);
                            } else {
                                state.show_toast("Already in playlist", ToastKind::Info);
                            }
                        }
                        _ => {
                            state.wallpapers.remove(idx);
                            if state.selected == Some(idx) {
                                state.selected = None;
                            } else if let Some(sel) = state.selected {
                                if sel > idx {
                                    state.selected = Some(sel - 1);
                                }
                            }
                            if state.applied == Some(idx) {
                                state.applied = None;
                                state.push_action(Action::StopDesktop);
                            } else if let Some(app) = state.applied {
                                if app > idx {
                                    state.applied = Some(app - 1);
                                }
                            }
                            state.push_action(Action::SaveLibrary);
                            state.show_toast("Removed from library", ToastKind::Info);
                        }
                    }
                }
            }
        }
    }

    if mouse_pressed && !any_popover_hovered {
        // Clicking outside closes transient popovers. The button that opened the popover
        // already toggled it during this frame, so only close when the click is not on it.
        let filter_rect = [290.0, 124.0, 122.0, 34.0];
        let sort_rect = [left_right - 230.0, 124.0, 230.0, 34.0];
        let chevron_rect = [width - 168.0, 0.0, 44.0, TITLE_H];
        if state.filter_open && !ui.is_hovered(filter_rect) {
            state.filter_open = false;
        }
        if state.sort_open && !ui.is_hovered(sort_rect) {
            state.sort_open = false;
        }
        if state.quick_panel_open && !ui.is_hovered(chevron_rect) {
            state.quick_panel_open = false;
        }
        if state.context_menu.is_some() {
            state.context_menu = None;
        }
    }
}

fn draw_modals(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let Some(modal) = state.modal else { return };
    draw_modal_overlay(ui);
    let overlay_clicked = ui.input.mouse_pressed && !ui.is_hovered([0.0, 0.0, 0.0, 0.0]);
    match modal {
        Modal::Settings => draw_settings_modal(ui, state, tr, width, height),
        Modal::Editor => draw_editor_modal(ui, state, tr, width, height),
        Modal::Displays => draw_displays_modal(ui, state, tr, width, height),
        Modal::Playlist => draw_playlist_modal(ui, state, tr, width, height),
        Modal::Mobile => draw_mobile_modal(ui, state, tr, width, height),
    }
    let _ = overlay_clicked;
}

fn draw_settings_modal(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let w = 700.0;
    let h = 648.0;
    let rect = [(width - w) * 0.5, ((height - h) * 0.5).max(20.0), w, h];
    let close = draw_modal_frame(ui, tr, rect, "Settings", "Performance, desktop integration and memory budget");
    let mut s = state.settings.clone();
    let mut changed = false;
    let x = rect[0] + 24.0;
    let right = rect[0] + rect[2] - 24.0;
    let mut y = rect[1] + 78.0;

    draw_section_label(ui, tr, x, y, "RENDER PIPELINE");
    y += 20.0;
    // Resolution segmented
    ui.text_centered_y("Resolution", x, y + 15.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    let seg_x = x + 150.0;
    let seg_w = (right - seg_x - 3.0 * 6.0) / 4.0;
    let resolutions = [ResolutionPreset::Uhd4K, ResolutionPreset::Qhd1440p, ResolutionPreset::Fhd1080p, ResolutionPreset::Native];
    let res_labels = ["4K", "1440p", "1080p", "Native"];
    for (i, r) in resolutions.iter().enumerate() {
        let b = [seg_x + i as f32 * (seg_w + 6.0), y, seg_w, 30.0];
        if draw_button(ui, tr, 0x8000 + i as u64, b, res_labels[i], None, if s.resolution == *r { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
            s.resolution = *r;
            changed = true;
        }
    }
    y += 38.0;
    // FPS segmented
    ui.text_centered_y("Frame rate cap", x, y + 15.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    let fps_values = [30u32, 60, 90, 120, 144];
    let fps_w = (right - seg_x - 4.0 * 6.0) / 5.0;
    for (i, f) in fps_values.iter().enumerate() {
        let b = [seg_x + i as f32 * (fps_w + 6.0), y, fps_w, 30.0];
        if draw_button(ui, tr, 0x8010 + i as u64, b, &format!("{f}"), None, if s.fps_cap == *f { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
            s.fps_cap = *f;
            changed = true;
        }
    }
    y += 38.0;
    // Quality segmented
    ui.text_centered_y("Quality", x, y + 15.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    let qualities = [QualityPreset::Auto, QualityPreset::Ultra, QualityPreset::High, QualityPreset::Balanced];
    let q_labels = ["Auto", "Ultra", "High", "Balanced"];
    for (i, q) in qualities.iter().enumerate() {
        let b = [seg_x + i as f32 * (seg_w + 6.0), y, seg_w, 30.0];
        if draw_button(ui, tr, 0x8020 + i as u64, b, q_labels[i], None, if s.quality == *q { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
            s.quality = *q;
            changed = true;
        }
    }
    y += 40.0;
    // Memory budget slider
    ui.text_centered_y("Memory budget", x, y + 9.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    ui.text_centered_y(&format!("{} MB", s.memory_budget_mb), right, y + 9.0, 12.0, ACCENT_HOVER, FontId::Bold, Align::Right, None, tr);
    let slider_rect = [seg_x, y, right - seg_x, 18.0];
    if let Some(v) = draw_slider(ui, 0x8030, slider_rect, s.memory_budget_mb as f32, 120.0, 320.0) {
        s.memory_budget_mb = (v / 10.0).round() as u32 * 10;
        changed = true;
    }
    y += 34.0;
    // Toggles
    let toggles = [
        ("V-Sync", "Sync presentation to the display refresh rate", 0, s.vsync),
        ("Adaptive quality", "Reduce quality before exceeding the memory budget", 1, s.adaptive_quality),
        ("Pause on fullscreen", "Pause the desktop wallpaper while a fullscreen app is active", 2, s.pause_on_fullscreen),
        ("Pause when minimized", "Skip UI rendering when the window is minimized", 3, s.pause_when_minimized),
        ("Show performance overlay", "Show live FPS and memory badges in the preview", 4, s.show_perf_overlay),
    ];
    for (label, desc, kind, value) in toggles {
        ui.text_centered_y(label, x, y + 10.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
        ui.text_centered_y(desc, x + 170.0, y + 10.0, 10.5, TEXT_MUTED, FontId::Regular, Align::Left, Some(right - x - 230.0), tr);
        let toggle_rect = [right - 38.0, y, 38.0, 20.0];
        if draw_toggle(ui, 0x8040 + kind as u64, toggle_rect, value) {
            match kind {
                0 => s.vsync = !s.vsync,
                1 => s.adaptive_quality = !s.adaptive_quality,
                2 => s.pause_on_fullscreen = !s.pause_on_fullscreen,
                3 => s.pause_when_minimized = !s.pause_when_minimized,
                _ => s.show_perf_overlay = !s.show_perf_overlay,
            }
            changed = true;
        }
        y += 30.0;
    }
    y += 6.0;
    draw_section_label(ui, tr, x, y, "DESKTOP & SYSTEM");
    y += 20.0;
    ui.text_centered_y("Target display", x, y + 15.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    let monitor_count = state.monitors.len().max(1);
    let mw = (right - seg_x - (monitor_count as f32 - 1.0) * 6.0) / monitor_count as f32;
    for i in 0..monitor_count {
        let b = [seg_x + i as f32 * (mw + 6.0), y, mw, 30.0];
        let label = state.monitors.get(i).map(|m| m.name.clone()).unwrap_or_else(|| format!("Monitor {}", i + 1));
        if draw_button(ui, tr, 0x8050 + i as u64, b, &label, None, if s.target_display == i { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
            s.target_display = i;
            changed = true;
        }
    }
    y += 38.0;
    let start_rect = [x, y, 210.0, 30.0];
    if draw_button(ui, tr, 0x8060, start_rect, if s.start_with_windows { "Start with Windows: On" } else { "Start with Windows: Off" }, Some(ICON_POWER), if s.start_with_windows { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
        s.start_with_windows = !s.start_with_windows;
        changed = true;
    }
    let apply_launch_rect = [x + 220.0, y, 210.0, 30.0];
    if draw_button(ui, tr, 0x8061, apply_launch_rect, if s.apply_on_launch { "Apply on launch: On" } else { "Apply on launch: Off" }, Some(ICON_PLAY), if s.apply_on_launch { BtnStyle::Accent } else { BtnStyle::Dark }, true) {
        s.apply_on_launch = !s.apply_on_launch;
        changed = true;
    }
    if state.applied.is_some() {
        let stop_rect = [x + 440.0, y, 190.0, 30.0];
        if draw_button(ui, tr, 0x8062, stop_rect, "Stop desktop wallpaper", Some(ICON_STOP), BtnStyle::Danger, true) {
            state.push_action(Action::StopDesktop);
        }
    }
    y += 42.0;
    draw_section_label(ui, tr, x, y, "SYSTEM");
    y += 18.0;
    let info = format!(
        "{}  ·  {}  ·  {:.0} MB working set (peak {:.0} MB)  ·  {:.0} FPS",
        state.stats.gpu_name, state.stats.backend, state.stats.memory_mb, state.stats.peak_memory_mb, state.live_fps()
    );
    ui.text(&info, x, y, 11.0, TEXT_DIM, FontId::Regular, Align::Left, Some(rect[2] - 48.0), 1, tr);

    // Footer
    let footer_y = rect[1] + rect[3] - 48.0;
    ui.rect([rect[0] + 1.0, footer_y - 10.0, rect[2] - 2.0, 1.0], BORDER_SOFT, 0.0);
    if draw_button(ui, tr, 0x8070, [x, footer_y, 130.0, 32.0], "Reset defaults", Some(ICON_REFRESH), BtnStyle::Dark, true) {
        s = crate::library::AppSettings::default();
        changed = true;
    }
    if draw_button(ui, tr, 0x8071, [right - 110.0, footer_y, 110.0, 32.0], "Done", Some(ICON_CHECK), BtnStyle::Accent, true) || close {
        state.modal = None;
    }
    if changed {
        s.clamp();
        let startup_changed = state.settings.start_with_windows != s.start_with_windows;
        state.settings = s;
        state.stats.target_fps = state.settings.fps_cap;
        state.stats.memory_budget_mb = state.settings.memory_budget_mb;
        state.memory_guard_triggered = false;
        if startup_changed {
            state.push_action(Action::SetStartWithWindows(state.settings.start_with_windows));
        }
        state.push_action(Action::SaveSettings);
        state.push_action(Action::ApplySettings);
    }
}

fn draw_editor_modal(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let w = 880.0;
    let h = 592.0;
    let rect = [(width - w) * 0.5, ((height - h) * 0.5).max(20.0), w, h];
    let close = draw_modal_frame(ui, tr, rect, "Wallpaper Editor", "Tune motion, color and quality — the preview updates live");
    let Some(idx) = state.editor_index else {
        state.modal = None;
        return;
    };
    if idx >= state.wallpapers.len() {
        state.modal = None;
        return;
    }
    let mut draft = state.editor_draft.clone().unwrap_or_else(|| state.wallpapers[idx].settings.clone());
    let mut changed = false;
    let left_x = rect[0] + 24.0;
    let top_y = rect[1] + 82.0;
    let preview_w = 480.0;
    let preview_h = preview_w * 9.0 / 16.0;
    let preview_rect = [left_x, top_y, preview_w, preview_h];
    ui.shadow(preview_rect, 5.0, 18.0, 6.0, rgba(0, 0, 0, 0.45));
    ui.image(preview_rect, TextureKey::Preview, [0.0, 0.0, 1.0, 1.0], WHITE, 5.0);
    ui.outline(preview_rect, rgba(88, 130, 154, 0.6), 5.0, 1.0);
    draw_pill(ui, tr, preview_rect[0] + 10.0, preview_rect[1] + 10.0, "LIVE PREVIEW", rgba(8, 16, 22, 0.72), TEXT_BRIGHT, None);
    let title = state.wallpapers[idx].title.clone();
    let kind = state.wallpapers[idx].kind_label();
    let author = state.wallpapers[idx].author.clone();
    let mut ty = preview_rect[1] + preview_h + 16.0;
    ui.text(&title, left_x, ty, 19.0, TEXT_BRIGHT, FontId::Bold, Align::Left, Some(preview_w), 1, tr);
    ty += 28.0;
    ui.text(&format!("{}  ·  {}", kind, author), left_x, ty, 11.5, TEXT_DIM, FontId::Regular, Align::Left, Some(preview_w), 1, tr);
    ty += 22.0;
    ui.text("Preview is rendered at 640 × 360. The desktop wallpaper uses the full 4K render target.", left_x, ty, 11.0, TEXT_MUTED, FontId::Regular, Align::Left, Some(preview_w), 2, tr);
    ty += 44.0;
    let reset_rect = [left_x, ty, 120.0, 30.0];
    if draw_button(ui, tr, 0x9010, reset_rect, "Reset", Some(ICON_REFRESH), BtnStyle::Dark, true) {
        draft = WallpaperSettings::default();
        changed = true;
    }
    let random_rect = [left_x + 128.0, ty, 140.0, 30.0];
    if draw_button(ui, tr, 0x9011, random_rect, "Randomize", Some(ICON_LIGHTNING), BtnStyle::Dark, true) {
        let t = ui.time;
        draft.speed = 0.6 + ((t * 0.37).sin() * 0.5 + 0.5) * 1.4;
        draft.zoom = 1.0 + ((t * 0.23).cos() * 0.5 + 0.5) * 0.35;
        draft.brightness = 0.9 + ((t * 0.41).sin() * 0.5 + 0.5) * 0.25;
        draft.saturation = 0.9 + ((t * 0.31).cos() * 0.5 + 0.5) * 0.5;
        draft.hue = ((t * 0.17).sin()) * 45.0;
        draft.parallax = 0.5;
        draft.tint_strength = 0.0;
        changed = true;
    }

    // Controls column
    let cx = rect[0] + 536.0;
    let cw = rect[2] - 536.0 - 24.0;
    let mut cy = rect[1] + 84.0;
    let sliders: [(&str, f32, f32, f32, &str); 7] = [
        ("Speed", draft.speed, 0.1, 3.0, "×"),
        ("Zoom", draft.zoom, 1.0, 2.0, "×"),
        ("Brightness", draft.brightness, 0.4, 1.8, ""),
        ("Saturation", draft.saturation, 0.0, 2.0, ""),
        ("Hue shift", draft.hue, -180.0, 180.0, "°"),
        ("Parallax", draft.parallax, 0.0, 1.0, ""),
        ("Quality", draft.quality, 0.3, 1.0, "%"),
    ];
    for (i, (label, value, min, max, suffix)) in sliders.iter().enumerate() {
        ui.text(label, cx, cy, 12.0, TEXT, FontId::Regular, Align::Left, None, 1, tr);
        let value_text = if *label == "Quality" {
            format!("{:.0}%", value * 100.0)
        } else if *label == "Hue shift" {
            format!("{:+.0}°", value)
        } else if *suffix == "×" {
            format!("{:.2}×", value)
        } else {
            format!("{:.2}", value)
        };
        ui.text(&value_text, cx + cw, cy, 12.0, ACCENT_HOVER, FontId::Bold, Align::Right, None, 1, tr);
        let track = [cx, cy + 22.0, cw, 18.0];
        if let Some(v) = draw_slider(ui, 0x9100 + i as u64, track, *value, *min, *max) {
            match i {
                0 => draft.speed = v,
                1 => draft.zoom = v,
                2 => draft.brightness = v,
                3 => draft.saturation = v,
                4 => draft.hue = v,
                5 => draft.parallax = v,
                _ => draft.quality = v,
            }
            changed = true;
        }
        cy += 46.0;
    }
    // Tint presets
    ui.text("Tint", cx, cy, 12.0, TEXT, FontId::Regular, Align::Left, None, 1, tr);
    ui.text(&format!("{:.0}%", draft.tint_strength * 100.0), cx + cw, cy, 12.0, ACCENT_HOVER, FontId::Bold, Align::Right, None, 1, tr);
    cy += 20.0;
    let presets: [(&str, [f32; 3]); 5] = [
        ("None", [1.0, 1.0, 1.0]),
        ("Warm", [1.0, 0.72, 0.45]),
        ("Cool", [0.55, 0.78, 1.0]),
        ("Pink", [1.0, 0.45, 0.8]),
        ("Teal", [0.35, 1.0, 0.85]),
    ];
    for (i, (name, rgb)) in presets.iter().enumerate() {
        let b = [cx + i as f32 * 62.0, cy, 56.0, 26.0];
        let selected = (draft.tint[0] - rgb[0]).abs() < 0.02 && (draft.tint[1] - rgb[1]).abs() < 0.02 && (draft.tint[2] - rgb[2]).abs() < 0.02 && draft.tint_strength > 0.01;
        let resp = ui.interact(0x9200 + i as u64, b);
        if resp.hovered {
            ui.cursor = winit::window::CursorIcon::Pointer;
        }
        ui.rect(b, if selected { ACCENT } else if resp.hovered { BG_BUTTON_HOVER } else { BG_BUTTON }, 3.0);
        ui.outline(b, if selected { ACCENT_HOVER } else { BORDER }, 3.0, 1.0);
        ui.rect([b[0] + 6.0, b[1] + 8.0, 10.0, 10.0], [rgb[0], rgb[1], rgb[2], 1.0], 2.0);
        ui.text_centered_y(name, b[0] + 20.0, b[1] + 13.0, 9.5, TEXT, FontId::Bold, Align::Left, None, tr);
        if resp.clicked {
            draft.tint = *rgb;
            draft.tint_strength = if *name == "None" { 0.0 } else { 0.35 };
            changed = true;
        }
    }
    let tint_track = [cx, cy + 34.0, cw, 18.0];
    if let Some(v) = draw_slider(ui, 0x9210, tint_track, draft.tint_strength, 0.0, 1.0) {
        draft.tint_strength = v;
        changed = true;
    }

    // Footer
    let footer_y = rect[1] + rect[3] - 48.0;
    ui.rect([rect[0] + 1.0, footer_y - 10.0, rect[2] - 2.0, 1.0], BORDER_SOFT, 0.0);
    if draw_button(ui, tr, 0x9300, [rect[0] + rect[2] - 250.0, footer_y, 110.0, 32.0], "Cancel", None, BtnStyle::Dark, true) || close {
        state.editor_draft = None;
        state.editor_index = None;
        state.modal = None;
        return;
    }
    if draw_button(ui, tr, 0x9301, [rect[0] + rect[2] - 132.0, footer_y, 108.0, 32.0], "Save changes", Some(ICON_CHECK), BtnStyle::Accent, true) {
        draft.clamp();
        state.wallpapers[idx].settings = draft.clone();
        state.editor_draft = None;
        state.editor_index = None;
        state.modal = None;
        state.push_action(Action::SaveLibrary);
        state.show_toast("Wallpaper settings saved", ToastKind::Success);
        return;
    }
    if changed {
        draft.clamp();
        state.editor_draft = Some(draft);
    }
}

fn draw_displays_modal(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let w = 560.0;
    let h = 420.0;
    let rect = [(width - w) * 0.5, ((height - h) * 0.5).max(20.0), w, h];
    let close = draw_modal_frame(ui, tr, rect, "Displays", "Choose where the animated wallpaper is rendered");
    let monitors = state.monitors.clone();
    let mut selected = state.settings.target_display;
    let mut changed = false;
    let x = rect[0] + 24.0;
    let mut y = rect[1] + 82.0;
    for m in &monitors {
        let row = [x, y, rect[2] - 48.0, 68.0];
        let resp = ui.interact(0x9400 + m.index as u64, row);
        if resp.hovered {
            ui.cursor = winit::window::CursorIcon::Pointer;
        }
        let is_sel = selected == m.index;
        ui.rect(row, if is_sel { rgba(27, 48, 61, 0.98) } else if resp.hovered { BG_ROW_HOVER } else { BG_ROW }, 4.0);
        ui.outline(row, if is_sel { ACCENT } else { BORDER_SOFT }, 4.0, if is_sel { 1.5 } else { 1.0 });
        icon_glyph(ui, tr, ICON_MONITOR, row[0] + 28.0, row[1] + 34.0, 26.0, if is_sel { ACCENT_HOVER } else { TEXT_DIM });
        ui.text(&m.name, row[0] + 58.0, row[1] + 12.0, 14.0, TEXT_BRIGHT, FontId::Bold, Align::Left, None, 1, tr);
        if m.is_primary {
            let tw = ui.text_width(&m.name, 14.0, FontId::Bold, tr);
            draw_pill(ui, tr, row[0] + 58.0 + tw + 10.0, row[1] + 13.0, "PRIMARY", ACCENT_SOFT, rgba(191, 224, 240, 1.0), Some(rgba(110, 160, 185, 0.35)));
        }
        ui.text(&format!("{} × {}  ·  {} Hz", m.width, m.height, m.refresh_hz), row[0] + 58.0, row[1] + 34.0, 11.5, TEXT_DIM, FontId::Regular, Align::Left, None, 1, tr);
        if !m.device_name.is_empty() {
            ui.text(&m.device_name, row[0] + row[2] - 12.0, row[1] + 34.0, 10.5, TEXT_MUTED, FontId::Regular, Align::Right, Some(180.0), 1, tr);
        }
        if is_sel {
            icon_glyph(ui, tr, ICON_CHECK, row[0] + row[2] - 22.0, row[1] + 22.0, 14.0, ACCENT_HOVER);
        }
        if resp.clicked {
            selected = m.index;
            changed = true;
        }
        y += 78.0;
    }
    let footer_y = rect[1] + rect[3] - 48.0;
    ui.rect([rect[0] + 1.0, footer_y - 10.0, rect[2] - 2.0, 1.0], BORDER_SOFT, 0.0);
    ui.text("The wallpaper is rendered at the selected resolution and scaled to the display.", x, footer_y + 8.0, 10.5, TEXT_MUTED, FontId::Regular, Align::Left, Some(rect[2] - 180.0), 1, tr);
    if draw_button(ui, tr, 0x9410, [rect[0] + rect[2] - 132.0, footer_y, 108.0, 32.0], "Done", Some(ICON_CHECK), BtnStyle::Accent, true) || close {
        state.modal = None;
    }
    if changed {
        state.settings.target_display = selected;
        state.push_action(Action::SaveSettings);
        state.push_action(Action::ApplySettings);
        if state.applied.is_some() {
            state.push_action(Action::ReapplyDesktop);
        }
    }
}

fn draw_playlist_modal(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let w = 620.0;
    let h = 500.0;
    let rect = [(width - w) * 0.5, ((height - h) * 0.5).max(20.0), w, h];
    let close = draw_modal_frame(ui, tr, rect, "Playlist", "Queue wallpapers and rotate them automatically");
    let x = rect[0] + 24.0;
    let right = rect[0] + rect[2] - 24.0;
    let mut y = rect[1] + 80.0;
    let mut ps = state.playlist_settings.clone();
    let mut ps_changed = false;
    ui.text_centered_y("Auto-rotate", x, y + 10.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    if draw_toggle(ui, 0x9500, [x + 110.0, y, 38.0, 20.0], ps.auto_rotate) {
        ps.auto_rotate = !ps.auto_rotate;
        ps_changed = true;
    }
    ui.text_centered_y("Shuffle", x + 180.0, y + 10.0, 12.0, TEXT, FontId::Regular, Align::Left, None, tr);
    if draw_toggle(ui, 0x9501, [x + 250.0, y, 38.0, 20.0], ps.shuffle) {
        ps.shuffle = !ps.shuffle;
        ps_changed = true;
    }
    ui.text_centered_y(&format!("Every {} s", ps.interval_secs), right, y + 10.0, 12.0, ACCENT_HOVER, FontId::Bold, Align::Right, None, tr);
    y += 30.0;
    let slider_rect = [x, y, rect[2] - 48.0, 18.0];
    if let Some(v) = draw_slider(ui, 0x9502, slider_rect, ps.interval_secs as f32, 5.0, 300.0) {
        ps.interval_secs = (v / 5.0).round() as u64 * 5;
        ps.interval_secs = ps.interval_secs.clamp(5, 300);
        ps_changed = true;
    }
    y += 34.0;
    ui.rect([x, y, rect[2] - 48.0, 1.0], BORDER_SOFT, 0.0);
    y += 10.0;
    let items: Vec<(String, String, String)> = state
        .playlist
        .iter()
        .filter_map(|key| {
            state.wallpapers.iter().find(|w| &wallpaper_key(w) == key).map(|w| (key.clone(), w.title.clone(), w.kind_label().to_string()))
        })
        .collect();
    let list_rect = [x, y, rect[2] - 48.0, rect[1] + rect[3] - y - 64.0];
    if items.is_empty() {
        icon_glyph(ui, tr, ICON_PLAY, list_rect[0] + list_rect[2] * 0.5, list_rect[1] + 70.0, 40.0, rgba(110, 160, 185, 0.3));
        ui.text_centered("Your playlist is empty", list_rect[0] + list_rect[2] * 0.5, list_rect[1] + 112.0, 15.0, TEXT, FontId::Bold, None, tr);
        ui.text_centered("Select a wallpaper and press + to add it to the rotation.", list_rect[0] + list_rect[2] * 0.5, list_rect[1] + 136.0, 11.5, TEXT_DIM, FontId::Regular, None, tr);
    } else {
        ui.set_clip(list_rect);
        let mut remove_key: Option<String> = None;
        let mut play_idx: Option<usize> = None;
        let mut ry = list_rect[1];
        for (i, (key, title, kind)) in items.iter().enumerate() {
            let row = [list_rect[0], ry, list_rect[2], 44.0];
            let resp = ui.interact(0x9510 + i as u64, row);
            if resp.hovered {
                ui.rect(row, BG_ROW_HOVER, 3.0);
            }
            if let Some(w) = state.wallpapers.iter().find(|w| &wallpaper_key(w) == key) {
                ui.image([row[0] + 6.0, row[1] + 5.0, 48.0, 34.0], TextureKey::Thumb(w.id), [0.0, 0.0, 1.0, 1.0], WHITE, 3.0);
            }
            ui.text(title, row[0] + 64.0, row[1] + 8.0, 12.5, TEXT, FontId::Regular, Align::Left, Some(row[2] - 140.0), 1, tr);
            ui.text(kind, row[0] + 64.0, row[1] + 24.0, 10.0, TEXT_MUTED, FontId::Regular, Align::Left, None, 1, tr);
            let del_rect = [row[0] + row[2] - 34.0, row[1] + 9.0, 26.0, 26.0];
            if draw_icon_button(ui, tr, 0x9520 + i as u64, del_rect, ICON_CLOSE, BtnStyle::Ghost, 11.0) {
                remove_key = Some(key.clone());
            }
            if resp.clicked {
                play_idx = Some(i);
            }
            ry += 46.0;
        }
        ui.clear_clip();
        if let Some(k) = remove_key {
            state.remove_from_playlist(&k);
            state.push_action(Action::SaveLibrary);
        }
        if let Some(i) = play_idx {
            if let Some(w) = state.wallpapers.iter().find(|w| &wallpaper_key(w) == &items[i].0) {
                let idx = state.wallpapers.iter().position(|x| x.id == w.id).unwrap_or(0);
                state.playlist_index = i;
                state.playlist_last_switch = Instant::now();
                state.push_action(Action::ApplyDesktop(idx));
            }
        }
    }
    let footer_y = rect[1] + rect[3] - 48.0;
    ui.rect([rect[0] + 1.0, footer_y - 10.0, rect[2] - 2.0, 1.0], BORDER_SOFT, 0.0);
    if draw_button(ui, tr, 0x9530, [x, footer_y, 120.0, 32.0], "Clear", Some(ICON_DELETE), BtnStyle::Dark, !state.playlist.is_empty()) {
        state.playlist.clear();
        state.push_action(Action::SaveLibrary);
    }
    if draw_button(ui, tr, 0x9531, [right - 132.0, footer_y, 132.0, 32.0], "Play now", Some(ICON_PLAY), BtnStyle::Accent, !state.playlist.is_empty()) {
        if let Some(first) = state.playlist_indices().first().copied() {
            state.playlist_index = 0;
            state.playlist_last_switch = Instant::now();
            state.push_action(Action::ApplyDesktop(first));
            state.show_toast("Playlist started", ToastKind::Success);
        }
    }
    if ps_changed {
        state.playlist_settings = ps;
        state.push_action(Action::SaveLibrary);
    }
    if close {
        state.modal = None;
    }
}

fn draw_mobile_modal(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let w = 500.0;
    let h = 420.0;
    let rect = [(width - w) * 0.5, ((height - h) * 0.5).max(20.0), w, h];
    let close = draw_modal_frame(ui, tr, rect, "Mobile companion", "Control DynamicWallpaper from your phone on the same Wi-Fi");
    let cx = rect[0] + rect[2] * 0.5;
    let icon_rect = [cx - 34.0, rect[1] + 86.0, 68.0, 68.0];
    ui.rect(icon_rect, ACCENT_SOFT, 34.0);
    icon_glyph(ui, tr, ICON_PHONE, cx, rect[1] + 120.0, 34.0, ACCENT_HOVER);
    ui.text_centered("Local remote control", cx, rect[1] + 178.0, 17.0, TEXT_BRIGHT, FontId::Bold, None, tr);
    ui.text_centered("Open this address on your phone to switch wallpapers, start the playlist or stop the desktop wallpaper.", cx, rect[1] + 204.0, 11.5, TEXT_DIM, FontId::Regular, Some(rect[2] - 80.0), tr);
    let url_rect = [rect[0] + 60.0, rect[1] + 244.0, rect[2] - 120.0, 38.0];
    ui.rect(url_rect, BG_INPUT, 4.0);
    ui.outline(url_rect, BORDER, 4.0, 1.0);
    ui.text_centered_y(&state.mobile_url, cx, url_rect[1] + 19.0, 14.0, ACCENT_HOVER, FontId::Bold, Align::Center, None, tr);
    let toggle_row_y = rect[1] + 302.0;
    ui.text_centered_y("Enable local remote", rect[0] + 60.0, toggle_row_y + 10.0, 12.5, TEXT, FontId::Regular, Align::Left, None, tr);
    if draw_toggle(ui, 0x9600, [rect[0] + rect[2] - 98.0, toggle_row_y, 38.0, 20.0], state.mobile_remote_enabled) {
        state.mobile_remote_enabled = !state.mobile_remote_enabled;
        state.push_action(Action::ToggleRemote(state.mobile_remote_enabled));
    }
    let status = if state.mobile_remote_enabled {
        "Remote is live on your local network. No cloud connection is used."
    } else {
        "The remote is off by default. Enable it only on trusted networks."
    };
    ui.text_centered(status, cx, rect[1] + 344.0, 10.5, if state.mobile_remote_enabled { SUCCESS } else { TEXT_MUTED }, FontId::Regular, Some(rect[2] - 80.0), tr);
    if draw_button(ui, tr, 0x9610, [rect[0] + rect[2] - 132.0, rect[1] + rect[3] - 48.0, 108.0, 32.0], "Done", Some(ICON_CHECK), BtnStyle::Accent, true) || close {
        state.modal = None;
    }
}

fn draw_toast(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let Some(toast) = state.toast.clone() else { return };
    let elapsed = toast.created.elapsed().as_secs_f32();
    if elapsed > 3.4 {
        state.toast = None;
        return;
    }
    let alpha = if elapsed > 2.8 { ((3.4 - elapsed) / 0.6).clamp(0.0, 1.0) } else { 1.0 };
    let (glyph, accent) = match toast.kind {
        ToastKind::Success => (ICON_CHECK, SUCCESS),
        ToastKind::Warning => (ICON_WARNING, WARNING),
        ToastKind::Error => (ICON_WARNING, DANGER),
        ToastKind::Info => (ICON_INFO, ACCENT_HOVER),
    };
    let tw = ui.text_width(&toast.message, 12.0, FontId::Bold, tr);
    let w = tw + 52.0;
    let h = 34.0;
    let rect = [(width - w) * 0.5, height - BOTTOM_H - 46.0, w, h];
    ui.shadow(rect, 17.0, 18.0, 6.0, with_alpha(rgba(0, 0, 0, 0.45), alpha));
    ui.rect(rect, with_alpha(rgba(20, 38, 49, 0.98), alpha), 17.0);
    ui.outline(rect, with_alpha(accent, alpha * 0.65), 17.0, 1.0);
    icon_glyph(ui, tr, glyph, rect[0] + 20.0, rect[1] + 17.0, 13.0, with_alpha(accent, alpha));
    ui.text_centered_y(&toast.message, rect[0] + 36.0, rect[1] + 17.0, 12.0, with_alpha(TEXT_BRIGHT, alpha), FontId::Bold, Align::Left, None, tr);
}

fn draw_tooltip(ui: &mut Ui, state: &mut AppState, tr: &mut TextRenderer, width: f32, height: f32) {
    let Some((text, x, y)) = state.tooltip.clone() else { return };
    let tw = ui.text_width(&text, 11.0, FontId::Regular, tr);
    let w = tw + 18.0;
    let h = 24.0;
    let tx = x.min(width - w - 8.0).max(8.0);
    let ty = if y + h > height - 8.0 { y - h - 34.0 } else { y };
    ui.shadow([tx, ty, w, h], 4.0, 10.0, 3.0, rgba(0, 0, 0, 0.4));
    ui.rect([tx, ty, w, h], rgba(8, 16, 22, 0.97), 4.0);
    ui.outline([tx, ty, w, h], BORDER, 4.0, 1.0);
    ui.text_centered_y(&text, tx + 9.0, ty + 12.0, 11.0, TEXT, FontId::Regular, Align::Left, None, tr);
}
