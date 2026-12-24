//! Colors: an RGBA struct plus the core Manim Community palette.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn rgb8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    /// Linear interpolation of every channel (used while morphing styles).
    pub fn mix(self, other: Rgba, t: f32) -> Self {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Self {
            r: m(self.r, other.r),
            g: m(self.g, other.g),
            b: m(self.b, other.b),
            a: m(self.a, other.a),
        }
    }

    /// Straight RGBA bytes; `opacity` is multiplied into the alpha channel.
    pub fn to_rgba8(self, opacity: f32) -> [u8; 4] {
        let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [
            ch(self.r),
            ch(self.g),
            ch(self.b),
            ch(self.a * opacity.clamp(0.0, 1.0)),
        ]
    }
}

pub const WHITE: Rgba = Rgba::rgb8(255, 255, 255);
pub const BLACK: Rgba = Rgba::rgb8(0, 0, 0);
pub const GRAY: Rgba = Rgba::rgb8(136, 136, 136); // #888888
pub const DARK_GRAY: Rgba = Rgba::rgb8(68, 68, 68); // #444444
pub const LIGHT_GRAY: Rgba = Rgba::rgb8(187, 187, 187); // #BBBBBB

pub const BLUE_A: Rgba = Rgba::rgb8(199, 233, 241); // #C7E9F1
pub const BLUE_B: Rgba = Rgba::rgb8(156, 220, 235); // #9CDCEB
pub const BLUE_C: Rgba = Rgba::rgb8(88, 196, 221); // #58C4DD
pub const BLUE_D: Rgba = Rgba::rgb8(41, 171, 202); // #29ABCA
pub const BLUE_E: Rgba = Rgba::rgb8(35, 107, 142); // #236B8E
pub const BLUE: Rgba = BLUE_C;
pub const DARK_BLUE: Rgba = BLUE_E;

pub const TEAL: Rgba = Rgba::rgb8(92, 208, 179); // #5CD0B3
pub const GREEN: Rgba = Rgba::rgb8(131, 193, 103); // #83C167
pub const YELLOW: Rgba = Rgba::rgb8(247, 217, 111); // #F7D96F
pub const GOLD: Rgba = Rgba::rgb8(240, 172, 95); // #F0AC5F
pub const RED: Rgba = Rgba::rgb8(252, 98, 85); // #FC6255
pub const MAROON: Rgba = Rgba::rgb8(197, 95, 115); // #C55F73
pub const PURPLE: Rgba = Rgba::rgb8(154, 114, 172); // #9A72AC
pub const PINK: Rgba = Rgba::rgb8(209, 71, 189); // #D147BD
pub const ORANGE: Rgba = Rgba::rgb8(255, 134, 47); // #FF862F

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba8_scales_alpha_by_opacity() {
        assert_eq!(WHITE.to_rgba8(0.5), [255, 255, 255, 128]);
        assert_eq!(BLUE.to_rgba8(0.0)[3], 0);
    }

    #[test]
    fn mix_is_linear() {
        let m = WHITE.mix(BLACK, 0.5);
        assert!((m.r - 0.5).abs() < 1e-6);
    }
}
