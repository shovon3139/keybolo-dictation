//! keybolo's looks: the themes General › Appearance offers, each drawn in
//! dark and light by `crate::rune_ui::theme`.

use serde::{Deserialize, Serialize};

/// One of keybolo's themes. Saved by name in `settings.json`, so every
/// variant's name stays as it is.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppearanceStyle {
    /// The main look: a near-black blue canvas and one electric blue light,
    /// warm paper and an ember accent in light.
    #[default]
    Signature,
    /// Frosted glass over a soft desktop, sky blue in dark, teal in light.
    Glass,
    /// Cupertino precision: plain greys and system blue.
    Apple,
    /// A 1980s synth terminal: phosphor teal on near black, warm paper in
    /// light.
    Retro80,
    /// Windows XP Luna, and Royale Noir in dark.
    Xp,
    /// Cartoon cel ink: bold outlines, candy colors.
    Cartoon,
    /// Nothing's dot-matrix industrial monochrome with one red light.
    Nothing,
    /// Alena warm mist: soft peach and twilight.
    Alena,
}

impl AppearanceStyle {
    /// Every style, in the order the gallery shows them.
    pub const ALL: [Self; 8] = [
        Self::Signature,
        Self::Glass,
        Self::Apple,
        Self::Retro80,
        Self::Xp,
        Self::Cartoon,
        Self::Nothing,
        Self::Alena,
    ];

    /// The English label the gallery shows.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Signature => "Keybolo Signature",
            Self::Glass => "Classy Frost Glass",
            Self::Apple => "Apple Precision",
            Self::Retro80 => "1980s Synth CRT",
            Self::Xp => "Windows XP Luna",
            Self::Cartoon => "Cartoon Cel Ink",
            Self::Nothing => "Nothing Dot-Matrix",
            Self::Alena => "Alena Warm Mist",
        }
    }

    /// What the style is, in a few words under its name.
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Signature => "Neon blue and ember on glass",
            Self::Glass => "Pure frosted glass",
            Self::Apple => "Cupertino clean glass",
            Self::Retro80 => "Retro hardware manual",
            Self::Xp => "Luna blue and Royale Noir",
            Self::Cartoon => "Bold ink and tactile card",
            Self::Nothing => "Industrial monochrome",
            Self::Alena => "Soft peach and twilight",
        }
    }

    /// The four colors of the gallery's preview strip: two background tints,
    /// the accent, and the surface.
    pub const fn swatch(self) -> [&'static str; 4] {
        match self {
            Self::Signature => ["#07090F", "#008CFF", "#FF5C1A", "#F7F6F3"],
            Self::Glass => ["#151D33", "#7DD3FC", "#BED3D9", "#FFFFFF"],
            Self::Apple => ["#1C1C1E", "#007AFF", "#E5E5EA", "#FFFFFF"],
            Self::Retro80 => ["#0B1110", "#00F5D4", "#FF9F1C", "#EDE6D6"],
            Self::Xp => ["#0054E3", "#3B9C33", "#ECE9D8", "#E56E24"],
            Self::Cartoon => ["#111111", "#FF5E57", "#FFD166", "#FFFDF5"],
            Self::Nothing => ["#000000", "#D71921", "#E5E5E2", "#FFFFFF"],
            Self::Alena => ["#241828", "#F59E72", "#F7D9C4", "#FDF4F0"],
        }
    }

    /// This style at `index` in [`Self::ALL`], for a saved number.
    pub const fn at(index: usize) -> Self {
        Self::ALL[if index < Self::ALL.len() { index } else { 0 }]
    }
}
