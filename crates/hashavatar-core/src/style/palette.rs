use crate::{AvatarKind, AvatarTraitVector};

/// Stable RGB color exposed by resolved palette roles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvatarRgb {
    channels: [u8; 3],
}

impl AvatarRgb {
    /// Creates an RGB value.
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self {
            channels: [red, green, blue],
        }
    }

    /// Returns `[red, green, blue]` channels.
    pub const fn channels(self) -> [u8; 3] {
        self.channels
    }
}

/// Named integer-only color palette.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum AvatarPalette {
    /// Identity-derived family colors.
    #[default]
    Default,
    /// Bright mint roles.
    NeonMint,
    /// Soft pink roles.
    PastelPink,
    /// Deep red roles.
    Crimson,
    /// Warm gold roles.
    Gold,
    /// Blue-green roles.
    DeepSeaBlue,
}

impl AvatarPalette {
    /// Complete palette catalog in stable identifier order.
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::NeonMint,
        Self::PastelPink,
        Self::Crimson,
        Self::Gold,
        Self::DeepSeaBlue,
    ];

    /// Selects a palette deterministically from a trait sample.
    pub fn from_sample(value: u16) -> Self {
        Self::ALL
            .iter()
            .copied()
            .nth(usize::from(value) % Self::ALL.len())
            .unwrap_or_default()
    }

    /// Returns the stable catalog identifier.
    pub const fn catalog_id(self) -> u8 {
        self as u8
    }

    /// Returns the canonical ASCII label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::NeonMint => "neon-mint",
            Self::PastelPink => "pastel-pink",
            Self::Crimson => "crimson",
            Self::Gold => "gold",
            Self::DeepSeaBlue => "deep-sea-blue",
        }
    }
}

/// Resolved semantic colors consumed by family and layer compilers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvatarColorRoles {
    primary: AvatarRgb,
    secondary: AvatarRgb,
    accent: AvatarRgb,
    light: AvatarRgb,
    ink: AvatarRgb,
}

impl AvatarColorRoles {
    /// Returns the primary subject color.
    pub const fn primary(self) -> AvatarRgb {
        self.primary
    }
    /// Returns the secondary subject color.
    pub const fn secondary(self) -> AvatarRgb {
        self.secondary
    }
    /// Returns the accent and accessory color.
    pub const fn accent(self) -> AvatarRgb {
        self.accent
    }
    /// Returns the light contrast color.
    pub const fn light(self) -> AvatarRgb {
        self.light
    }
    /// Returns the dark line and detail color.
    pub const fn ink(self) -> AvatarRgb {
        self.ink
    }
}

pub(crate) fn resolve_color_roles(
    palette: AvatarPalette,
    traits: AvatarTraitVector,
    kind: AvatarKind,
) -> AvatarColorRoles {
    let (primary, secondary, accent) = match palette {
        AvatarPalette::Default => default_family_colors(kind, traits),
        AvatarPalette::NeonMint => (
            AvatarRgb::new(27, 235, 179),
            AvatarRgb::new(100, 246, 210),
            AvatarRgb::new(10, 145, 118),
        ),
        AvatarPalette::PastelPink => (
            AvatarRgb::new(246, 160, 196),
            AvatarRgb::new(252, 205, 224),
            AvatarRgb::new(190, 82, 132),
        ),
        AvatarPalette::Crimson => (
            AvatarRgb::new(190, 18, 60),
            AvatarRgb::new(244, 99, 128),
            AvatarRgb::new(120, 10, 40),
        ),
        AvatarPalette::Gold => (
            AvatarRgb::new(234, 179, 8),
            AvatarRgb::new(253, 224, 71),
            AvatarRgb::new(161, 98, 7),
        ),
        AvatarPalette::DeepSeaBlue => (
            AvatarRgb::new(14, 116, 144),
            AvatarRgb::new(45, 212, 191),
            AvatarRgb::new(15, 62, 92),
        ),
    };
    AvatarColorRoles {
        primary: varied(primary.channels(), traits.primary_hue(), 12),
        secondary: varied(secondary.channels(), traits.secondary_hue(), 8),
        accent: varied(accent.channels(), traits.accent_hue(), 8),
        light: family_light(kind),
        ink: family_ink(kind),
    }
}

