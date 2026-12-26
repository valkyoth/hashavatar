//! Caller-owned, allocator-free storage for the canonical Hashavatar renderer.
//!
//! ```
//! use hashavatar_heapless::{AvatarRequest, AvatarStyle, Workspace};
//!
//! let request = AvatarRequest::new(64, 64, 7, b"example", AvatarStyle::default())?;
//! let mut workspace = Workspace::new();
//! let mut pixels = [0; 64 * 64 * 4];
//! let rgba = workspace.render(&request, &mut pixels)?;
//! assert_eq!(rgba.len(), 16_384);
//! # Ok::<(), hashavatar_heapless::AvatarError>(())
//! ```
//!
//! Build this crate independently of allocating consumers for a binary
//! without a global allocator. Cargo can unify features across dependencies.
//! No Hashavatar workspace method falls back to owned output.

#![no_std]
#![forbid(unsafe_code)]

pub use hashavatar_core::{
    AccessoryStack, AvatarAccessory, AvatarAssetKey, AvatarBackground, AvatarError,
    AvatarExpression, AvatarIdentity, AvatarKind, AvatarPalette, AvatarRequest,
    AvatarRequestBuilder, AvatarShape, AvatarStyle, IdentityCacheKey, LayoutReport,
    MAX_ACCESSORY_LAYERS, MAX_DIMENSION, MAX_IDENTITY_BYTES, MAX_NAMESPACE_COMPONENT_BYTES,
    MAX_SVG_OUTPUT_BYTES, MIN_DIMENSION, PixelDigest, RGBA8_BYTES_PER_PIXEL, ResolvedStyle,
    RgbaSurfaceMut, SceneReport, StyleResolutionPolicy, SvgOptions,
    heapless::{
        CommandSlot, MAX_COMMANDS, MAX_PATHS, PathSlot, RasterScratch, Requirements, StoredAvatar,
    },
};

/// Storage sufficient for all catalog styles. Pixel bytes are supplied separately.
pub type Workspace = Storage<MAX_COMMANDS, MAX_PATHS>;

/// Preinitialized scene and raster scratch with caller-selected capacities.
///
/// Use [`AvatarRequest::storage_requirements`] for exact slot counts or
/// [`Workspace`] for every request. Command slots include paints. Path slots
/// include their bounded points. Additional slots never raise core limits.
/// Storage can be reused after success, errors or unwinding; it is not wiped
/// and must be treated as containing public visual data.
pub struct Storage<const COMMANDS: usize, const PATHS: usize> {
    commands: [CommandSlot; COMMANDS],
    paths: [PathSlot; PATHS],
    scratch: RasterScratch,
}

impl<const C: usize, const P: usize> Storage<C, P> {
    /// Size of this storage on the current target. Excludes the request,
    /// borrowed result, output, and ordinary call-stack temporaries.
    pub const BYTES: usize = core::mem::size_of::<Self>();

    /// Creates initialized storage without requiring an allocator.
    pub const fn new() -> Self {
        Self {
            commands: [CommandSlot::EMPTY; C],
            paths: [PathSlot::EMPTY; P],
            scratch: RasterScratch::new(),
        }
    }

    /// Compiles a scene, returning a borrow of the workspace only.
    /// No pixel or SVG writes take place during preparation.
    pub fn prepare(&mut self, request: &AvatarRequest) -> Result<StoredAvatar<'_>, AvatarError> {
        request.prepare_in(&mut self.commands, &mut self.paths, &mut self.scratch)
    }

    /// Prepares and renders tightly packed RGBA8 in caller-owned memory.
    /// Capacity errors leave all output untouched. On success the returned
    /// slice excludes unused trailing bytes and does not borrow this storage.
    pub fn render<'p>(
        &mut self,
        request: &AvatarRequest,
        pixels: &'p mut [u8],
    ) -> Result<&'p [u8], AvatarError> {
        self.prepare(request)?.render_rgba_into(pixels)
    }

    /// Prepares and renders into a validated surface, preserving row padding.
    pub fn render_into(
        &mut self,
        request: &AvatarRequest,
        surface: &mut RgbaSurfaceMut<'_>,
    ) -> Result<(), AvatarError> {
        self.prepare(request)?.render_into(surface)
    }
}

impl<const C: usize, const P: usize> Default for Storage<C, P> {
    fn default() -> Self {
        Self::new()
    }
}

/// Maximum (command slots, path slots) for this family in the frozen catalog.
/// Use the resolved family, or [`Workspace`] for automatic selection.
/// The two maxima need not occur in the same scene.
pub const fn family_capacity(kind: AvatarKind) -> (usize, usize) {
    match kind {
        AvatarKind::Cat => (64, 8),
        AvatarKind::Dog => (55, 8),
        AvatarKind::Robot => (54, 8),
        AvatarKind::Fox => (60, 8),
        AvatarKind::Alien => (53, 8),
        AvatarKind::Monster => (55, 8),
        AvatarKind::Ghost => (63, 8),
        AvatarKind::Slime => (60, 8),
        AvatarKind::Bird => (56, 8),
        AvatarKind::Wizard => (57, 8),
        AvatarKind::Skull => (51, 8),
        AvatarKind::Paws => (37, 1),
        AvatarKind::Planet => (26, 4),
        AvatarKind::Rocket => (28, 4),
        AvatarKind::Mushroom => (24, 2),
        AvatarKind::Cactus => (32, 2),
        AvatarKind::Frog => (57, 8),
        AvatarKind::Panda => (56, 8),
        AvatarKind::Cupcake => (35, 2),
        AvatarKind::Pizza => (29, 3),
        AvatarKind::Icecream => (33, 1),
        AvatarKind::Octopus => (64, 8),
        AvatarKind::Knight => (56, 8),
        AvatarKind::Bear => (54, 8),
        AvatarKind::Penguin => (59, 8),
        AvatarKind::Dragon => (58, 8),
        AvatarKind::Ninja => (52, 8),
        AvatarKind::Astronaut => (57, 8),
        AvatarKind::Diamond => (24, 2),
        AvatarKind::CoffeeCup => (27, 5),
        AvatarKind::Shield => (22, 5),
    }
}
