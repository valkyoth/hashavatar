//! Little-endian storage layout paired with render.wgsl. The shader receives
//! no arena handles or request/identity data.
use super::{GpuError, Requirements};
use hashavatar_core::{
    PreparedAvatar,
    backend::v1::{Clip, Command, FillRule, Paint, Path, Point, Stroke},
};
use std::vec::Vec;

pub(super) struct Upload(pub(super) Vec<u8>);

impl Drop for Upload {
    fn drop(&mut self) {
        sanitization::wipe::vec(&mut self.0);
    }
}

fn word(value: i32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

fn point([x, y]: Point) -> [u32; 2] {
    [word(x), word(y)]
}

fn paint(value: Paint) -> [u32; 7] {
    match value {
        Paint::Solid(c) => [1, u32::from_le_bytes(c), 0, 0, 0, 0, 0],
        Paint::LinearGradient(a, ca, b, cb) => [
            2,
            u32::from_le_bytes(ca),
            u32::from_le_bytes(cb),
            word(a[0]),
            word(a[1]),
            word(b[0]),
            word(b[1]),
        ],
    }
}

fn size(n: usize) -> Result<u32, GpuError> {
    u32::try_from(n).map_err(|_| GpuError::BufferLimit)
}

struct Record([u32; 32]);

impl Record {
    fn set(&mut self, offset: usize, words: &[u32]) -> Result<(), GpuError> {
        self.0
            .get_mut(offset..)
            .and_then(|s| s.get_mut(..words.len()))
            .ok_or(GpuError::BufferLimit)?
            .copy_from_slice(words);
        Ok(())
    }

    fn stroke(&mut self, stroke: Stroke) -> Result<(), GpuError> {
        self.set(7, &[word(stroke.width)])?;
        self.set(16, &paint(stroke.paint))
    }

    fn path(&mut self, path: Path<'_>, vertices: &mut Vec<u8>) -> Result<(), GpuError> {
        let start = size(vertices.len() / 4)?;
        let count = size(path.points().len())?;
        self.set(
            1,
            &[
                start,
                count,
                u32::from(path.fill_rule() == FillRule::EvenOdd),
                u32::from(path.is_closed()),
            ],
        )?;
        for p in path.points() {
            append(vertices, point(p))?;
        }
        Ok(())
    }

    fn encode(cmd: Command<'_>, vertices: &mut Vec<u8>) -> Result<Self, GpuError> {
        let mut r = Self([0; 32]);
        let (tag, fill) = match cmd {
            Command::Fill(p) => (1, Some(p)),
            Command::Rect(bounds, p) => {
                r.set(1, &bounds.map(word))?;
                (2, Some(p))
            }
            Command::Ellipse(c, radii, p) => {
                r.set(1, &point(c))?;
                r.set(3, &point(radii))?;
                (3, Some(p))
            }
            Command::Triangle([a, b, c], p) => {
                r.set(1, &point(a))?;
                r.set(3, &point(b))?;
                r.set(5, &point(c))?;
                (4, Some(p))
            }
            Command::Line(a, b, s) => {
                r.set(1, &point(a))?;
                r.set(3, &point(b))?;
                r.stroke(s)?;
                (5, None)
            }
            Command::Path(path, p, s) => {
                r.path(path, vertices)?;
                if let Some(s) = s {
                    r.stroke(s)?;
                }
                (6, p)
            }
            Command::PushClip(Clip::Rect(bounds)) => {
                r.set(1, &bounds.map(word))?;
                (7, None)
            }
            Command::PushClip(Clip::Ellipse(c, radii)) => {
                r.set(1, &point(c))?;
                r.set(3, &point(radii))?;
                (8, None)
            }
            Command::PushClip(Clip::Path(path)) => {
                r.path(path, vertices)?;
                (9, None)
            }
            Command::PopClip => (10, None),
            Command::PushOpacity(value) => {
                r.set(1, &[u32::from(value)])?;
                (11, None)
            }
            Command::PopOpacity => (12, None),
        };
        r.set(0, &[tag])?;
        if let Some(p) = fill {
            r.set(8, &paint(p))?;
        }
        Ok(r)
    }
}

fn append<const N: usize>(out: &mut Vec<u8>, words: [u32; N]) -> Result<(), GpuError> {
    if out.capacity().saturating_sub(out.len()) / 4 < N {
        return Err(GpuError::BufferLimit);
    }
    for n in words {
        out.extend_from_slice(&n.to_le_bytes());
    }
    Ok(())
}

pub(super) fn pack(avatar: &PreparedAvatar, req: Requirements) -> Result<Upload, GpuError> {
    let scene = avatar.backend_scene_v1();
    let count = scene.report().command_count();
    let bytes = usize::try_from(req.scene_bytes()).map_err(|_| GpuError::BufferLimit)?;
    let records_end = count
        .checked_mul(128)
        .and_then(|n| n.checked_add(64))
        .filter(|n| *n <= bytes)
        .ok_or(GpuError::BufferLimit)?;
    let mut upload = Upload(Vec::new());
    let out = &mut upload.0;
    out.try_reserve_exact(bytes)
        .map_err(|_| GpuError::Allocation)?;
    append(
        out,
        [
            avatar.width(),
            avatar.height(),
            size(count)?,
            u32::try_from(req.padded_row_bytes() / 4).map_err(|_| GpuError::BufferLimit)?,
        ],
    )?;
    out.resize(records_end, 0);
    let mut offset = 64_usize;
    for command in scene.commands().map_err(GpuError::Scene)? {
        let record = Record::encode(command.map_err(GpuError::Scene)?, out)?;
        let end = offset
            .checked_add(128)
            .filter(|n| *n <= records_end)
            .ok_or(GpuError::BufferLimit)?;
        let dst = out.get_mut(offset..end).ok_or(GpuError::BufferLimit)?;
        for (slot, value) in dst.as_chunks_mut::<4>().0.iter_mut().zip(record.0) {
            slot.copy_from_slice(&value.to_le_bytes());
        }
        offset = end;
    }
    if offset != records_end || out.len() != bytes {
        return Err(GpuError::BufferLimit);
    }
    Ok(upload)
}
