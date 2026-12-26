//! Subject coordinates use a 100 by 100 square centered in the output.
//! One transform for features, anchors and accessories keeps them registered.

use super::util::{Canvas, scale};
use crate::{
    AvatarError,
    fixed::Fixed,
    geometry::{FillRule, Path, Point, Rect},
    paint::{Color, Paint},
    scene::{Command, SceneSink, Stroke},
};

type Position = (i32, i32);
pub(super) type Draw = Result<(), AvatarError>;

pub(super) struct Brush<'a> {
    scene: &'a mut dyn SceneSink,
    canvas: Canvas,
}

impl<'a> Brush<'a> {
    pub(super) fn new(scene: &'a mut dyn SceneSink) -> Result<Self, AvatarError> {
        Ok(Self {
            canvas: Canvas::new(scene)?,
            scene,
        })
    }

    fn point(&self, (x, y): Position) -> Result<Point, AvatarError> {
        Ok(Point::new(
            self.canvas.center.x.checked_add(self.canvas.s(x - 50)?)?,
            self.canvas.center.y.checked_add(self.canvas.s(y - 50)?)?,
        ))
    }

    fn stroke(&self, width: i32, color: Color) -> Result<Stroke, AvatarError> {
        // A subpixel stroke can miss every pixel center at the minimum size.
        Ok(Stroke {
            width: self.canvas.s(width)?.max(Fixed::from_ratio(5, 4)?),
            paint: Paint::solid(color),
        })
    }

    pub(super) fn oval(&mut self, center: Position, rx: i32, ry: i32, color: Color) -> Draw {
        let minimum = Fixed::from_ratio(3, 4)?;
        self.scene.push(Command::Ellipse {
            center: self.point(center)?,
            radius_x: self.canvas.s(rx)?.max(minimum),
            radius_y: self.canvas.s(ry)?.max(minimum),
            paint: Paint::solid(color),
        })
    }

    pub(super) fn dot(&mut self, center: Position, radius: i32, color: Color) -> Draw {
        self.oval(center, radius, radius, color)
    }

    pub(super) fn rect(&mut self, start: Position, end: Position, color: Color) -> Draw {
        let a = self.point(start)?;
        let b = self.point(end)?;
        self.scene.push(Command::Rect {
            rect: Rect::new(a.x, a.y, b.x, b.y),
            paint: Paint::solid(color),
        })
    }

    pub(super) fn tri(&mut self, a: Position, b: Position, c: Position, color: Color) -> Draw {
        self.scene.push(Command::Triangle {
            points: [self.point(a)?, self.point(b)?, self.point(c)?],
            paint: Paint::solid(color),
        })
    }

    pub(super) fn line(
        &mut self,
        start: Position,
        end: Position,
        width: i32,
        color: Color,
    ) -> Draw {
        self.scene.push(Command::Line {
            start: self.point(start)?,
            end: self.point(end)?,
            stroke: self.stroke(width, color)?,
        })
    }

    pub(super) fn polygon(&mut self, points: &[Position], color: Color) -> Draw {
        let first = *points.first().ok_or(AvatarError::InvalidScene)?;
        let mut path = Path::builder(self.point(first)?)?;
        for point in points.iter().copied().skip(1) {
            path.line_to(self.point(point)?)?;
        }
        self.path(path.finish(true)?, Some(Paint::solid(color)), None)
    }

    pub(super) fn curve(
        &mut self,
        start: Position,
        control: Position,
        end: Position,
        width: i32,
        color: Color,
    ) -> Draw {
        self.curves(start, &[(control, end)], width, color)
    }

    pub(super) fn curves(
        &mut self,
        start: Position,
        segments: &[(Position, Position)],
        width: i32,
        color: Color,
    ) -> Draw {
        let mut path = Path::builder(self.point(start)?)?;
        for &(control, end) in segments {
            path.quad_to(self.point(control)?, self.point(end)?)?;
        }
        self.path(path.finish(false)?, None, Some(self.stroke(width, color)?))
    }

    pub(super) fn arch(
        &mut self,
        left: Position,
        right: Position,
        top: i32,
        width: i32,
        color: Color,
    ) -> Draw {
        let middle = (left.0 + right.0) / 2;
        self.curves(
            left,
            &[((left.0, top), (middle, top)), ((right.0, top), right)],
            width,
            color,
        )
    }

    /// A closed silhouette, defined by consecutive (control, end) pairs.
    pub(super) fn silhouette(
        &mut self,
        start: Position,
        curves: &[(Position, Position)],
        color: Color,
    ) -> Draw {
        let mut path = Path::builder(self.point(start)?)?;
        for &(control, end) in curves {
            path.quad_to(self.point(control)?, self.point(end)?)?;
        }
        self.path(path.finish(true)?, Some(Paint::solid(color)), None)
    }

    pub(super) fn ring(
        &mut self,
        center: Position,
        rx: i32,
        ry: i32,
        width: i32,
        color: Color,
    ) -> Draw {
        let center = self.point(center)?;
        let rx = self.canvas.s(rx)?;
        let ry = self.canvas.s(ry)?;
        let dx = scale(rx, 5_523, 10_000)?;
        let dy = scale(ry, 5_523, 10_000)?;
        let left = center.x.checked_sub(rx)?;
        let right = center.x.checked_add(rx)?;
        let top = center.y.checked_sub(ry)?;
        let bottom = center.y.checked_add(ry)?;
        let mut path = Path::builder(Point::new(left, center.y))?;
        path.cubic_to(
            Point::new(left, center.y.checked_sub(dy)?),
            Point::new(center.x.checked_sub(dx)?, top),
            Point::new(center.x, top),
        )?;
        path.cubic_to(
            Point::new(center.x.checked_add(dx)?, top),
            Point::new(right, center.y.checked_sub(dy)?),
            Point::new(right, center.y),
        )?;
        path.cubic_to(
            Point::new(right, center.y.checked_add(dy)?),
            Point::new(center.x.checked_add(dx)?, bottom),
            Point::new(center.x, bottom),
        )?;
        path.cubic_to(
            Point::new(center.x.checked_sub(dx)?, bottom),
            Point::new(left, center.y.checked_add(dy)?),
            Point::new(left, center.y),
        )?;
        self.path(path.finish(false)?, None, Some(self.stroke(width, color)?))
    }

    fn path(&mut self, path: Path, fill: Option<Paint>, stroke: Option<Stroke>) -> Draw {
        let path_index = self.scene.push_path(path)?;
        self.scene.push(Command::Path {
            path_index,
            fill_rule: FillRule::NonZero,
            fill,
            stroke,
        })
    }
}
