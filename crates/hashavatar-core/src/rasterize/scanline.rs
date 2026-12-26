//! Cache the crossings of the current path at a pixel-center row. No extra
//! surface or per-image allocation is needed, even for the largest frame.

use super::{FillRule, Fixed, Point, edge, path_contains, path_edges};

type Edge = (Point, Point);

#[derive(Default)]
enum Crossings {
    #[default]
    Empty,
    Pair(Edge, Edge),
    Multiple,
}

impl Crossings {
    fn at(points: &[Point], y: Fixed) -> Self {
        let mut edges = path_edges(points).filter_map(|(a, b)| {
            // Use the same half-open vertex convention as the winding test.
            if a.y <= y && y < b.y {
                Some((a, b))
            } else if b.y <= y && y < a.y {
                Some((b, a))
            } else {
                None
            }
        });
        match (edges.next(), edges.next(), edges.next()) {
            (None, None, None) => Self::Empty,
            (Some(a), Some(b), None) => Self::Pair(a, b),
            _ => Self::Multiple,
        }
    }

    fn contains(&self, points: &[Point], sample: Point, rule: FillRule) -> bool {
        match *self {
            Self::Empty => false,
            // A closed path crossing the row twice has one edge in each
            // direction. Between them both fill rules agree. Comparing the
            // oriented edges directly avoids dividing or rounding intersections.
            Self::Pair((a, b), (c, d)) => (edge(a, b, sample) > 0) != (edge(c, d, sample) > 0),
            Self::Multiple => path_contains(points, sample, rule),
        }
    }
}

#[derive(Default)]
pub(crate) struct ClipScanline {
    key: Option<(u8, Fixed)>,
    crossings: Crossings,
}

impl ClipScanline {
    pub(crate) const fn new() -> Self {
        Self {
            key: None,
            crossings: Crossings::Empty,
        }
    }

    pub(super) fn contains(
        &mut self,
        path_index: u8,
        points: &[Point],
        sample: Point,
        rule: FillRule,
    ) -> bool {
        let key = (path_index, sample.y);
        if self.key != Some(key) {
            self.crossings = Crossings::at(points, sample.y);
            self.key = Some(key);
        }
        self.crossings.contains(points, sample, rule)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AvatarError;

    #[test]
    fn cached_crossings_match_winding_including_vertices_and_concave_rows()
    -> Result<(), AvatarError> {
        let point = |x, y| -> Result<_, AvatarError> {
            Ok(Point::new(Fixed::from_integer(x)?, Fixed::from_integer(y)?))
        };
        let diamond = [point(0, 7)?, point(7, 0)?, point(14, 7)?, point(7, 14)?];
        let concave = [
            point(0, 0)?,
            point(4, 8)?,
            point(9, 3)?,
            point(13, 9)?,
            point(13, 0)?,
        ];
        let mut cache = ClipScanline::default();
        for row in -2..=30 {
            for (index, path) in [(0, diamond.as_slice()), (1, concave.as_slice())] {
                for column in -2..=30 {
                    let p = Point::new(Fixed::from_ratio(column, 2)?, Fixed::from_ratio(row, 2)?);
                    for rule in [FillRule::EvenOdd, FillRule::NonZero] {
                        assert_eq!(
                            cache.contains(index, path, p, rule),
                            path_contains(path, p, rule),
                            "path {index}, point {p:?}, {rule:?}"
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
