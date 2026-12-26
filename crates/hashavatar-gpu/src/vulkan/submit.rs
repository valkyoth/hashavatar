use super::{GpuError, Image, Renderer, Requirements, pack::Upload};
use core::time::Duration;
use hashavatar_core::PreparedAvatar;
use std::{sync::mpsc, vec::Vec};
use wgpu::BufferUsages as Usage;

impl Renderer {
    fn buffer(&self, size: u64, usage: Usage) -> Result<wgpu::Buffer, GpuError> {
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        });
        self.health.check(GpuError::Allocation)?;
        Ok(buffer)
    }

    pub(super) fn execute(
        &self,
        avatar: &PreparedAvatar,
        req: Requirements,
        upload: &Upload,
        timeout: Duration,
    ) -> Result<Image, GpuError> {
        let input = self.buffer(req.scene_bytes(), Usage::STORAGE | Usage::COPY_DST)?;
        let output = self.buffer(
            req.output_bytes(),
            Usage::STORAGE | Usage::COPY_SRC | Usage::COPY_DST,
        )?;
        let readback = self.buffer(req.output_bytes(), Usage::MAP_READ | Usage::COPY_DST)?;
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        self.health.check(GpuError::Submission)?;
        self.queue.write_buffer(&input, 0, &upload.0);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // Padding is never written by the shader, so clear the entire allocation.
        encoder.clear_buffer(&output, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            let [x, y] = req.workgroups();
            pass.dispatch_workgroups(x, y, 1);
        }
        encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, req.output_bytes());
        let commands = encoder.finish();
        self.health.check(GpuError::Submission)?;
        let index = self.queue.submit([commands]);
        self.health.check(GpuError::Submission)?;
        let index = index.ok_or(GpuError::Submission)?;
        let (tx, rx) = mpsc::sync_channel(1);
        readback.map_async(wgpu::MapMode::Read, .., move |res| {
            let _ = tx.send(res.is_ok());
        });
        let poll = self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: Some(timeout),
        });
        self.health.check(GpuError::Submission)?;
        match poll {
            Err(wgpu::PollError::Timeout) => return Err(GpuError::Timeout),
            Err(_) => return Err(GpuError::Submission),
            Ok(_) => {}
        }
        if rx.try_recv() != Ok(true) {
            return Err(GpuError::Mapping);
        }
        let pixels = readback
            .get_mapped_range(..)
            .map_err(|_| GpuError::Mapping)
            .and_then(|view| unpad(&view, avatar, req));
        readback.unmap();
        let mut pixels = pixels?;
        self.health.check(GpuError::Mapping)?;
        Ok(Image {
            pixels: core::mem::take(&mut pixels.0),
            dimensions: (avatar.width(), avatar.height()),
            adapter: self.profile.adapter,
        })
    }
}

fn unpad(view: &[u8], avatar: &PreparedAvatar, req: Requirements) -> Result<Upload, GpuError> {
    let stride = usize::try_from(req.padded_row_bytes()).map_err(|_| GpuError::Mapping)?;
    let visible = usize::try_from(avatar.width())
        .ok()
        .and_then(|n| n.checked_mul(4))
        .ok_or(GpuError::Mapping)?;
    if u64::try_from(view.len()) != Ok(req.output_bytes()) || stride < visible || visible == 0 {
        return Err(GpuError::Mapping);
    }
    let total = avatar.scene_report().rgba_bytes();
    let mut bytes = Upload(Vec::new());
    bytes
        .0
        .try_reserve_exact(total)
        .map_err(|_| GpuError::Allocation)?;
    for row in view.chunks_exact(stride) {
        let (data, padding) = row.split_at_checked(visible).ok_or(GpuError::Mapping)?;
        if padding.iter().any(|b| *b != 0) {
            return Err(GpuError::Mapping);
        }
        bytes.0.extend_from_slice(data);
    }
    if bytes.0.len() != total {
        return Err(GpuError::Mapping);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hashavatar_core::{
        AvatarBackground, AvatarError, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle,
    };

    #[test]
    fn rejects_truncated_and_dirty_padded_rows() -> Result<(), AvatarError> {
        let style = AvatarStyle::new(
            AvatarKind::Robot,
            AvatarBackground::Ocean,
            AvatarShape::Circle,
        );
        let prepared = AvatarRequest::new(65, 64, 2, b"padding", style)?.prepare()?;
        let req = Requirements::for_avatar(&prepared)?;
        let mut bytes = std::vec![0;512*64];
        assert!(unpad(&bytes, &prepared, req).is_ok());
        *bytes.last_mut().ok_or(AvatarError::InvalidSurface)? = 1;
        assert!(matches!(
            unpad(&bytes, &prepared, req),
            Err(GpuError::Mapping)
        ));
        bytes.pop();
        assert!(matches!(
            unpad(&bytes, &prepared, req),
            Err(GpuError::Mapping)
        ));
        Ok(())
    }
}
