//! Color palettes for the terminal grid.
//!
//! `alacritty_terminal` deliberately leaves the actual color values to the
//! embedding application: [`alacritty_terminal::term::color::Colors`] starts out
//! completely empty and is only filled in by escape sequences such as `OSC 4`.
//! This module supplies the concrete palette that turns the abstract
//! [`Color`](alacritty_terminal::vte::ansi::Color) values stored in every grid
//! cell into renderable RGB triples.
//!
//! # Built-in schemes
//!
//! A handful of well known palettes ship with rulogman and can be selected from
//! the settings by their stable id; see [`TerminalTheme::builtin`] and
//! [`TerminalTheme::by_name`].
//!
//! Where a scheme's upstream specification only names semantic colors (such as
//! Solarized's `base01` or Dracula's `Comment`), the mapping onto the 16 ANSI
//! slots follows that project's own terminal implementation. The source used
//! for each scheme is documented on its constructor.
//!
//! # Custom schemes
//!
//! A scheme can also come from a file. [`SchemeFile`] is the on-disk form, and
//! it is deliberately the one Windows Terminal already uses, so the thousands
//! of published `.json` palettes work unchanged. The application layer reads
//! those files and hands the result to [`TerminalTheme::set_custom_schemes`];
//! from then on they resolve through [`TerminalTheme::by_name`] like any
//! built-in one and appear in [`TerminalTheme::all_schemes`].

use std::sync::{OnceLock, RwLock};

use alacritty_terminal::term::color::{self, Colors};
use alacritty_terminal::vte::ansi::{Color, NamedColor};
use serde::{Deserialize, Serialize};

use crate::snapshot::RunFlags;

/// Palette slots past the 256 indexed colors, as [`TerminalTheme::slot`]
/// numbers them.
const FOREGROUND: usize = NamedColor::Foreground as usize;
const BACKGROUND: usize = NamedColor::Background as usize;
const CURSOR: usize = NamedColor::Cursor as usize;
const DIM_BLACK: usize = NamedColor::DimBlack as usize;
const DIM_WHITE: usize = NamedColor::DimWhite as usize;
const DIM_FOREGROUND: usize = NamedColor::DimForeground as usize;

/// A 24-bit color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    /// Create a color from its individual channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Create a color from a packed `0xRRGGBB` value.
    pub const fn from_u32(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }

    /// Pack the color into a `0xRRGGBB` value.
    pub const fn to_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Parse a `#RRGGBB` string, as written in a scheme file.
    ///
    /// The leading `#` is optional and the digits are case-insensitive, which
    /// covers every spelling found in the wild. Anything else — a short `#rgb`,
    /// an alpha channel, a color name — answers `None`.
    pub fn parse_hex(value: &str) -> Option<Self> {
        let digits = value.trim().strip_prefix('#').unwrap_or(value.trim());
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&digits[range], 16).ok();
        Some(Self::new(channel(0..2)?, channel(2..4)?, channel(4..6)?))
    }

    /// Format the color as the lowercase `#rrggbb` a scheme file expects.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Mix `self` with `other`, `amount` being the share of `other`.
    ///
    /// Used to derive a selection background from a foreground and a
    /// background; the channels are mixed as stored, without linearising, which
    /// is what the schemes' own authors do when they publish a derived color.
    fn mixed(self, other: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let channel = |from: u8, to: u8| {
            (from as f32 + (to as f32 - from as f32) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::new(
            channel(self.r, other.r),
            channel(self.g, other.g),
            channel(self.b, other.b),
        )
    }

    /// Darken the color, used to render the `SGR 2` (dim/faint) attribute.
    const fn dimmed(self) -> Self {
        Self {
            r: (self.r as u16 * 2 / 3) as u8,
            g: (self.g as u16 * 2 / 3) as u8,
            b: (self.b as u16 * 2 / 3) as u8,
        }
    }
}

/// Colors used to render a terminal surface.
#[derive(Debug, Clone)]
pub struct TerminalTheme {
    /// Default text color.
    pub foreground: Rgb,
    /// Default background color.
    pub background: Rgb,
    /// Color of the text cursor.
    pub cursor: Rgb,
    /// Background color of selected text.
    pub selection: Rgb,
    /// The 16 ANSI colors: indices `0..8` are the normal colors, `8..16` the
    /// bright variants.
    pub ansi: [Rgb; 16],
}

impl Default for TerminalTheme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Identifier and display name of one built-in scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemeInfo {
    /// Stable id stored in settings, e.g. `"solarized-dark"`.
    pub id: &'static str,
    /// Human-readable name, e.g. `"Solarized Dark"`.
    pub name: &'static str,
    /// Whether the scheme is dark; lets the UI group or pair them.
    pub dark: bool,
}

/// One scheme as it is written to disk, in Windows Terminal's format.
///
/// The key names, their camelCase spelling and Microsoft's habit of calling
/// magenta "purple" are all theirs; matching them exactly is the point, since
/// it makes every published Windows Terminal palette a rulogman scheme file and
/// the reverse. Keys rulogman does not know — `cursorShape`, a scheme's own
/// metadata — are ignored rather than rejected.
///
/// `cursorColor` and `selectionBackground` are optional because plenty of
/// palettes in circulation omit them; see [`SchemeFile::to_theme`] for what
/// they are derived from then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemeFile {
    /// Human-readable name, shown in the picker.
    pub name: String,
    /// Default background color, `#RRGGBB`.
    pub background: String,
    /// Default text color, `#RRGGBB`.
    pub foreground: String,
    /// Text cursor color; defaults to [`SchemeFile::foreground`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor_color: Option<String>,
    /// Background of selected text; derived when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_background: Option<String>,
    /// ANSI slot 0.
    pub black: String,
    /// ANSI slot 1.
    pub red: String,
    /// ANSI slot 2.
    pub green: String,
    /// ANSI slot 3.
    pub yellow: String,
    /// ANSI slot 4.
    pub blue: String,
    /// ANSI slot 5 — magenta, under Windows Terminal's name for it.
    pub purple: String,
    /// ANSI slot 6.
    pub cyan: String,
    /// ANSI slot 7.
    pub white: String,
    /// ANSI slot 8.
    pub bright_black: String,
    /// ANSI slot 9.
    pub bright_red: String,
    /// ANSI slot 10.
    pub bright_green: String,
    /// ANSI slot 11.
    pub bright_yellow: String,
    /// ANSI slot 12.
    pub bright_blue: String,
    /// ANSI slot 13 — bright magenta.
    pub bright_purple: String,
    /// ANSI slot 14.
    pub bright_cyan: String,
    /// ANSI slot 15.
    pub bright_white: String,
}

/// Share of the foreground mixed into the background to stand in for a
/// `selectionBackground` a file does not carry.
///
/// A quarter is enough for the selection to read as a highlight at every
/// contrast ratio the palettes span, and little enough that the text drawn on
/// it keeps the contrast the scheme's author intended.
const DERIVED_SELECTION_MIX: f32 = 0.25;

impl SchemeFile {
    /// Turn the file into a renderable palette.
    ///
    /// A color that is not a `#RRGGBB` value keeps the default scheme's color
    /// for that slot rather than failing the whole file, which is the same
    /// forgiveness the settings loader shows a hand-edited value. A missing
    /// `cursorColor` becomes the foreground, and a missing
    /// `selectionBackground` the background with a quarter of the foreground
    /// mixed in.
    pub fn to_theme(&self) -> TerminalTheme {
        let fallback = TerminalTheme::default();
        let color = |value: &str, fallback: Rgb| Rgb::parse_hex(value).unwrap_or(fallback);

        let foreground = color(&self.foreground, fallback.foreground);
        let background = color(&self.background, fallback.background);
        let ansi_sources = [
            &self.black,
            &self.red,
            &self.green,
            &self.yellow,
            &self.blue,
            &self.purple,
            &self.cyan,
            &self.white,
            &self.bright_black,
            &self.bright_red,
            &self.bright_green,
            &self.bright_yellow,
            &self.bright_blue,
            &self.bright_purple,
            &self.bright_cyan,
            &self.bright_white,
        ];
        let mut ansi = fallback.ansi;
        for (slot, source) in ansi.iter_mut().zip(ansi_sources) {
            *slot = color(source, *slot);
        }

        TerminalTheme {
            foreground,
            background,
            cursor: self
                .cursor_color
                .as_deref()
                .and_then(Rgb::parse_hex)
                .unwrap_or(foreground),
            selection: self
                .selection_background
                .as_deref()
                .and_then(Rgb::parse_hex)
                .unwrap_or_else(|| background.mixed(foreground, DERIVED_SELECTION_MIX)),
            ansi,
        }
    }

