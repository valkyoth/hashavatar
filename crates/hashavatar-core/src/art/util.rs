use crate::{
    AvatarError, AvatarRgb,
    fixed::Fixed,
    geometry::{Point, Rect},
    paint::Color,
    scene::SceneSink,
};

#[derive(Clone, Copy)]
pub(super) struct Canvas {
    pub(super) bounds: Rect,
    pub(super) center: Point,
    pub(super) minimum: Fixed,
}

impl Canvas {
    pub(super) fn new(scene: &dyn SceneSink) -> Result<Self, AvatarError> {
        let width = Fixed::from_integer(
            i32::try_from(scene.width()).map_err(|_| AvatarError::NumericRange)?,
        )?;
        let height = Fixed::from_integer(
            i32::try_from(scene.height()).map_err(|_| AvatarError::NumericRange)?,
        )?;
        Ok(Self {
            bounds: Rect::new(Fixed::ZERO, Fixed::ZERO, width, height),
            center: Point::new(scale(width, 1, 2)?, scale(height, 1, 2)?),
            minimum: width.min(height),
        })
    }

    pub(super) fn centered_square(self) -> Result<Self, AvatarError> {
        let half = scale(self.minimum, 1, 2)?;
        Ok(Self {
            bounds: Rect::new(
                self.center.x.checked_sub(half)?,
                self.center.y.checked_sub(half)?,
                self.center.x.checked_add(half)?,
                self.center.y.checked_add(half)?,
            ),
            ..self
        })
    }

    pub(super) fn x(self, percent: i32) -> Result<Fixed, AvatarError> {
        let width = self.bounds.right.checked_sub(self.bounds.left)?;
        self.bounds.left.checked_add(scale(width, percent, 100)?)
    }

    pub(super) fn y(self, percent: i32) -> Result<Fixed, AvatarError> {
        let height = self.bounds.bottom.checked_sub(self.bounds.top)?;
        self.bounds.top.checked_add(scale(height, percent, 100)?)
    }

    pub(super) fn s(self, percent: i32) -> Result<Fixed, AvatarError> {
        scale(self.minimum, percent, 100)
    }
}

pub(super) fn scale(value: Fixed, numerator: i32, denominator: i32) -> Result<Fixed, AvatarError> {
    value.checked_mul(Fixed::from_ratio(numerator, denominator)?)
}

pub(crate) fn themed_color(sample: u16, floor: u8, ceiling: u8, phase: u8) -> Color {
    let span = u16::from(ceiling.saturating_sub(floor));
    let channel = |shift: u16| {
        let mixed = sample.rotate_left(u32::from(shift % 16));
        let scaled = u32::from(mixed)
            .saturating_mul(u32::from(span))
            .checked_div(u32::from(u16::MAX))
            .unwrap_or(0);
        floor.saturating_add(u8::try_from(scaled).unwrap_or(u8::MAX))
    };
    Color::rgb(channel(0), channel(u16::from(phase % 13)), channel(11))
}

pub(crate) fn role_color(color: AvatarRgb) -> Color {
    let [red, green, blue] = color.channels();
    Color::rgb(red, green, blue)
}
