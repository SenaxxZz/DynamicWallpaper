#![allow(dead_code)]

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}

pub const BG_DEEP: [f32; 4] = rgba(14, 25, 33, 1.0);
pub const BG_PANEL: [f32; 4] = rgba(11, 20, 26, 0.92);
pub const BG_CARD: [f32; 4] = rgba(18, 26, 32, 1.0);
pub const BG_CARD_LABEL: [f32; 4] = rgba(20, 28, 34, 1.0);
pub const BG_CARD_HOVER: [f32; 4] = rgba(24, 38, 48, 1.0);
pub const BG_INPUT: [f32; 4] = rgba(8, 16, 22, 0.95);
pub const BG_BUTTON: [f32; 4] = rgba(34, 52, 63, 1.0);
pub const BG_BUTTON_HOVER: [f32; 4] = rgba(45, 70, 86, 1.0);
pub const BG_BUTTON_PRESSED: [f32; 4] = rgba(28, 44, 54, 1.0);
pub const BG_TAB: [f32; 4] = rgba(27, 42, 52, 0.92);
pub const BG_TAB_HOVER: [f32; 4] = rgba(38, 59, 73, 0.96);
pub const BG_OVERLAY: [f32; 4] = rgba(4, 9, 13, 0.72);
pub const BG_MODAL: [f32; 4] = rgba(16, 29, 38, 0.99);
pub const BG_MODAL_HEADER: [f32; 4] = rgba(22, 39, 50, 1.0);
pub const BG_ROW: [f32; 4] = rgba(20, 35, 45, 0.85);
pub const BG_ROW_HOVER: [f32; 4] = rgba(28, 48, 61, 0.95);

pub const ACCENT: [f32; 4] = rgba(110, 160, 185, 1.0);
pub const ACCENT_HOVER: [f32; 4] = rgba(132, 184, 210, 1.0);
pub const ACCENT_PRESSED: [f32; 4] = rgba(88, 136, 160, 1.0);
pub const ACCENT_DARK: [f32; 4] = rgba(61, 103, 124, 1.0);
pub const ACCENT_SOFT: [f32; 4] = rgba(110, 160, 185, 0.16);

pub const TEXT: [f32; 4] = rgba(234, 242, 246, 1.0);
pub const TEXT_BRIGHT: [f32; 4] = rgba(248, 252, 255, 1.0);
pub const TEXT_DIM: [f32; 4] = rgba(169, 186, 196, 1.0);
pub const TEXT_MUTED: [f32; 4] = rgba(127, 149, 161, 1.0);
pub const TEXT_FAINT: [f32; 4] = rgba(91, 113, 126, 1.0);
pub const TEXT_ON_ACCENT: [f32; 4] = rgba(255, 255, 255, 1.0);

pub const BORDER: [f32; 4] = rgba(42, 67, 82, 1.0);
pub const BORDER_SOFT: [f32; 4] = rgba(29, 48, 59, 1.0);
pub const BORDER_BRIGHT: [f32; 4] = rgba(88, 130, 154, 1.0);
pub const DANGER: [f32; 4] = rgba(224, 108, 117, 1.0);
pub const SUCCESS: [f32; 4] = rgba(123, 216, 143, 1.0);
pub const WARNING: [f32; 4] = rgba(229, 192, 123, 1.0);
pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub fn with_alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

pub fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}