    /// The file that would reproduce `theme` under the name `name`.
    ///
    /// Both optional keys are written out: a file rulogman saves says what it
    /// means rather than leaning on the derivations above.
    pub fn from_theme(name: impl Into<String>, theme: &TerminalTheme) -> Self {
        let ansi = theme.ansi.map(Rgb::to_hex);
        let [
            black,
            red,
            green,
            yellow,
            blue,
            purple,
            cyan,
            white,
            bright_black,
            bright_red,
            bright_green,
            bright_yellow,
            bright_blue,
            bright_purple,
            bright_cyan,
            bright_white,
        ] = ansi;

        Self {
            name: name.into(),
            background: theme.background.to_hex(),
            foreground: theme.foreground.to_hex(),
            cursor_color: Some(theme.cursor.to_hex()),
            selection_background: Some(theme.selection.to_hex()),
            black,
            red,
            green,
            yellow,
            blue,
            purple,
            cyan,
            white,
            bright_black,
            bright_red,
            bright_green,
            bright_yellow,
            bright_blue,
            bright_purple,
            bright_cyan,
            bright_white,
        }
    }
}

/// A scheme loaded from a file rather than compiled in.
#[derive(Debug, Clone)]
pub struct CustomScheme {
    /// Stable id stored in settings, taken from the file name.
    pub id: String,
    /// Human-readable name, taken from the file's `name` key.
    pub name: String,
    /// The palette itself.
    pub theme: TerminalTheme,
}

/// One entry of the combined built-in + custom scheme listing.
///
/// What a picker needs to draw a row, and nothing more: the colors are fetched
/// with [`TerminalTheme::by_name`] only for the entries that end up on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemeEntry {
    /// Stable id stored in settings.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Whether the scheme is dark; lets the UI group or pair them.
    pub dark: bool,
    /// Whether the scheme ships with rulogman rather than coming from a file.
    pub builtin: bool,
}

/// The schemes read from the user's `schemes` directory.
///
/// Process-wide rather than threaded through every call site, because the
/// alternative is handing a registry to each of the many places that resolve a
/// scheme id — the settings dialog, the profile dialog, every session — for a
/// list that is written once at start-up and only read afterwards.
static CUSTOM_SCHEMES: OnceLock<RwLock<Vec<CustomScheme>>> = OnceLock::new();

/// The custom scheme registry, created empty on first use.
fn custom_schemes() -> &'static RwLock<Vec<CustomScheme>> {
    CUSTOM_SCHEMES.get_or_init(|| RwLock::new(Vec::new()))
}

/// Id of the default scheme.
const ID_ONE_DARK: &str = "one-dark";
/// Id of the light counterpart of [`ID_ONE_DARK`].
const ID_ONE_LIGHT: &str = "one-light";
/// Id of the dark Solarized scheme.
const ID_SOLARIZED_DARK: &str = "solarized-dark";
/// Id of the light Solarized scheme.
const ID_SOLARIZED_LIGHT: &str = "solarized-light";
/// Id of the dark Gruvbox scheme.
const ID_GRUVBOX_DARK: &str = "gruvbox-dark";
/// Id of the Dracula scheme.
const ID_DRACULA: &str = "dracula";
/// Id of the Catppuccin Frappé scheme.
const ID_CATPPUCCIN_FRAPPE: &str = "catppuccin-frappe";
/// Id of the Catppuccin Macchiato scheme.
const ID_CATPPUCCIN_MACCHIATO: &str = "catppuccin-macchiato";
/// Id of the Catppuccin Mocha scheme.
const ID_CATPPUCCIN_MOCHA: &str = "catppuccin-mocha";
/// Id of the Catppuccin Latte scheme.
const ID_CATPPUCCIN_LATTE: &str = "catppuccin-latte";

/// What [`ID_ONE_DARK`] was called before the schemes had ids.
const LEGACY_ID_DARK: &str = "dark";
/// What [`ID_ONE_LIGHT`] was called before the schemes had ids.
const LEGACY_ID_LIGHT: &str = "light";

/// Every built-in scheme, in the order they should be presented.
///
/// The ids and the order are those of rugpui's built-in interface themes, so
/// picking one of those in the settings finds the scheme of the same name.
const BUILTIN_SCHEMES: [SchemeInfo; 10] = [
    SchemeInfo {
        id: ID_ONE_DARK,
        name: "One Dark",
        dark: true,
    },
    SchemeInfo {
        id: ID_ONE_LIGHT,
        name: "One Light",
        dark: false,
    },
    SchemeInfo {
        id: ID_SOLARIZED_DARK,
        name: "Solarized Dark",
        dark: true,
    },
    SchemeInfo {
        id: ID_SOLARIZED_LIGHT,
        name: "Solarized Light",
        dark: false,
    },
    SchemeInfo {
        id: ID_GRUVBOX_DARK,
        name: "Gruvbox Dark",
        dark: true,
    },
    SchemeInfo {
        id: ID_DRACULA,
        name: "Dracula",
        dark: true,
    },
    SchemeInfo {
        id: ID_CATPPUCCIN_FRAPPE,
        name: "Catppuccin Frappé",
        dark: true,
    },
    SchemeInfo {
        id: ID_CATPPUCCIN_MACCHIATO,
        name: "Catppuccin Macchiato",
        dark: true,
    },
    SchemeInfo {
        id: ID_CATPPUCCIN_MOCHA,
        name: "Catppuccin Mocha",
        dark: true,
    },
    SchemeInfo {
        id: ID_CATPPUCCIN_LATTE,
        name: "Catppuccin Latte",
        dark: false,
    },
];

/// The shared Solarized accent + base palette laid out over the 16 ANSI slots.
///
/// Solarized defines a single palette for both of its variants; only the
/// foreground and background picks differ. The ANSI assignment below is the one
/// from Ethan Schoonover's official `solarized.xresources`:
/// `color0` = base02, `color8` = base03, `color9` = orange, `color10` = base01,
/// `color11` = base00, `color12` = base0, `color13` = violet, `color14` = base1,
/// `color7` = base2 and `color15` = base3.
const SOLARIZED_ANSI: [Rgb; 16] = [
    // Normal.
    Rgb::from_u32(0x073642), // black   -> base02
    Rgb::from_u32(0xdc322f), // red     -> red
    Rgb::from_u32(0x859900), // green   -> green
    Rgb::from_u32(0xb58900), // yellow  -> yellow
    Rgb::from_u32(0x268bd2), // blue    -> blue
    Rgb::from_u32(0xd33682), // magenta -> magenta
    Rgb::from_u32(0x2aa198), // cyan    -> cyan
    Rgb::from_u32(0xeee8d5), // white   -> base2
    // Bright.
    Rgb::from_u32(0x002b36), // bright black   -> base03
    Rgb::from_u32(0xcb4b16), // bright red     -> orange
    Rgb::from_u32(0x586e75), // bright green   -> base01
    Rgb::from_u32(0x657b83), // bright yellow  -> base00
    Rgb::from_u32(0x839496), // bright blue    -> base0
    Rgb::from_u32(0x6c71c4), // bright magenta -> violet
    Rgb::from_u32(0x93a1a1), // bright cyan    -> base1
    Rgb::from_u32(0xfdf6e3), // bright white   -> base3
];

