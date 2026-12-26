//! Allocator-free preparation into initialized, opaque caller storage.
//!
//! The companion `hashavatar-heapless` crate provides a const-sized workspace.
//! Use these lower-level APIs to supply separate or dynamically sized slices.
//! Slot contents are private, may change on failure, and are not serialized.
//! A preparation error never writes pixels or an SVG sink.

use crate::{
    AvatarAssetKey, AvatarError, AvatarRequest, IdentityCacheKey, LayoutReport, ResolvedStyle,
    RgbaSurfaceMut, SceneReport, SvgOptions,
    avatar::PreparedInfo,
    raster::render_validated_into,
    scene::{SceneView, rgba_len, storage::BorrowedScene},
    svg::write_scene_svg,
};

pub use crate::{
    raster::RasterScratch,
    scene::storage::{CommandSlot, PathSlot},
};

/// Command slots sufficient for every admitted request.
pub const MAX_COMMANDS: usize = crate::scene::MAX_SCENE_COMMANDS;
/// Path slots sufficient for every admitted request.
pub const MAX_PATHS: usize = crate::geometry::MAX_PATHS;

/// Exact scene and tightly packed output requirements for one request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requirements {
    /// Number of initialized command slots.
    pub commands: usize,
    /// Number of initialized path slots, including all lowered points.
    pub paths: usize,
    /// Visible RGBA8 bytes, excluding any caller-selected padding.
    pub rgba_bytes: usize,
}

impl AvatarRequest {
    /// Counts the same commands and paths as preparation without storing them.
    /// This optional sizing pass does not consume the request or validate
    /// the final scene. Even with enough storage, handle errors from
    /// [`Self::prepare_in`] before rendering.
    pub fn storage_requirements(&self) -> Result<Requirements, AvatarError> {
        let mut scene = BorrowedScene::with_slots(self.width, self.height, &mut [], &mut [])?;
        self.compile(&mut scene)?;
        Ok(Requirements {
            commands: scene.command_count,
            paths: scene.path_count,
            rgba_bytes: rgba_len(self.width, self.height)?,
        })
    }

    /// Compiles directly into the supplied storage. Unused slots are ignored.
    ///
    /// Insufficient capacity reports both exact counts. No partially written
    /// scene can be executed. Reuse all buffers once the result is dropped.
    pub fn prepare_in<'a>(
        &self,
        commands: &'a mut [CommandSlot],
        paths: &'a mut [PathSlot],
        scratch: &'a mut RasterScratch,
    ) -> Result<StoredAvatar<'a>, AvatarError> {
        let mut scene = BorrowedScene::with_slots(self.width, self.height, commands, paths)?;
        let info = self.compile(&mut scene)?;
        let scene = scene.finish()?;
        let report = scene.validate()?;
        Ok(StoredAvatar {
            scene,
            info,
            report,
            scratch,
        })
    }
}

/// Validated borrowed scene. It does not borrow the identity or request.
#[must_use = "render or inspect the prepared avatar"]
pub struct StoredAvatar<'a> {
    scene: SceneView<'a>,
    info: PreparedInfo,
    report: SceneReport,
    scratch: &'a mut RasterScratch,
}

impl StoredAvatar<'_> {
    /// Output width in pixels.
    pub const fn width(&self) -> u32 {
        self.scene.width()
    }

    /// Output height in pixels.
    pub const fn height(&self) -> u32 {
        self.scene.height()
    }

    /// Validated work and storage report.
    pub const fn scene_report(&self) -> SceneReport {
        self.report
    }

    /// Effective style after compatibility resolution.
    pub const fn resolved_style(&self) -> ResolvedStyle {
        self.info.resolved_style
    }

    /// Placement and fallback decisions.
    pub const fn layout_report(&self) -> LayoutReport {
        self.info.layout_report
    }

    /// Public identity cache key.
    pub const fn identity_cache_key(&self) -> IdentityCacheKey {
        self.info.identity_cache_key
    }

    /// Public canonical asset key, independent of storage.
    pub const fn asset_key(&self) -> AvatarAssetKey {
        self.info.asset_key
    }

    /// Renders into a validated surface, preserving padding. A dimension
    /// mismatch leaves it untouched. Discard output on execution errors.
    pub fn render_into(&mut self, surface: &mut RgbaSurfaceMut<'_>) -> Result<(), AvatarError> {
        // A path index is meaningful only in its own scene, including after
        // interrupted rendering or reuse of the same workspace.
        *self.scratch = RasterScratch::new();
        render_validated_into(&self.scene, surface, self.scratch)
    }

    /// Renders tightly packed RGBA8 and returns only the visible bytes.
    /// A short buffer is unchanged; bytes beyond the image are never touched.
    pub fn render_rgba_into<'p>(&mut self, pixels: &'p mut [u8]) -> Result<&'p [u8], AvatarError> {
        let required = self.report.rgba_bytes();
        let available = pixels.len();
        let visible = pixels
            .get_mut(..required)
            .ok_or(AvatarError::PixelCapacityExceeded {
                required,
                available,
            })?;
        let stride = usize::try_from(self.width())
            .ok()
            .and_then(|width| width.checked_mul(crate::RGBA8_BYTES_PER_PIXEL))
            .ok_or(AvatarError::NumericRange)?;
        let mut surface = RgbaSurfaceMut::new(visible, self.width(), self.height(), stride)?;
        self.render_into(&mut surface)?;
        Ok(visible)
    }

    /// Streams SVG. Supply a nonallocating writer for an allocator-free path.
    /// A failing writer may retain a prefix; retry with a fresh sink.
    pub fn write_svg(
        &self,
        writer: &mut impl core::fmt::Write,
        options: SvgOptions<'_>,
    ) -> Result<(), AvatarError> {
        write_scene_svg(&self.scene, writer, options)
    }
}
