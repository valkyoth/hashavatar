use hashavatar_core::{
    AvatarError, PreparedAvatar,
    backend::v1::{Clip, Command, FillRule, Paint, Path},
};

/// Optional semantics a backend must implement when used by a scene.
/// Initial solid fill and straight-alpha compositing are mandatory in V1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Feature {
    /// Rectangle drawing or clipping.
    Rect = 1,
    /// Ellipse drawing or clipping.
    Ellipse = 2,
    /// Filled triangles.
    Triangle = 4,
    /// Line segments.
    Line = 8,
    /// Lowered paths with even-odd winding.
    EvenOddPath = 16,
    /// Lowered paths with nonzero winding.
    NonZeroPath = 32,
    /// Stroking lowered paths.
    PathStroke = 64,
    /// Intersecting clip stack.
    Clip = 128,
    /// Multiplicative opacity stack.
    Opacity = 256,
    /// Two-stop linear gradients.
    Gradient = 512,
}

/// Set of V1 drawing semantics. Unknown bits cannot enter the set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Features(u16);

impl Features {
    /// Backend with no optional primitives.
    pub const NONE: Self = Self(0);
    /// Backend implementing all V1 semantics.
    pub const ALL: Self = Self(1023);

    /// Adds one supported feature.
    pub const fn with(self, feature: Feature) -> Self {
        Self(self.0 | feature as u16)
    }

    /// Removes one supported feature.
    pub const fn without(self, feature: Feature) -> Self {
        Self(self.0 & !(feature as u16))
    }

    /// Tests membership of one feature.
    pub const fn contains(self, feature: Feature) -> bool {
        self.0 & feature as u16 != 0
    }

    pub(crate) const fn missing(self, supported: Self) -> Self {
        Self(self.0 & !supported.0)
    }
}

/// Checked preflight for a prepared scene. Not an execution token.
/// Counts logical GPU buffers, not driver allocations or host scratch.
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requirements {
    features: Features,
    scene_bytes: u64,
    row_bytes: u64,
    output_bytes: u64,
    total_bytes: u64,
    groups: [u32; 2],
    clip_depth: usize,
    opacity_depth: usize,
}

impl Requirements {
    /// Inspect validated commands without allocating or calling a driver.
    pub fn for_avatar(avatar: &PreparedAvatar) -> Result<Self, AvatarError> {
        let scene = avatar.backend_scene_v1();
        let mut usage = Usage {
            features: Features::NONE,
            bytes: 64,
        };
        for item in scene.commands()? {
            usage.record(item?)?;
        }
        let (width, height) = scene.dimensions();
        let row_bytes = u64::from(width)
            .checked_mul(4)
            .and_then(|n| n.div_ceil(256).checked_mul(256))
            .ok_or(AvatarError::NumericRange)?;
        let output_bytes = row_bytes
            .checked_mul(u64::from(height))
            .ok_or(AvatarError::NumericRange)?;
        let total_bytes = output_bytes
            .checked_mul(2)
            .and_then(|n| n.checked_add(usage.bytes))
            .ok_or(AvatarError::NumericRange)?;
        Ok(Self {
            features: usage.features,
            scene_bytes: usage.bytes,
            row_bytes,
            output_bytes,
            total_bytes,
            groups: [width.div_ceil(8), height.div_ceil(8)],
            clip_depth: scene.report().maximum_clip_depth(),
            opacity_depth: scene.report().maximum_opacity_depth(),
        })
    }

    /// Required V1 primitives, paints and stack operations.
    pub const fn features(self) -> Features {
        self.features
    }
    /// Header, fixed command records and referenced points, including repeated uses.
    pub const fn scene_bytes(self) -> u64 {
        self.scene_bytes
    }
    /// Straight RGBA8 row stride with 256-byte alignment.
    pub const fn padded_row_bytes(self) -> u64 {
        self.row_bytes
    }
    /// Bytes in each of the output and readback buffers.
    pub const fn output_bytes(self) -> u64 {
        self.output_bytes
    }
    /// Sum of scene, padded output and separate readback buffer sizes.
    pub const fn total_bytes(self) -> u64 {
        self.total_bytes
    }
    /// Maximum simultaneous clip stack entries.
    pub const fn clip_depth(self) -> usize {
        self.clip_depth
    }
    /// Maximum simultaneous opacity stack entries.
    pub const fn opacity_depth(self) -> usize {
        self.opacity_depth
    }
    /// Workgroups in X and Y, each covering up to 8 by 8 pixels.
    pub const fn workgroups(self) -> [u32; 2] {
        self.groups
    }
}

struct Usage {
    features: Features,
    bytes: u64,
}

impl Usage {
    fn require(&mut self, feature: Feature) {
        self.features = self.features.with(feature);
    }

    fn paint(&mut self, paint: Paint) {
        if matches!(paint, Paint::LinearGradient(..)) {
            self.require(Feature::Gradient);
        }
    }

    fn path(&mut self, path: Path<'_>) -> Result<(), AvatarError> {
        self.require(match path.fill_rule() {
            FillRule::EvenOdd => Feature::EvenOddPath,
            FillRule::NonZero => Feature::NonZeroPath,
        });
        let count = u64::try_from(path.points().len()).map_err(|_| AvatarError::NumericRange)?;
        self.bytes = count
            .checked_mul(8)
            .and_then(|n| self.bytes.checked_add(n))
            .ok_or(AvatarError::NumericRange)?;
        Ok(())
    }

    fn record(&mut self, command: Command<'_>) -> Result<(), AvatarError> {
        self.bytes = self
            .bytes
            .checked_add(128)
            .ok_or(AvatarError::NumericRange)?;
        match command {
            Command::Fill(paint) => self.paint(paint),
            Command::Rect(_, paint) => {
                self.require(Feature::Rect);
                self.paint(paint);
            }
            Command::Ellipse(_, _, paint) => {
                self.require(Feature::Ellipse);
                self.paint(paint);
            }
            Command::Triangle(_, paint) => {
                self.require(Feature::Triangle);
                self.paint(paint);
            }
            Command::Line(_, _, stroke) => {
                self.require(Feature::Line);
                self.paint(stroke.paint);
            }
            Command::Path(path, fill, stroke) => {
                self.path(path)?;
                if let Some(paint) = fill {
                    self.paint(paint);
                }
                if let Some(line) = stroke {
                    self.require(Feature::PathStroke);
                    self.paint(line.paint);
                }
            }
            Command::PushClip(clip) => {
                self.require(Feature::Clip);
                match clip {
                    Clip::Rect(_) => self.require(Feature::Rect),
                    Clip::Ellipse(..) => self.require(Feature::Ellipse),
                    Clip::Path(path) => self.path(path)?,
                }
            }
            Command::PushOpacity(_) => self.require(Feature::Opacity),
            Command::PopClip | Command::PopOpacity => {}
        }
        Ok(())
    }
}