impl TerminalTheme {
    /// A dark palette in the spirit of Zed's / Atom's "One Dark".
    ///
    /// This is the default scheme and is registered under the id `one-dark`.
    pub fn dark() -> Self {
        Self {
            foreground: Rgb::from_u32(0xabb2bf),
            background: Rgb::from_u32(0x282c34),
            cursor: Rgb::from_u32(0x528bff),
            selection: Rgb::from_u32(0x3e4451),
            ansi: [
                // Normal.
                Rgb::from_u32(0x1e2127), // black
                Rgb::from_u32(0xe06c75), // red
                Rgb::from_u32(0x98c379), // green
                Rgb::from_u32(0xd19a66), // yellow
                Rgb::from_u32(0x61afef), // blue
                Rgb::from_u32(0xc678dd), // magenta
                Rgb::from_u32(0x56b6c2), // cyan
                Rgb::from_u32(0xabb2bf), // white
                // Bright.
                Rgb::from_u32(0x5c6370), // bright black
                Rgb::from_u32(0xff7b86), // bright red
                Rgb::from_u32(0xb5e890), // bright green
                Rgb::from_u32(0xe5c07b), // bright yellow
                Rgb::from_u32(0x7cc3ff), // bright blue
                Rgb::from_u32(0xd7a3ea), // bright magenta
                Rgb::from_u32(0x70d4e0), // bright cyan
                Rgb::from_u32(0xffffff), // bright white
            ],
        }
    }

    /// A light palette in the spirit of Zed's / Atom's "One Light".
    ///
    /// Registered under the id `one-light`.
    pub fn light() -> Self {
        Self {
            foreground: Rgb::from_u32(0x383a42),
            background: Rgb::from_u32(0xfafafa),
            cursor: Rgb::from_u32(0x526fff),
            selection: Rgb::from_u32(0xd4d7dd),
            ansi: [
                // Normal.
                Rgb::from_u32(0x383a42), // black
                Rgb::from_u32(0xe45649), // red
                Rgb::from_u32(0x50a14f), // green
                Rgb::from_u32(0xc18401), // yellow
                Rgb::from_u32(0x4078f2), // blue
                Rgb::from_u32(0xa626a4), // magenta
                Rgb::from_u32(0x0184bc), // cyan
                Rgb::from_u32(0xa0a1a7), // white
                // Bright.
                Rgb::from_u32(0x4f525e), // bright black
                Rgb::from_u32(0xff5a4e), // bright red
                Rgb::from_u32(0x5cbf5b), // bright green
                Rgb::from_u32(0xe39d02), // bright yellow
                Rgb::from_u32(0x5c8cff), // bright blue
                Rgb::from_u32(0xc435c1), // bright magenta
                Rgb::from_u32(0x019fdf), // bright cyan
                Rgb::from_u32(0xffffff), // bright white
            ],
        }
    }

    /// Solarized Dark by Ethan Schoonover.
    ///
    /// Background is `base03` (`#002b36`) and foreground is `base0`
    /// (`#839496`), with `base02` as the selection background. The 16 ANSI
    /// colors come from the project's official `solarized.xresources`.
    pub fn solarized_dark() -> Self {
        Self {
            foreground: Rgb::from_u32(0x839496), // base0
            background: Rgb::from_u32(0x002b36), // base03
            cursor: Rgb::from_u32(0x93a1a1),     // base1
            selection: Rgb::from_u32(0x073642),  // base02
            ansi: SOLARIZED_ANSI,
        }
    }

    /// Solarized Light by Ethan Schoonover.
    ///
    /// Shares its palette with [`TerminalTheme::solarized_dark`]; only the
    /// background (`base3`, `#fdf6e3`), foreground (`base00`, `#657b83`) and
    /// selection (`base2`) are flipped to the light end of the base ramp.
    pub fn solarized_light() -> Self {
        Self {
            foreground: Rgb::from_u32(0x657b83), // base00
            background: Rgb::from_u32(0xfdf6e3), // base3
            cursor: Rgb::from_u32(0x586e75),     // base01
            selection: Rgb::from_u32(0xeee8d5),  // base2
            ansi: SOLARIZED_ANSI,
        }
    }

    /// Gruvbox Dark by morhetz.
    ///
    /// Uses the medium contrast background `dark0` (`#282828`) and `light1`
    /// (`#ebdbb2`) as foreground. The ANSI assignment is the one from
    /// `gruvbox-contrib`'s `gruvbox-dark.xresources`: the neutral colors fill
    /// slots 1-6, their bright variants slots 9-14, `gray` is bright black and
    /// `light4` / `light1` are white and bright white.
    pub fn gruvbox_dark() -> Self {
        Self {
            foreground: Rgb::from_u32(0xebdbb2), // light1
            background: Rgb::from_u32(0x282828), // dark0
            cursor: Rgb::from_u32(0xebdbb2),     // light1
            selection: Rgb::from_u32(0x504945),  // dark2
            ansi: [
                // Normal.
                Rgb::from_u32(0x282828), // black   -> dark0
                Rgb::from_u32(0xcc241d), // red     -> neutral red
                Rgb::from_u32(0x98971a), // green   -> neutral green
                Rgb::from_u32(0xd79921), // yellow  -> neutral yellow
                Rgb::from_u32(0x458588), // blue    -> neutral blue
                Rgb::from_u32(0xb16286), // magenta -> neutral purple
                Rgb::from_u32(0x689d6a), // cyan    -> neutral aqua
                Rgb::from_u32(0xa89984), // white   -> light4
                // Bright.
                Rgb::from_u32(0x928374), // bright black   -> gray
                Rgb::from_u32(0xfb4934), // bright red
                Rgb::from_u32(0xb8bb26), // bright green
                Rgb::from_u32(0xfabd2f), // bright yellow
                Rgb::from_u32(0x83a598), // bright blue
                Rgb::from_u32(0xd3869b), // bright magenta -> bright purple
                Rgb::from_u32(0x8ec07c), // bright cyan    -> bright aqua
                Rgb::from_u32(0xebdbb2), // bright white   -> light1
            ],
        }
    }

    /// Dracula, the official palette from `draculatheme.com`.
    ///
    /// Background `#282a36`, foreground `#f8f8f2` and the `Current Line` color
    /// `#44475a` as selection background. The 16 ANSI colors are taken from the
    /// project's own `dracula/xresources` definition, which maps `Purple` onto
    /// blue, `Pink` onto magenta and keeps neutral black/white ramps rather than
    /// reusing the accent colors.
    pub fn dracula() -> Self {
        Self {
            foreground: Rgb::from_u32(0xf8f8f2),
            background: Rgb::from_u32(0x282a36),
            cursor: Rgb::from_u32(0xf8f8f2),
            selection: Rgb::from_u32(0x44475a), // current line
            ansi: [
                // Normal.
                Rgb::from_u32(0x000000), // black
                Rgb::from_u32(0xff5555), // red
                Rgb::from_u32(0x50fa7b), // green
                Rgb::from_u32(0xf1fa8c), // yellow
                Rgb::from_u32(0xbd93f9), // blue    -> purple
                Rgb::from_u32(0xff79c6), // magenta -> pink
                Rgb::from_u32(0x8be9fd), // cyan
                Rgb::from_u32(0xbfbfbf), // white
                // Bright.
                Rgb::from_u32(0x4d4d4d), // bright black
                Rgb::from_u32(0xff6e67), // bright red
                Rgb::from_u32(0x5af78e), // bright green
                Rgb::from_u32(0xf4f99d), // bright yellow
                Rgb::from_u32(0xcaa9fa), // bright blue    -> bright purple
                Rgb::from_u32(0xff92d0), // bright magenta -> bright pink
                Rgb::from_u32(0x9aedfe), // bright cyan
                Rgb::from_u32(0xe6e6e6), // bright white
            ],
        }
    }

