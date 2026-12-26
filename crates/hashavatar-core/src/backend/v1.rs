//! Read-only semantic drawing commands. All coordinates and lengths are
//! signed Q16.16 pixel units; colors are straight-alpha sRGB RGBA8.
//! Values are observations, not inputs. No memory layout or wire format is implied.

use crate::{
    AvatarError, SceneReport, geometry, paint,
    scene::{self, SceneView},
};

/// Protocol revision for capability negotiation.
pub const VERSION: u32 = 1;

/// A validated scene borrowed from a prepared avatar. No public constructor.
pub struct Scene<'a> {
    view: SceneView<'a>,
    report: SceneReport,
}

impl<'a> Scene<'a> {
    pub(crate) fn new(view: SceneView<'a>, report: SceneReport) -> Self {
        Self { view, report }
    }

    /// Returns pixel width and height in that order.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.view.width(), self.view.height())
    }

    /// Returns the bounds validated by core during preparation.
    pub const fn report(&self) -> SceneReport {
        self.report
    }

    /// Iterates exactly the validated commands in painter's order. Propagate
    /// errors rather than submitting a partial stream to a backend.
    pub fn commands(
        &self,
    ) -> Result<impl Iterator<Item = Result<Command<'_>, AvatarError>>, AvatarError> {
        Ok(self.view.commands()?.map(|c| self.translate(*c)))
    }

    fn path(&self, index: u8, rule: geometry::FillRule) -> Result<Path<'_>, AvatarError> {
        let path = self.view.path(index)?;
        Ok(Path {
            points: path.points()?,
            closed: path.is_closed(),
            rule: match rule {
                geometry::FillRule::EvenOdd => FillRule::EvenOdd,
                geometry::FillRule::NonZero => FillRule::NonZero,
            },
        })
    }

    fn translate(&self, command: scene::Command) -> Result<Command<'_>, AvatarError> {
        use scene::Command as C;
        Ok(match command {
            C::Empty => return Err(AvatarError::InvalidScene),
            C::Fill(paint) => Command::Fill(to_paint(paint)),
            C::Rect { rect, paint } => Command::Rect(bounds(rect), to_paint(paint)),
            C::Ellipse {
                center,
                radius_x,
                radius_y,
                paint,
            } => Command::Ellipse(
                point(center),
                [radius_x.raw(), radius_y.raw()],
                to_paint(paint),
            ),
            C::Triangle { points, paint } => Command::Triangle(points.map(point), to_paint(paint)),
            C::Line { start, end, stroke } => {
                Command::Line(point(start), point(end), to_stroke(stroke))
            }
            C::Path {
                path_index,
                fill_rule,
                fill,
                stroke,
            } => Command::Path(
                self.path(path_index, fill_rule)?,
                fill.map(to_paint),
                stroke.map(to_stroke),
            ),
            C::PushClip(clip) => Command::PushClip(match clip {
                scene::Clip::Rect(rect) => Clip::Rect(bounds(rect)),
                scene::Clip::Ellipse {
                    center,
                    radius_x,
                    radius_y,
                } => Clip::Ellipse(point(center), [radius_x.raw(), radius_y.raw()]),
                scene::Clip::Path {
                    path_index,
                    fill_rule,
                } => Clip::Path(self.path(path_index, fill_rule)?),
            }),
            C::PopClip => Command::PopClip,
            C::PushOpacity(value) => Command::PushOpacity(value),
            C::PopOpacity => Command::PopOpacity,
        })
    }
}

/// A pair of horizontal and vertical Q16.16 components.
pub type Point = [i32; 2];

/// The winding rule for a filled path or path clip.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FillRule {
    /// Inside an odd number of crossings.
    EvenOdd,
    /// Inside a nonzero signed winding.
    NonZero,
}

/// Borrowed lowered polyline; the closing segment, if any, is implicit.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Path<'a> {
    points: &'a [geometry::Point],
    closed: bool,
    rule: FillRule,
}

impl Path<'_> {
    /// Vertices in drawing order, without exposing arena offsets.
    pub fn points(&self) -> impl ExactSizeIterator<Item = Point> {
        self.points.iter().copied().map(point)
    }

    /// Whether the stroke connects the last vertex to the first.
    pub const fn is_closed(self) -> bool {
        self.closed
    }

    /// The fill or clipping rule.
    pub const fn fill_rule(self) -> FillRule {
        self.rule
    }
}

/// A paint sample or two-stop clamped linear gradient.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Paint {
    /// Constant RGBA8 color.
    Solid([u8; 4]),
    /// Start point and color followed by end point and color.
    LinearGradient(Point, [u8; 4], Point, [u8; 4]),
}

/// Stroke width in Q16.16 pixels and its paint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stroke {
    /// Full line width.
    pub width: i32,
    /// Stroke paint.
    pub paint: Paint,
}