fn default_family_colors(
    kind: AvatarKind,
    traits: AvatarTraitVector,
) -> (AvatarRgb, AvatarRgb, AvatarRgb) {
    // The top two bits select a characteristic tone. Keep the original
    // family color for half the identities, with two alternate tones.
    let tone = |sample: u16, base, first, second| match sample >> 14 {
        0 => first,
        3 => second,
        _ => base,
    };
    let primary = |base, a, b| tone(traits.primary_hue(), base, a, b);
    let secondary = |base, a, b| tone(traits.secondary_hue(), base, a, b);
    let colors = match kind {
        AvatarKind::Cat => (
            primary([202, 121, 50], [139, 152, 169], [225, 174, 94]),
            [241, 218, 187],
            [219, 143, 151],
        ),
        AvatarKind::Dog => (
            primary([187, 132, 75], [150, 91, 62], [218, 172, 111]),
            [117, 73, 45],
            [219, 151, 62],
        ),
        AvatarKind::Robot => (
            primary([180, 195, 203], [95, 173, 192], [160, 142, 201]),
            [79, 99, 113],
            [154, 205, 67],
        ),
        AvatarKind::Fox => (
            primary([225, 111, 42], [195, 76, 45], [230, 148, 43]),
            [248, 234, 205],
            [119, 67, 37],
        ),
        AvatarKind::Alien => (
            primary([132, 205, 127], [125, 191, 209], [179, 148, 222]),
            [84, 145, 88],
            [178, 223, 112],
        ),
        AvatarKind::Monster => (
            primary([119, 179, 91], [96, 182, 193], [181, 124, 187]),
            [70, 115, 77],
            [219, 153, 77],
        ),
        AvatarKind::Ghost => (
            primary([238, 243, 246], [194, 224, 247], [229, 211, 247]),
            [176, 190, 201],
            [124, 151, 174],
        ),
        AvatarKind::Slime => (
            primary([111, 188, 80], [62, 199, 164], [189, 202, 79]),
            [67, 132, 62],
            [189, 220, 86],
        ),
        AvatarKind::Bird => (
            primary([92, 157, 193], [62, 185, 173], [150, 142, 213]),
            [56, 111, 153],
            [232, 158, 54],
        ),
        AvatarKind::Wizard => (
            primary([73, 64, 133], [51, 121, 140], [135, 55, 103]),
            [222, 181, 148],
            [232, 175, 55],
        ),
        AvatarKind::Skull => (
            primary([226, 222, 205], [200, 218, 230], [235, 204, 165]),
            [177, 171, 151],
            [116, 108, 91],
        ),
        AvatarKind::Paws => (
            primary([173, 126, 91], [90, 98, 118], [193, 145, 98]),
            [220, 157, 164],
            [190, 96, 113],
        ),
        AvatarKind::Planet => (
            primary([75, 133, 190], [168, 95, 148], [218, 107, 62]),
            [223, 181, 94],
            [82, 176, 159],
        ),
        AvatarKind::Rocket => (
            [213, 220, 224],
            secondary([193, 68, 70], [74, 135, 180], [68, 149, 137]),
            [239, 145, 51],
        ),
        AvatarKind::Mushroom => (
            primary([199, 65, 69], [191, 107, 49], [146, 83, 159]),
            [239, 221, 180],
            [247, 240, 218],
        ),
        AvatarKind::Cactus => (
            primary([66, 145, 82], [57, 151, 134], [132, 166, 63]),
            [43, 107, 65],
            [220, 94, 153],
        ),
        AvatarKind::Frog => (
            primary([99, 178, 80], [82, 174, 148], [169, 193, 80]),
            [58, 125, 65],
            [225, 142, 157],
        ),
        AvatarKind::Panda => (
            primary([42, 47, 50], [52, 66, 95], [95, 65, 58]),
            [239, 238, 229],
            [112, 162, 112],
        ),
        AvatarKind::Cupcake => (
            [93, 151, 174],
            secondary([234, 157, 186], [147, 197, 173], [184, 153, 220]),
            [207, 57, 89],
        ),
        AvatarKind::Pizza => (
            [201, 126, 64],
            secondary([239, 199, 94], [244, 215, 132], [233, 160, 63]),
            [194, 57, 50],
        ),
        AvatarKind::Icecream => (
            primary([235, 151, 178], [140, 197, 174], [174, 124, 92]),
            [205, 161, 98],
            [120, 190, 173],
        ),
        AvatarKind::Octopus => (
            primary([165, 102, 181], [73, 162, 183], [220, 115, 128]),
            [105, 65, 128],
            [231, 151, 174],
        ),
        AvatarKind::Knight => (
            primary([161, 172, 181], [110, 149, 178], [194, 155, 96]),
            [103, 116, 127],
            [183, 59, 67],
        ),
        AvatarKind::Bear => (
            primary([139, 91, 58], [119, 87, 78], [201, 146, 78]),
            [209, 169, 119],
            [188, 119, 71],
        ),
        AvatarKind::Penguin => (
            primary([37, 47, 56], [41, 68, 108], [79, 56, 94]),
            [238, 241, 235],
            [231, 151, 55],
        ),
        AvatarKind::Dragon => (
            primary([71, 151, 83], [59, 153, 156], [205, 100, 75]),
            [167, 195, 105],
            [224, 151, 64],
        ),
        AvatarKind::Ninja => (
            primary([191, 55, 67], [75, 120, 204], [142, 80, 170]),
            [217, 171, 137],
            [70, 98, 151],
        ),
        AvatarKind::Astronaut => (
            primary([78, 151, 181], [52, 150, 144], [138, 103, 179]),
            [217, 224, 228],
            [221, 90, 67],
        ),
        AvatarKind::Diamond => (
            primary([63, 175, 201], [147, 107, 196], [60, 180, 139]),
            [139, 224, 232],
            [46, 115, 164],
        ),
        AvatarKind::CoffeeCup => (
            primary([174, 111, 70], [64, 143, 158], [183, 77, 88]),
            [91, 57, 42],
            [217, 161, 91],
        ),
        AvatarKind::Shield => (
            primary([119, 143, 166], [75, 104, 155], [144, 85, 87]),
            [184, 198, 208],
            [83, 171, 61],
        ),
    };
    (
        AvatarRgb { channels: colors.0 },
        AvatarRgb { channels: colors.1 },
        AvatarRgb { channels: colors.2 },
    )
}