    /// Catppuccin Frappé, the lightest of Catppuccin's three dark flavors.
    ///
    /// Every color comes from the Catppuccin
    /// [palette](https://github.com/catppuccin/palette) (v1.8.0), whose
    /// `ansiColors` table is the terminal layout of its
    /// [style guide](https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md):
    /// `surface1`/`surface2` for black and bright black, `subtext0`/`subtext1`
    /// for white and bright white, pink in the magenta slot and teal in the
    /// cyan one. The six bright accents are not palette colors but the ones the
    /// guide derives from them (a step darker and more saturated, hue turned by
    /// two degrees), taken here as the palette publishes them.
    ///
    /// Foreground `text`, background `base`, a `rosewater` cursor, and the
    /// guide's selection — `overlay2` at a quarter — composited onto `base`,
    /// since a scheme's colors are opaque. That is also the selection of the
    /// Catppuccin interface and editor themes, so a selection reads the same
    /// in a terminal pane as in the chrome around it.
    pub fn catppuccin_frappe() -> Self {
        Self {
            foreground: Rgb::from_u32(0xc6d0f5), // text
            background: Rgb::from_u32(0x303446), // base
            cursor: Rgb::from_u32(0xf2d5cf),     // rosewater
            selection: Rgb::from_u32(0x494e63),  // overlay2 at 25% over base
            ansi: [
                // Normal.
                Rgb::from_u32(0x51576d), // black   -> surface1
                Rgb::from_u32(0xe78284), // red     -> red
                Rgb::from_u32(0xa6d189), // green   -> green
                Rgb::from_u32(0xe5c890), // yellow  -> yellow
                Rgb::from_u32(0x8caaee), // blue    -> blue
                Rgb::from_u32(0xf4b8e4), // magenta -> pink
                Rgb::from_u32(0x81c8be), // cyan    -> teal
                Rgb::from_u32(0xa5adce), // white   -> subtext0
                // Bright.
                Rgb::from_u32(0x626880), // bright black   -> surface2
                Rgb::from_u32(0xe67172), // bright red
                Rgb::from_u32(0x8ec772), // bright green
                Rgb::from_u32(0xd9ba73), // bright yellow
                Rgb::from_u32(0x7b9ef0), // bright blue
                Rgb::from_u32(0xf2a4db), // bright magenta
                Rgb::from_u32(0x5abfb5), // bright cyan
                Rgb::from_u32(0xb5bfe2), // bright white   -> subtext1
            ],
        }
    }

    /// Catppuccin Macchiato, the middle dark flavor: the layout of
    /// [`TerminalTheme::catppuccin_frappe`], read from the Macchiato palette.
    pub fn catppuccin_macchiato() -> Self {
        Self {
            foreground: Rgb::from_u32(0xcad3f5), // text
            background: Rgb::from_u32(0x24273a), // base
            cursor: Rgb::from_u32(0xf4dbd6),     // rosewater
            selection: Rgb::from_u32(0x404459),  // overlay2 at 25% over base
            ansi: [
                // Normal.
                Rgb::from_u32(0x494d64), // black   -> surface1
                Rgb::from_u32(0xed8796), // red     -> red
                Rgb::from_u32(0xa6da95), // green   -> green
                Rgb::from_u32(0xeed49f), // yellow  -> yellow
                Rgb::from_u32(0x8aadf4), // blue    -> blue
                Rgb::from_u32(0xf5bde6), // magenta -> pink
                Rgb::from_u32(0x8bd5ca), // cyan    -> teal
                Rgb::from_u32(0xa5adcb), // white   -> subtext0
                // Bright.
                Rgb::from_u32(0x5b6078), // bright black   -> surface2
                Rgb::from_u32(0xec7486), // bright red
                Rgb::from_u32(0x8ccf7f), // bright green
                Rgb::from_u32(0xe1c682), // bright yellow
                Rgb::from_u32(0x78a1f6), // bright blue
                Rgb::from_u32(0xf2a9dd), // bright magenta
                Rgb::from_u32(0x63cbc0), // bright cyan
                Rgb::from_u32(0xb8c0e0), // bright white   -> subtext1
            ],
        }
    }

    /// Catppuccin Mocha, the darkest flavor: the layout of
    /// [`TerminalTheme::catppuccin_frappe`], read from the Mocha palette.
    pub fn catppuccin_mocha() -> Self {
        Self {
            foreground: Rgb::from_u32(0xcdd6f4), // text
            background: Rgb::from_u32(0x1e1e2e), // base
            cursor: Rgb::from_u32(0xf5e0dc),     // rosewater
            selection: Rgb::from_u32(0x3b3d4f),  // overlay2 at 25% over base
            ansi: [
                // Normal.
                Rgb::from_u32(0x45475a), // black   -> surface1
                Rgb::from_u32(0xf38ba8), // red     -> red
                Rgb::from_u32(0xa6e3a1), // green   -> green
                Rgb::from_u32(0xf9e2af), // yellow  -> yellow
                Rgb::from_u32(0x89b4fa), // blue    -> blue
                Rgb::from_u32(0xf5c2e7), // magenta -> pink
                Rgb::from_u32(0x94e2d5), // cyan    -> teal
                Rgb::from_u32(0xa6adc8), // white   -> subtext0
                // Bright.
                Rgb::from_u32(0x585b70), // bright black   -> surface2
                Rgb::from_u32(0xf37799), // bright red
                Rgb::from_u32(0x89d88b), // bright green
                Rgb::from_u32(0xebd391), // bright yellow
                Rgb::from_u32(0x74a8fc), // bright blue
                Rgb::from_u32(0xf2aede), // bright magenta
                Rgb::from_u32(0x6bd7ca), // bright cyan
                Rgb::from_u32(0xbac2de), // bright white   -> subtext1
            ],
        }
    }

    /// Catppuccin Latte, the one light flavor.
    ///
    /// The layout of [`TerminalTheme::catppuccin_frappe`] read from the light
    /// end, where the guide swaps the two ramps: black and bright black are
    /// `subtext1` and `subtext0`, white and bright white `surface2` and
    /// `surface1`. One color departs from it. Latte's `rosewater` stands at
    /// 2.3:1 on `base`, too faint for the caret the file editor draws in this
    /// color, so the cursor is `rosewater` darkened in lightness alone until it
    /// reaches 3:1 — the same caret as the Catppuccin Latte editor theme.
    pub fn catppuccin_latte() -> Self {
        Self {
            foreground: Rgb::from_u32(0x4c4f69), // text
            background: Rgb::from_u32(0xeff1f5), // base
            cursor: Rgb::from_u32(0xd46e58),     // rosewater, darkened
            selection: Rgb::from_u32(0xd2d4dc),  // overlay2 at 25% over base
            ansi: [
                // Normal.
                Rgb::from_u32(0x5c5f77), // black   -> subtext1
                Rgb::from_u32(0xd20f39), // red     -> red
                Rgb::from_u32(0x40a02b), // green   -> green
                Rgb::from_u32(0xdf8e1d), // yellow  -> yellow
                Rgb::from_u32(0x1e66f5), // blue    -> blue
                Rgb::from_u32(0xea76cb), // magenta -> pink
                Rgb::from_u32(0x179299), // cyan    -> teal
                Rgb::from_u32(0xacb0be), // white   -> surface2
                // Bright.
                Rgb::from_u32(0x6c6f85), // bright black   -> subtext0
                Rgb::from_u32(0xde293e), // bright red
                Rgb::from_u32(0x49af3d), // bright green
                Rgb::from_u32(0xeea02d), // bright yellow
                Rgb::from_u32(0x456eff), // bright blue
                Rgb::from_u32(0xfe85d8), // bright magenta
                Rgb::from_u32(0x2d9fa8), // bright cyan
                Rgb::from_u32(0xbcc0cc), // bright white   -> surface1
            ],
        }
    }