/// Geometry intersected with the active clip.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Clip<'a> {
    /// Left, top, right, bottom.
    Rect([i32; 4]),
    /// Center and radii.
    Ellipse(Point, Point),
    /// Lowered path with its winding rule.
    Path(Path<'a>),
}

/// Semantic command. No execution API accepts caller-constructed commands.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Command<'a> {
    /// Initial canvas paint, always the first command.
    Fill(Paint),
    /// Left, top, right, bottom and paint.
    Rect([i32; 4], Paint),
    /// Center, radii and paint.
    Ellipse(Point, Point, Paint),
    /// Vertices and paint.
    Triangle([Point; 3], Paint),
    /// Start, end and stroke.
    Line(Point, Point, Stroke),
    /// Lowered path, optional fill and optional stroke.
    Path(Path<'a>, Option<Paint>, Option<Stroke>),
    /// Intersect a clip until its matching pop.
    PushClip(Clip<'a>),
    /// Restore the previous clipping region.
    PopClip,
    /// Multiply opacity by this value divided by 255.
    PushOpacity(u8),
    /// Restore the previous opacity.
    PopOpacity,
}

fn point(p: geometry::Point) -> Point {
    [p.x.raw(), p.y.raw()]
}

fn bounds(r: geometry::Rect) -> [i32; 4] {
    [r.left.raw(), r.top.raw(), r.right.raw(), r.bottom.raw()]
}

fn to_stroke(stroke: scene::Stroke) -> Stroke {
    Stroke {
        width: stroke.width.raw(),
        paint: to_paint(stroke.paint),
    }
}

fn to_paint(p: paint::Paint) -> Paint {
    match p {
        paint::Paint::Solid(color) => Paint::Solid(color.channels()),
        paint::Paint::LinearGradient {
            start,
            end,
            start_color,
            end_color,
        } => Paint::LinearGradient(
            point(start),
            start_color.channels(),
            point(end),
            end_color.channels(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixed::Fixed, scene::SceneSink};

    #[test]
    fn semantic_stream_preserves_coordinates_paints_and_repeated_paths() -> Result<(), AvatarError>
    {
        use scene::Command as C;
        let mut source = scene::Scene::new(64, 64)?;
        let one = Fixed::from_integer(1)?;
        let half = Fixed::from_ratio(1, 2)?;
        let a = geometry::Point::new(Fixed::from_integer(-1)?, half);
        let b = geometry::Point::new(one, half);
        let c = geometry::Point::new(half, one);
        let mut path = geometry::Path::builder(a)?;
        path.line_to(b)?;
        path.line_to(c)?;
        let index = source.push_path(path.finish(true)?)?;
        let color = paint::Color::rgba(5, 12, 43, 99);
        let solid = paint::Paint::Solid(color);
        let gradient = paint::Paint::LinearGradient {
            start: a,
            end: b,
            start_color: color,
            end_color: paint::Color::TRANSPARENT,
        };
        source.push(C::Fill(solid))?;
        source.push(C::PushClip(scene::Clip::Path {
            path_index: index,
            fill_rule: geometry::FillRule::EvenOdd,
        }))?;
        source.push(C::PushOpacity(33))?;
        source.push(C::Path {
            path_index: index,
            fill_rule: geometry::FillRule::NonZero,
            fill: Some(gradient),
            stroke: Some(scene::Stroke {
                width: half,
                paint: solid,
            }),
        })?;
        source.push(C::PopOpacity)?;
        source.push(C::PopClip)?;
        let scene = Scene::new(source.view(), source.validate()?);
        let mut commands = scene.commands()?;
        let paint = Paint::Solid([5, 12, 43, 99]);
        assert!(commands.next() == Some(Ok(Command::Fill(paint))));
        let Some(Ok(Command::PushClip(Clip::Path(clip)))) = commands.next() else {
            return Err(AvatarError::InvalidScene);
        };
        let points = [[-65536, 32768], [65536, 32768], [32768, 65536]];
        assert!(clip.points().eq(points));
        assert!(clip.is_closed());
        assert_eq!(clip.fill_rule(), FillRule::EvenOdd);
        assert!(commands.next() == Some(Ok(Command::PushOpacity(33))));
        let Some(Ok(Command::Path(path, fill, stroke))) = commands.next() else {
            return Err(AvatarError::InvalidScene);
        };
        assert_eq!(path.fill_rule(), FillRule::NonZero);
        assert!(path.points().eq(points));
        assert_eq!(
            stroke,
            Some(Stroke {
                width: 32768,
                paint
            })
        );
        assert_eq!(
            fill,
            Some(Paint::LinearGradient(
                [-65536, 32768],
                [5, 12, 43, 99],
                [65536, 32768],
                [0; 4]
            ))
        );
        assert!(commands.eq([Ok(Command::PopOpacity), Ok(Command::PopClip)]));
        Ok(())
    }
}
