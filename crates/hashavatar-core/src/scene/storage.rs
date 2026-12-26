use super::{Command, MAX_PATHS, MAX_SCENE_COMMANDS, Path, SceneReport, validate_dimensions};
use crate::AvatarError;

/// Preinitialized storage for one private command, including its paints.
/// Its representation is not a serialization format.
#[derive(Clone, Copy)]
pub struct CommandSlot(pub(super) Command);

impl CommandSlot {
    /// Initial value for a command slot.
    pub const EMPTY: Self = Self(Command::Empty);
}

/// Preinitialized storage for one private path, including its lowered points.
#[derive(Clone, Copy)]
pub struct PathSlot(pub(super) Path);

impl PathSlot {
    /// Initial value for a path slot.
    pub const EMPTY: Self = Self(Path::EMPTY);
}

pub(crate) struct SceneData<C, P> {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) commands: C,
    pub(crate) command_count: usize,
    pub(super) paths: P,
    pub(crate) path_count: usize,
}

pub(crate) type Scene = SceneData<[CommandSlot; MAX_SCENE_COMMANDS], [PathSlot; MAX_PATHS]>;
pub(crate) type SceneView<'a> = SceneData<&'a [CommandSlot], &'a [PathSlot]>;

impl Scene {
    pub(crate) fn new(width: u32, height: u32) -> Result<Self, AvatarError> {
        Self::with_slots(
            width,
            height,
            [CommandSlot::EMPTY; MAX_SCENE_COMMANDS],
            [PathSlot::EMPTY; MAX_PATHS],
        )
    }

    pub(crate) fn view(&self) -> SceneView<'_> {
        SceneData {
            width: self.width,
            height: self.height,
            commands: &self.commands,
            command_count: self.command_count,
            paths: &self.paths,
            path_count: self.path_count,
        }
    }

    pub(crate) fn validate(&self) -> Result<SceneReport, AvatarError> {
        self.view().validate()
    }

    #[cfg(test)]
    pub(crate) fn corrupt_first_command(&mut self) {
        if let Some(command) = self.commands.first_mut() {
            *command = CommandSlot::EMPTY;
        }
    }
}

impl<C, P> SceneData<C, P> {
    pub(crate) fn with_slots(
        width: u32,
        height: u32,
        commands: C,
        paths: P,
    ) -> Result<Self, AvatarError> {
        validate_dimensions(width, height)?;
        Ok(Self {
            width,
            height,
            commands,
            paths,
            command_count: 0,
            path_count: 0,
        })
    }

    pub(crate) const fn width(&self) -> u32 {
        self.width
    }
    pub(crate) const fn height(&self) -> u32 {
        self.height
    }
}

// The compiler only appends; it never reads prior slots. Count after a short
// buffer so the caller learns BOTH exact capacities from one failed attempt.
pub(crate) trait SceneSink {
    fn width(&self) -> u32;
    fn height(&self) -> u32;
    fn push(&mut self, command: Command) -> Result<(), AvatarError>;
    fn push_path(&mut self, path: Path) -> Result<u8, AvatarError>;
}

impl<C: AsMut<[CommandSlot]>, P: AsMut<[PathSlot]>> SceneSink for SceneData<C, P> {
    fn width(&self) -> u32 {
        self.width
    }
    fn height(&self) -> u32 {
        self.height
    }

    fn push(&mut self, command: Command) -> Result<(), AvatarError> {
        if self.command_count >= MAX_SCENE_COMMANDS {
            return Err(AvatarError::InvalidScene);
        }
        if let Some(slot) = self.commands.as_mut().get_mut(self.command_count) {
            *slot = CommandSlot(command);
        }
        self.command_count += 1;
        Ok(())
    }

    fn push_path(&mut self, path: Path) -> Result<u8, AvatarError> {
        let index = self.path_count;
        if index >= MAX_PATHS {
            return Err(AvatarError::InvalidScene);
        }
        if let Some(slot) = self.paths.as_mut().get_mut(index) {
            *slot = PathSlot(path);
        }
        self.path_count += 1;
        u8::try_from(index).map_err(|_| AvatarError::NumericRange)
    }
}

#[cfg(feature = "heapless")]
pub(crate) type BorrowedScene<'a> = SceneData<&'a mut [CommandSlot], &'a mut [PathSlot]>;

#[cfg(feature = "heapless")]
impl<'a> BorrowedScene<'a> {
    pub(crate) fn finish(self) -> Result<SceneView<'a>, AvatarError> {
        if self.command_count > self.commands.len() || self.path_count > self.paths.len() {
            return Err(AvatarError::SceneCapacityExceeded {
                required_commands: self.command_count,
                required_paths: self.path_count,
                available_commands: self.commands.len(),
                available_paths: self.paths.len(),
            });
        }
        Ok(SceneData {
            width: self.width,
            height: self.height,
            commands: self.commands,
            command_count: self.command_count,
            paths: self.paths,
            path_count: self.path_count,
        })
    }
}