// Keep a named palette recognizable without making every identity the same
// color. Use 5, 5 and 4 low bits per role, separate from the tone selector.
fn varied([r, g, b]: [u8; 3], sample: u16, range: i32) -> AvatarRgb {
    let adjust = |channel: u8, bits: u16| {
        let offset = i32::from(bits & 31) * (2 * range + 1) / 32 - range;
        u8::try_from((i32::from(channel) + offset).clamp(0, 255)).unwrap_or(channel)
    };
    AvatarRgb::new(
        adjust(r, sample),
        adjust(g, sample >> 5),
        adjust(b, ((sample >> 10) & 15) * 2 + 1),
    )
}

const fn family_light(kind: AvatarKind) -> AvatarRgb {
    match kind {
        AvatarKind::Wizard => AvatarRgb::new(232, 229, 218),
        AvatarKind::Skull => AvatarRgb::new(230, 226, 210),
        AvatarKind::Panda | AvatarKind::Penguin => AvatarRgb::new(244, 244, 237),
        _ => AvatarRgb::new(248, 248, 241),
    }
}

const fn family_ink(kind: AvatarKind) -> AvatarRgb {
    match kind {
        AvatarKind::Cat | AvatarKind::Dog => AvatarRgb::new(57, 42, 31),
        AvatarKind::Bear => AvatarRgb::new(34, 22, 18),
        AvatarKind::Fox => AvatarRgb::new(48, 37, 29),
        AvatarKind::Alien => AvatarRgb::new(38, 24, 50),
        AvatarKind::Ghost => AvatarRgb::new(48, 56, 74),
        AvatarKind::Slime | AvatarKind::Frog => AvatarRgb::new(35, 72, 35),
        AvatarKind::Dragon => AvatarRgb::new(24, 48, 34),
        _ => AvatarRgb::new(25, 29, 36),
    }
}
