//! Design tokens for Desk Rust based on the Tailwind CSS Zinc palette.

#![allow(dead_code)]

use gpui::{Hsla, Pixels, px, rgb, rgba};

pub const ACCENT_HEX: u32 = 0x2fe50b;
pub const ZINC_100_HEX: u32 = 0xf4f4f5;
pub const ZINC_400_HEX: u32 = 0xa1a1aa;
pub const ZINC_500_HEX: u32 = 0x71717a;
pub const ZINC_700_HEX: u32 = 0x3f3f46;
pub const ZINC_800_HEX: u32 = 0x27272a;
pub const ZINC_900_HEX: u32 = 0x18181b;
pub const ZINC_950_HEX: u32 = 0x09090b;

pub fn accent() -> Hsla {
    rgb(ACCENT_HEX).into()
}

pub fn bg_base() -> Hsla {
    rgb(ZINC_950_HEX).into()
}

pub fn surface_low() -> Hsla {
    rgb(ZINC_900_HEX).into()
}

pub fn surface_med() -> Hsla {
    rgb(ZINC_800_HEX).into()
}

pub fn surface_high() -> Hsla {
    rgb(ZINC_700_HEX).into()
}

pub fn text_primary() -> Hsla {
    rgb(ZINC_100_HEX).into()
}

pub fn text_secondary() -> Hsla {
    rgb(ZINC_400_HEX).into()
}

pub fn text_muted() -> Hsla {
    rgb(ZINC_500_HEX).into()
}

pub fn text_on_accent() -> Hsla {
    rgb(ZINC_950_HEX).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0xffffff1a).into()
}

pub fn radius_md() -> Pixels {
    px(8.0)
}

pub fn radius_lg() -> Pixels {
    px(12.0)
}