    /// All built-in schemes, in presentation order.
    pub fn builtin() -> &'static [SchemeInfo] {
        &BUILTIN_SCHEMES
    }

    /// Whether the palette reads as a dark one.
    ///
    /// Decided from the relative luminance of the background, with the usual
    /// sRGB channel weights applied to the stored values rather than to
    /// linearised ones: gamma expansion drags every mid tone below the halfway
    /// mark, which would have plainly light backgrounds classed as dark.
    pub fn is_dark(&self) -> bool {
        let channel = |value: u8| value as f32 / 255.0;
        let luminance = 0.2126 * channel(self.background.r)
            + 0.7152 * channel(self.background.g)
            + 0.0722 * channel(self.background.b);
        luminance < 0.5
    }

    /// Replace the schemes loaded from the user's `schemes` directory.
    ///
    /// The whole list is swapped at once, so re-scanning the directory cannot
    /// leave a scheme behind that its file no longer defines. Ids that collide
    /// with a built-in one are the caller's to reject: [`TerminalTheme::by_name`]
    /// resolves the built-in first, so such a scheme would simply never be
    /// reachable.
    pub fn set_custom_schemes(schemes: Vec<CustomScheme>) {
        let mut registry = custom_schemes()
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *registry = schemes;
    }

    /// The schemes currently loaded from the user's `schemes` directory.
    pub fn custom_schemes() -> Vec<CustomScheme> {
        custom_schemes()
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Look up a scheme by its stable id. Ids are case-insensitive.
    ///
    /// Built-in schemes win over custom ones, and the two names the default
    /// schemes went by before they had ids — `dark` and `light` — still
    /// resolve. Returns `None` for anything else, which lets the settings layer
    /// distinguish a typo from a deliberate choice.
    pub fn by_name(id: &str) -> Option<Self> {
        if id.eq_ignore_ascii_case(ID_ONE_DARK) || id.eq_ignore_ascii_case(LEGACY_ID_DARK) {
            Some(Self::dark())
        } else if id.eq_ignore_ascii_case(ID_ONE_LIGHT) || id.eq_ignore_ascii_case(LEGACY_ID_LIGHT)
        {
            Some(Self::light())
        } else if id.eq_ignore_ascii_case(ID_SOLARIZED_DARK) {
            Some(Self::solarized_dark())
        } else if id.eq_ignore_ascii_case(ID_SOLARIZED_LIGHT) {
            Some(Self::solarized_light())
        } else if id.eq_ignore_ascii_case(ID_GRUVBOX_DARK) {
            Some(Self::gruvbox_dark())
        } else if id.eq_ignore_ascii_case(ID_DRACULA) {
            Some(Self::dracula())
        } else if id.eq_ignore_ascii_case(ID_CATPPUCCIN_FRAPPE) {
            Some(Self::catppuccin_frappe())
        } else if id.eq_ignore_ascii_case(ID_CATPPUCCIN_MACCHIATO) {
            Some(Self::catppuccin_macchiato())
        } else if id.eq_ignore_ascii_case(ID_CATPPUCCIN_MOCHA) {
            Some(Self::catppuccin_mocha())
        } else if id.eq_ignore_ascii_case(ID_CATPPUCCIN_LATTE) {
            Some(Self::catppuccin_latte())
        } else {
            custom_schemes()
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .iter()
                .find(|scheme| scheme.id.eq_ignore_ascii_case(id))
                .map(|scheme| scheme.theme.clone())
        }
    }

    /// Every selectable scheme: the built-in ones in presentation order, then
    /// the custom ones sorted by name.
    ///
    /// A custom scheme whose id shadows a built-in one is left out, since
    /// [`TerminalTheme::by_name`] would never hand it back anyway.
    pub fn all_schemes() -> Vec<SchemeEntry> {
        let mut entries: Vec<SchemeEntry> = BUILTIN_SCHEMES
            .iter()
            .map(|info| SchemeEntry {
                id: info.id.to_string(),
                name: info.name.to_string(),
                dark: info.dark,
                builtin: true,
            })
            .collect();

        let mut custom: Vec<SchemeEntry> = Self::custom_schemes()
            .into_iter()
            .filter(|scheme| {
                !BUILTIN_SCHEMES
                    .iter()
                    .any(|info| info.id.eq_ignore_ascii_case(&scheme.id))
            })
            .map(|scheme| SchemeEntry {
                dark: scheme.theme.is_dark(),
                id: scheme.id,
                name: scheme.name,
                builtin: false,
            })
            .collect();
        custom.sort_by(|a, b| a.name.cmp(&b.name));

        entries.append(&mut custom);
        entries
    }

    /// [`TerminalTheme::by_name`] with a fallback to the default scheme
    /// (`one-dark`), for settings that may hold a stale or misspelled id.
    pub fn by_name_or_default(id: &str) -> Self {
        Self::by_name(id).unwrap_or_default()
    }

    /// Turn a grid cell color into a concrete [`Rgb`] value.
    ///
    /// `is_foreground` tells the palette whether the color is used as text or
    /// as background color; only foreground colors are brightened by
    /// [`RunFlags::BOLD`] or darkened by [`RunFlags::DIM`], which is the
    /// behavior users expect from `xterm`-like terminals.
    ///
    /// Indexed colors follow the usual xterm-256 layout: `0..=15` map onto
    /// [`TerminalTheme::ansi`], `16..=231` onto the 6x6x6 color cube and
    /// `232..=255` onto the 24 step grayscale ramp.
    pub fn resolve(&self, color: Color, is_foreground: bool, flags: RunFlags) -> Rgb {
        self.resolve_over(color, is_foreground, flags, None)
    }

    /// [`TerminalTheme::resolve`], with the palette slots a program running in
    /// the terminal redefined for itself — `OSC 4` for the indexed colors,
    /// `OSC 10`–`12` for the foreground, background and cursor — taking the
    /// place of this scheme's.
    ///
    /// Bold and dim apply on top of whatever a slot ends up holding: bold red
    /// is still promoted to the bright red slot, redefined or not, and dim red
    /// is darkened from the red that was set.
    pub fn resolve_over(
        &self,
        color: Color,
        is_foreground: bool,
        flags: RunFlags,
        overrides: Option<&Colors>,
    ) -> Rgb {
        match color {
            Color::Spec(rgb) => Rgb::new(rgb.r, rgb.g, rgb.b),
            Color::Indexed(index) => self.resolve_indexed(index, is_foreground, flags, overrides),
            Color::Named(named) => self.resolve_named(named, is_foreground, flags, overrides),
        }
    }

    /// The color palette slot `index` holds, numbered the way
    /// `alacritty_terminal` numbers them: `0..=255` are the indexed colors,
    /// and the [`NamedColor`]s follow from [`NamedColor::Foreground`] (`256`)
    /// on, background and cursor next.
    ///
    /// A slot `overrides` holds wins over this scheme's. No bold or dim is
    /// applied: this is the color a program asking with `OSC 4;n;?` or
    /// `OSC 10`–`12` is told about. An index past the last named color reads
    /// as the foreground.
    pub fn slot(&self, index: usize, overrides: Option<&Colors>) -> Rgb {
        overrides
            .filter(|_| index < color::COUNT)
            .and_then(|colors| colors[index])
            .map_or_else(|| self.scheme_slot(index), |c| Rgb::new(c.r, c.g, c.b))
    }

    /// This scheme with the slots `overrides` holds laid over it: the
    /// foreground, background, cursor and 16 ANSI colors a screen drawn under
    /// those overrides shows. The selection color is the scheme's own; no
    /// sequence sets it.
    pub fn overlaid(&self, overrides: &Colors) -> Self {
        let slot = |index: usize| self.slot(index, Some(overrides));
        Self {
            foreground: slot(FOREGROUND),
            background: slot(BACKGROUND),
            cursor: slot(CURSOR),
            selection: self.selection,
            ansi: std::array::from_fn(slot),
        }
    }

    /// [`TerminalTheme::slot`] of the scheme alone.
    fn scheme_slot(&self, index: usize) -> Rgb {
        match index {
            // The 16 ANSI colors, normal then bright.
            0..=15 => self.ansi[index],
            // 6x6x6 color cube.
            16..=231 => {
                let index = (index - 16) as u8;
                let level = |value: u8| if value == 0 { 0 } else { value * 40 + 55 };
                Rgb::new(level(index / 36), level((index / 6) % 6), level(index % 6))
            }
            // Grayscale ramp.
            232..=255 => {
                let level = (index - 232) as u8 * 10 + 8;
                Rgb::new(level, level, level)
            }
            BACKGROUND => self.background,
            CURSOR => self.cursor,
            DIM_BLACK..=DIM_WHITE => self.ansi[index - DIM_BLACK].dimmed(),
            DIM_FOREGROUND => self.foreground.dimmed(),
            // The foreground and the bright foreground, which no scheme gives
            // a color of its own.
            _ => self.foreground,
        }
    }

    fn resolve_indexed(
        &self,
        index: u8,
        is_foreground: bool,
        flags: RunFlags,
        overrides: Option<&Colors>,
    ) -> Rgb {
        let index = usize::from(index);
        // Normal ANSI colors; bold text is promoted to the bright variant.
        if index < 8 && is_foreground {
            if flags.contains(RunFlags::BOLD) {
                return self.slot(index + 8, overrides);
            }
            if flags.contains(RunFlags::DIM) {
                return self.slot(index, overrides).dimmed();
            }
        }
        self.slot(index, overrides)
    }

    fn resolve_named(
        &self,
        named: NamedColor,
        is_foreground: bool,
        flags: RunFlags,
        overrides: Option<&Colors>,
    ) -> Rgb {
        let slot = |index: usize| self.slot(index, overrides);
        match named {
            NamedColor::Foreground => {
                if is_foreground && flags.contains(RunFlags::DIM) && !flags.contains(RunFlags::BOLD)
                {
                    slot(FOREGROUND).dimmed()
                } else {
                    slot(FOREGROUND)
                }
            }
            NamedColor::Background => slot(BACKGROUND),
            NamedColor::Cursor => slot(CURSOR),
            NamedColor::BrightForeground => slot(FOREGROUND),
            NamedColor::DimForeground => slot(FOREGROUND).dimmed(),
            // Darkened from the normal color, so that a program redefining red
            // gets a dim red that matches.
            NamedColor::DimBlack
            | NamedColor::DimRed
            | NamedColor::DimGreen
            | NamedColor::DimYellow
            | NamedColor::DimBlue
            | NamedColor::DimMagenta
            | NamedColor::DimCyan
            | NamedColor::DimWhite => slot(named as usize - DIM_BLACK).dimmed(),
            // Everything left over is one of the 16 ANSI colors.
            other => self.resolve_indexed(other as u8, is_foreground, flags, overrides),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use alacritty_terminal::vte::ansi::Rgb as VteRgb;

    #[test]
    fn packed_roundtrip() {
        let color = Rgb::from_u32(0x123456);
        assert_eq!(color, Rgb::new(0x12, 0x34, 0x56));
        assert_eq!(color.to_u32(), 0x123456);
    }

    #[test]
    fn spec_colors_pass_through() {
        let theme = TerminalTheme::dark();
        let color = Color::Spec(VteRgb { r: 1, g: 2, b: 3 });
        assert_eq!(
            theme.resolve(color, true, RunFlags::empty()),
            Rgb::new(1, 2, 3)
        );
    }

    #[test]
    fn bold_promotes_named_colors_to_bright() {
        let theme = TerminalTheme::dark();
        let red = Color::Named(NamedColor::Red);
        assert_eq!(theme.resolve(red, true, RunFlags::empty()), theme.ansi[1]);
        assert_eq!(theme.resolve(red, true, RunFlags::BOLD), theme.ansi[9]);
        // Background colors are never brightened.
        assert_eq!(theme.resolve(red, false, RunFlags::BOLD), theme.ansi[1]);
    }

    #[test]
    fn dim_darkens_foreground() {
        let theme = TerminalTheme::dark();
        let dimmed = theme.resolve(Color::Named(NamedColor::Foreground), true, RunFlags::DIM);
        assert!(dimmed.r < theme.foreground.r);
    }

    #[test]
    fn indexed_color_cube() {
        let theme = TerminalTheme::dark();
        // 16 is the first cube entry and is pure black.
        assert_eq!(
            theme.resolve(Color::Indexed(16), true, RunFlags::empty()),
            Rgb::new(0, 0, 0)
        );
        // 231 is the last cube entry and is pure white.
        assert_eq!(
            theme.resolve(Color::Indexed(231), true, RunFlags::empty()),
            Rgb::new(255, 255, 255)
        );
    }

    #[test]
    fn indexed_grayscale_ramp() {
        let theme = TerminalTheme::dark();
        assert_eq!(
            theme.resolve(Color::Indexed(232), true, RunFlags::empty()),
            Rgb::new(8, 8, 8)
        );
        assert_eq!(
            theme.resolve(Color::Indexed(255), true, RunFlags::empty()),
            Rgb::new(238, 238, 238)
        );
    }

    #[test]
    fn builtin_lists_every_scheme_exactly_once() {
        let schemes = TerminalTheme::builtin();
        assert_eq!(schemes.len(), 10);

        let mut ids: Vec<&str> = schemes.iter().map(|scheme| scheme.id).collect();
        ids.sort_unstable();
        let unique = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), unique, "duplicate scheme id");

        let mut names: Vec<&str> = schemes.iter().map(|scheme| scheme.name).collect();
        names.sort_unstable();
        let unique = names.len();
        names.dedup();
        assert_eq!(names.len(), unique, "duplicate scheme name");
    }

    #[test]
    fn every_advertised_id_resolves() {
        for scheme in TerminalTheme::builtin() {
            assert!(
                TerminalTheme::by_name(scheme.id).is_some(),
                "missing scheme {}",
                scheme.id
            );
        }
    }

    #[test]
    fn by_name_knows_all_ten_schemes() {
        for id in [
            "one-dark",
            "one-light",
            "solarized-dark",
            "solarized-light",
            "gruvbox-dark",
            "dracula",
            "catppuccin-frappe",
            "catppuccin-macchiato",
            "catppuccin-mocha",
            "catppuccin-latte",
        ] {
            assert!(TerminalTheme::by_name(id).is_some(), "missing scheme {id}");
        }
    }

    #[test]
    fn by_name_is_case_insensitive() {
        let lower = TerminalTheme::by_name("solarized-dark").expect("scheme");
        let upper = TerminalTheme::by_name("SOLARIZED-DARK").expect("scheme");
        let mixed = TerminalTheme::by_name("Solarized-Dark").expect("scheme");
        assert_eq!(lower.background, upper.background);
        assert_eq!(lower.background, mixed.background);
        assert_eq!(lower.ansi, mixed.ansi);
    }

    #[test]
    fn by_name_rejects_unknown_ids() {
        assert!(TerminalTheme::by_name("nonsense").is_none());
        assert!(TerminalTheme::by_name("").is_none());
        assert!(TerminalTheme::by_name("solarized").is_none());
    }

    #[test]
    fn by_name_or_default_falls_back_to_one_dark() {
        let fallback = TerminalTheme::by_name_or_default("nonsense");
        let expected = TerminalTheme::dark();
        assert_eq!(fallback.foreground, expected.foreground);
        assert_eq!(fallback.background, expected.background);
        assert_eq!(fallback.cursor, expected.cursor);
        assert_eq!(fallback.selection, expected.selection);
        assert_eq!(fallback.ansi, expected.ansi);

        // A known id is still honored.
        assert_eq!(
            TerminalTheme::by_name_or_default("dracula").background,
            TerminalTheme::dracula().background
        );
    }

    #[test]
    fn dark_and_light_are_the_one_dark_and_one_light_entries() {
        assert_eq!(
            TerminalTheme::by_name("one-dark").unwrap().ansi,
            TerminalTheme::dark().ansi
        );
        assert_eq!(
            TerminalTheme::by_name("one-light").unwrap().ansi,
            TerminalTheme::light().ansi
        );
        assert_eq!(
            TerminalTheme::default().background,
            TerminalTheme::dark().background
        );
    }

    #[test]
    fn scheme_darkness_flags_match_the_palettes() {
        for scheme in TerminalTheme::builtin() {
            let theme = TerminalTheme::by_name(scheme.id).expect("scheme");
            let brightness = |color: Rgb| color.r as u32 + color.g as u32 + color.b as u32;
            let is_dark = brightness(theme.background) < brightness(theme.foreground);
            assert_eq!(is_dark, scheme.dark, "wrong `dark` flag for {}", scheme.id);
        }
    }

    #[test]
    fn signature_colors_match_the_published_specs() {
        assert_eq!(
            TerminalTheme::solarized_dark().background,
            Rgb::from_u32(0x002b36),
            "solarized base03"
        );
        assert_eq!(
            TerminalTheme::solarized_dark().foreground,
            Rgb::from_u32(0x839496),
            "solarized base0"
        );
        assert_eq!(
            TerminalTheme::solarized_light().background,
            Rgb::from_u32(0xfdf6e3),
            "solarized base3"
        );
        assert_eq!(
            TerminalTheme::solarized_light().foreground,
            Rgb::from_u32(0x657b83),
            "solarized base00"
        );
        assert_eq!(TerminalTheme::dracula().foreground, Rgb::from_u32(0xf8f8f2));
        assert_eq!(TerminalTheme::dracula().background, Rgb::from_u32(0x282a36));
        assert_eq!(TerminalTheme::dracula().selection, Rgb::from_u32(0x44475a));
        assert_eq!(
            TerminalTheme::gruvbox_dark().background,
            Rgb::from_u32(0x282828)
        );
        assert_eq!(
            TerminalTheme::gruvbox_dark().foreground,
            Rgb::from_u32(0xebdbb2)
        );
    }

    /// Spot checks against the published Catppuccin palette: the page and the
    /// text of each flavor, and one generated bright accent, which is the part
    /// most easily copied from the wrong table.
    #[test]
    fn catppuccin_takes_the_published_palette() {
        for (theme, base, text) in [
            (TerminalTheme::catppuccin_frappe(), 0x303446, 0xc6d0f5),
            (TerminalTheme::catppuccin_macchiato(), 0x24273a, 0xcad3f5),
            (TerminalTheme::catppuccin_mocha(), 0x1e1e2e, 0xcdd6f4),
            (TerminalTheme::catppuccin_latte(), 0xeff1f5, 0x4c4f69),
        ] {
            assert_eq!(theme.background, Rgb::from_u32(base));
            assert_eq!(theme.foreground, Rgb::from_u32(text));
        }
        // Mocha's bright red is generated from its red, not equal to it.
        let mocha = TerminalTheme::catppuccin_mocha();
        assert_eq!(mocha.ansi[1], Rgb::from_u32(0xf38ba8));
        assert_eq!(mocha.ansi[9], Rgb::from_u32(0xf37799));
        // Latte swaps the black and white ramps: black is a dark tone there.
        let latte = TerminalTheme::catppuccin_latte();
        assert_eq!(latte.ansi[0], Rgb::from_u32(0x5c5f77));
        assert_eq!(latte.ansi[15], Rgb::from_u32(0xbcc0cc));
    }

    #[test]
    fn solarized_variants_share_one_palette() {
        assert_eq!(
            TerminalTheme::solarized_dark().ansi,
            TerminalTheme::solarized_light().ansi
        );
        // Spot check the accent colors against the published palette.
        let ansi = TerminalTheme::solarized_dark().ansi;
        assert_eq!(ansi[1], Rgb::from_u32(0xdc322f), "red");
        assert_eq!(ansi[2], Rgb::from_u32(0x859900), "green");
        assert_eq!(ansi[3], Rgb::from_u32(0xb58900), "yellow");
        assert_eq!(ansi[4], Rgb::from_u32(0x268bd2), "blue");
        assert_eq!(ansi[5], Rgb::from_u32(0xd33682), "magenta");
        assert_eq!(ansi[6], Rgb::from_u32(0x2aa198), "cyan");
        assert_eq!(ansi[9], Rgb::from_u32(0xcb4b16), "orange");
        assert_eq!(ansi[13], Rgb::from_u32(0x6c71c4), "violet");
    }

    #[test]
    fn gruvbox_pairs_neutral_and_bright_variants() {
        let ansi = TerminalTheme::gruvbox_dark().ansi;
        let pairs = [
            (1usize, 0xcc241du32, 0xfb4934u32), // red
            (2, 0x98971a, 0xb8bb26),            // green
            (3, 0xd79921, 0xfabd2f),            // yellow
            (4, 0x458588, 0x83a598),            // blue
            (5, 0xb16286, 0xd3869b),            // purple
            (6, 0x689d6a, 0x8ec07c),            // aqua
        ];
        for (index, neutral, bright) in pairs {
            assert_eq!(ansi[index], Rgb::from_u32(neutral), "neutral slot {index}");
            assert_eq!(
                ansi[index + 8],
                Rgb::from_u32(bright),
                "bright slot {index}"
            );
        }
        assert_eq!(ansi[8], Rgb::from_u32(0x928374), "gray");
    }

    #[test]
    fn dracula_maps_purple_to_blue_and_pink_to_magenta() {
        let ansi = TerminalTheme::dracula().ansi;
        assert_eq!(ansi[1], Rgb::from_u32(0xff5555), "red");
        assert_eq!(ansi[2], Rgb::from_u32(0x50fa7b), "green");
        assert_eq!(ansi[3], Rgb::from_u32(0xf1fa8c), "yellow");
        assert_eq!(ansi[4], Rgb::from_u32(0xbd93f9), "purple");
        assert_eq!(ansi[5], Rgb::from_u32(0xff79c6), "pink");
        assert_eq!(ansi[6], Rgb::from_u32(0x8be9fd), "cyan");
        assert_eq!(ansi[12], Rgb::from_u32(0xcaa9fa), "bright purple");
        assert_eq!(ansi[13], Rgb::from_u32(0xff92d0), "bright pink");
    }

    #[test]
    fn every_scheme_resolves_named_colors_from_its_own_palette() {
        for scheme in TerminalTheme::builtin() {
            let theme = TerminalTheme::by_name(scheme.id).expect("scheme");
            let flags = RunFlags::empty();
            assert_eq!(
                theme.resolve(Color::Named(NamedColor::Background), false, flags),
                theme.background,
                "{}",
                scheme.id
            );
            assert_eq!(
                theme.resolve(Color::Named(NamedColor::Red), true, RunFlags::BOLD),
                theme.ansi[9],
                "{}",
                scheme.id
            );
        }
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(Rgb::parse_hex("#123456"), Some(Rgb::new(0x12, 0x34, 0x56)));
        // The `#` is optional and the digits are case-insensitive.
        assert_eq!(Rgb::parse_hex("AABBCC"), Rgb::parse_hex("#aabbcc"));
        assert_eq!(Rgb::parse_hex("  #FfEeDd "), Some(Rgb::new(255, 238, 221)));
        assert_eq!(Rgb::from_u32(0x00ff7f).to_hex(), "#00ff7f");
        for scheme in TerminalTheme::builtin() {
            let theme = TerminalTheme::by_name(scheme.id).expect("scheme");
            assert_eq!(
                Rgb::parse_hex(&theme.background.to_hex()),
                Some(theme.background)
            );
        }
    }

    #[test]
    fn hex_rejects_everything_that_is_not_rrggbb() {
        for value in ["", "#", "#abc", "#abcdefff", "#gghhii", "rebeccapurple"] {
            assert!(Rgb::parse_hex(value).is_none(), "accepted {value:?}");
        }
    }

    #[test]
    fn scheme_file_round_trips_through_json() {
        let theme = TerminalTheme::dracula();
        let file = SchemeFile::from_theme("Dracula", &theme);
        let json = serde_json::to_string(&file).expect("serialize");

        // The key names are Windows Terminal's, not Rust's.
        assert!(json.contains("\"brightPurple\""), "{json}");
        assert!(json.contains("\"selectionBackground\""), "{json}");

        let parsed: SchemeFile = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, file);

        let restored = parsed.to_theme();
        assert_eq!(restored.background, theme.background);
        assert_eq!(restored.foreground, theme.foreground);
        assert_eq!(restored.cursor, theme.cursor);
        assert_eq!(restored.selection, theme.selection);
        assert_eq!(restored.ansi, theme.ansi);
    }

    #[test]
    fn a_real_windows_terminal_scheme_loads_with_its_extra_keys_ignored() {
        // Verbatim from a Windows Terminal `settings.json` scheme entry, down
        // to the uppercase digits, the absent `selectionBackground` and the
        // keys that mean nothing here.
        let json = r##"{
            "name": "Campbell",
            "cursorShape": "bar",
            "experimental.retroTerminalEffect": false,
            "background": "#0C0C0C",
            "foreground": "#CCCCCC",
            "cursorColor": "#FFFFFF",
            "black": "#0C0C0C",
            "red": "#C50F1F",
            "green": "#13A10E",
            "yellow": "#C19C00",
            "blue": "#0037DA",
            "purple": "#881798",
            "cyan": "#3A96DD",
            "white": "#CCCCCC",
            "brightBlack": "#767676",
            "brightRed": "#E74856",
            "brightGreen": "#16C60C",
            "brightYellow": "#F9F1A5",
            "brightBlue": "#3B78FF",
            "brightPurple": "#B4009E",
            "brightCyan": "#61D6D6",
            "brightWhite": "#F2F2F2"
        }"##;

        let file: SchemeFile = serde_json::from_str(json).expect("parse");
        assert_eq!(file.name, "Campbell");
        assert_eq!(file.selection_background, None);

        let theme = file.to_theme();
        assert_eq!(theme.background, Rgb::from_u32(0x0c0c0c));
        assert_eq!(theme.foreground, Rgb::from_u32(0xcccccc));
        assert_eq!(theme.cursor, Rgb::from_u32(0xffffff));
        // Windows Terminal's "purple" is the magenta slot.
        assert_eq!(theme.ansi[5], Rgb::from_u32(0x881798));
        assert_eq!(theme.ansi[13], Rgb::from_u32(0xb4009e));
        // The missing selection is a quarter of the way from the background
        // towards the foreground.
        assert_eq!(theme.selection, Rgb::new(0x3c, 0x3c, 0x3c));
        assert!(theme.is_dark());
    }

    #[test]
    fn a_missing_cursor_falls_back_to_the_foreground() {
        let mut file = SchemeFile::from_theme("Sample", &TerminalTheme::light());
        file.cursor_color = None;
        assert_eq!(file.to_theme().cursor, TerminalTheme::light().foreground);
    }

    #[test]
    fn an_unparseable_color_keeps_the_default_scheme_slot() {
        let mut file = SchemeFile::from_theme("Sample", &TerminalTheme::gruvbox_dark());
        file.blue = "not a color".to_string();
        file.background = "#ff0000".to_string();

        let theme = file.to_theme();
        assert_eq!(theme.background, Rgb::from_u32(0xff0000));
        assert_eq!(theme.ansi[4], TerminalTheme::dark().ansi[4]);
    }

    #[test]
    fn is_dark_follows_the_background() {
        assert!(TerminalTheme::dark().is_dark());
        assert!(TerminalTheme::solarized_dark().is_dark());
        assert!(TerminalTheme::gruvbox_dark().is_dark());
        assert!(TerminalTheme::dracula().is_dark());
        assert!(!TerminalTheme::light().is_dark());
        assert!(!TerminalTheme::solarized_light().is_dark());

        for scheme in TerminalTheme::builtin() {
            let theme = TerminalTheme::by_name(scheme.id).expect("scheme");
            assert_eq!(theme.is_dark(), scheme.dark, "{}", scheme.id);
        }
    }

    #[test]
    fn legacy_ids_still_resolve() {
        assert_eq!(
            TerminalTheme::by_name("dark").expect("dark").ansi,
            TerminalTheme::dark().ansi
        );
        assert_eq!(
            TerminalTheme::by_name("Light").expect("light").ansi,
            TerminalTheme::light().ansi
        );
    }

    // The registry is process-wide, so every assertion that depends on its
    // contents lives in this one test rather than racing a sibling.
    #[test]
    fn custom_schemes_resolve_and_list_after_the_builtins() {
        let mut palette = TerminalTheme::dark();
        palette.background = Rgb::from_u32(0xfefefe);

        TerminalTheme::set_custom_schemes(vec![
            CustomScheme {
                id: "zzz-custom".to_string(),
                name: "Zzz".to_string(),
                theme: palette.clone(),
            },
            CustomScheme {
                id: "aaa-custom".to_string(),
                name: "Aaa".to_string(),
                theme: TerminalTheme::dracula(),
            },
            // Shadowing a built-in id is pointless and must not show up twice.
            CustomScheme {
                id: "dracula".to_string(),
                name: "Not Dracula".to_string(),
                theme: palette.clone(),
            },
        ]);

        // Case-insensitive, like the built-in ids.
        assert_eq!(
            TerminalTheme::by_name("ZZZ-Custom")
                .expect("custom")
                .background,
            Rgb::from_u32(0xfefefe)
        );
        // The built-in wins over a custom scheme claiming its id.
        assert_eq!(
            TerminalTheme::by_name("dracula")
                .expect("dracula")
                .background,
            TerminalTheme::dracula().background
        );
        // An id nobody defines still falls back to the default.
        assert_eq!(
            TerminalTheme::by_name_or_default("nothing-here").background,
            TerminalTheme::dark().background
        );

        let entries = TerminalTheme::all_schemes();
        assert_eq!(entries.len(), BUILTIN_SCHEMES.len() + 2);
        assert!(entries[..BUILTIN_SCHEMES.len()].iter().all(|e| e.builtin));
        assert_eq!(entries[BUILTIN_SCHEMES.len()].id, "aaa-custom");
        assert_eq!(entries[BUILTIN_SCHEMES.len() + 1].id, "zzz-custom");
        // The listing's darkness flag comes from the palette itself.
        assert!(!entries[BUILTIN_SCHEMES.len() + 1].dark);
        assert!(entries[BUILTIN_SCHEMES.len()].dark);

        assert_eq!(TerminalTheme::custom_schemes().len(), 3);

        // Leave the registry as it was found.
        TerminalTheme::set_custom_schemes(Vec::new());
        assert!(TerminalTheme::by_name("zzz-custom").is_none());
        assert_eq!(TerminalTheme::all_schemes().len(), BUILTIN_SCHEMES.len());
    }

    #[test]
    fn named_special_colors() {
        let theme = TerminalTheme::light();
        let flags = RunFlags::empty();
        assert_eq!(
            theme.resolve(Color::Named(NamedColor::Background), false, flags),
            theme.background
        );
        assert_eq!(
            theme.resolve(Color::Named(NamedColor::Cursor), true, flags),
            theme.cursor
        );
    }

    #[test]
    fn slots_follow_alacritty_numbering() {
        let theme = TerminalTheme::dracula();
        assert_eq!(theme.slot(3, None), theme.ansi[3]);
        assert_eq!(theme.slot(15, None), theme.ansi[15]);
        assert_eq!(theme.slot(16, None), Rgb::new(0, 0, 0));
        assert_eq!(theme.slot(231, None), Rgb::new(0xff, 0xff, 0xff));
        assert_eq!(theme.slot(232, None), Rgb::new(8, 8, 8));
        assert_eq!(theme.slot(FOREGROUND, None), theme.foreground);
        assert_eq!(theme.slot(BACKGROUND, None), theme.background);
        assert_eq!(theme.slot(CURSOR, None), theme.cursor);
        assert_eq!(theme.slot(DIM_BLACK + 1, None), theme.ansi[1].dimmed());
        assert_eq!(theme.slot(DIM_FOREGROUND, None), theme.foreground.dimmed());
        // Nothing to look up past the table: the foreground, not a panic.
        assert_eq!(
            theme.slot(color::COUNT, Some(&Colors::default())),
            theme.foreground
        );
    }

    #[test]
    fn overrides_take_the_place_of_the_scheme() {
        let theme = TerminalTheme::dark();
        let mut overrides = Colors::default();
        overrides[1] = Some(VteRgb { r: 1, g: 2, b: 3 });
        overrides[NamedColor::Background] = Some(VteRgb { r: 4, g: 5, b: 6 });

        let red = Color::Named(NamedColor::Red);
        let flags = RunFlags::empty();
        assert_eq!(
            theme.resolve_over(red, true, flags, Some(&overrides)),
            Rgb::new(1, 2, 3)
        );
        assert_eq!(
            theme.resolve_over(
                Color::Named(NamedColor::DimRed),
                true,
                flags,
                Some(&overrides)
            ),
            Rgb::new(1, 2, 3).dimmed()
        );
        assert_eq!(
            theme.resolve_over(
                Color::Named(NamedColor::Background),
                false,
                flags,
                Some(&overrides)
            ),
            Rgb::new(4, 5, 6)
        );
        // Bold moves to the bright slot, which nothing redefined.
        assert_eq!(
            theme.resolve_over(red, true, RunFlags::BOLD, Some(&overrides)),
            theme.ansi[9]
        );

        let overlaid = theme.overlaid(&overrides);
        assert_eq!(overlaid.ansi[1], Rgb::new(1, 2, 3));
        assert_eq!(overlaid.ansi[2], theme.ansi[2]);
        assert_eq!(overlaid.background, Rgb::new(4, 5, 6));
        assert_eq!(overlaid.foreground, theme.foreground);
        assert_eq!(overlaid.selection, theme.selection);
    }
}
