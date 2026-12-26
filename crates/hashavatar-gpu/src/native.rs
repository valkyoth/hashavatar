//! Blocking native Metal or Vulkan compute. Call from an application-owned worker.
//! GPU results are not authoritative for pixel digests or CPU cache identity.

mod pack;
mod submit;

use crate::{
    AdapterKind, Backend, Decision, DeviceProfile, DeviceStatus, Fallback, Features, GpuError,
    Limits, PROTOCOL_VERSION, Policy, Requirements,
};
use core::{
    sync::atomic::{AtomicU8, Ordering},
    time::Duration,
};
use hashavatar_core::PreparedAvatar;
use std::{sync::Arc, vec::Vec};

#[cfg(target_os = "macos")]
const DRIVER: wgpu::Backends = wgpu::Backends::METAL;
#[cfg(target_os = "macos")]
const BACKEND: Backend = Backend::Metal;
/// Pixel contract for the noncanonical Metal path.
#[cfg(target_os = "macos")]
pub const CONTRACT_ID: &str = "hashavatar/gpu/metal-wgsl-rgba8/v1";

#[cfg(not(target_os = "macos"))]
const DRIVER: wgpu::Backends = wgpu::Backends::VULKAN;
#[cfg(not(target_os = "macos"))]
const BACKEND: Backend = Backend::Vulkan;
/// Pixel contract for the noncanonical Vulkan path.
#[cfg(not(target_os = "macos"))]
pub const CONTRACT_ID: &str = "hashavatar/gpu/vulkan-wgsl-rgba8/v1";

/// A native graphics adapter. Applications choose one explicitly before opening a queue.
pub struct Adapter {
    inner: wgpu::Adapter,
    info: wgpu::AdapterInfo,
}

impl Adapter {
    /// Enumerate headless adapters on the selected backend. An empty list means no device was found.
    pub fn enumerate() -> Vec<Self> {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = DRIVER;
        let instance = wgpu::Instance::new(descriptor);
        pollster::block_on(instance.enumerate_adapters(DRIVER))
            .into_iter()
            .map(|inner| Self {
                info: inner.get_info(),
                inner,
            })
            .collect()
    }

    /// Driver-reported device name, intended for a local device picker.
    pub fn name(&self) -> &str {
        &self.info.name
    }

    /// Device class reported by the provider.
    pub fn kind(&self) -> AdapterKind {
        match self.info.device_type {
            wgpu::DeviceType::Cpu => AdapterKind::Software,
            wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::DiscreteGpu => {
                AdapterKind::Hardware
            }
            _ => AdapterKind::Unknown,
        }
    }

    /// Whether this adapter advertises the required shader integer support.
    pub fn supports_shader_int64(&self) -> bool {
        self.inner.features().contains(wgpu::Features::SHADER_INT64)
    }

    /// Open an isolated device/queue pair and compile the built-in shader.
    /// No adapter substitution occurs. Software also requires permission at render time.
    pub fn open(self) -> Result<Renderer, GpuError> {
        let kind = self.kind();
        if kind == AdapterKind::Unknown {
            return Err(GpuError::AdapterRejected(kind));
        }
        if !self.supports_shader_int64() {
            return Err(GpuError::ShaderInt64Required);
        }
        let descriptor = wgpu::DeviceDescriptor {
            required_features: wgpu::Features::SHADER_INT64,
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(self.inner.request_device(&descriptor))
            .map_err(|_| GpuError::DeviceUnavailable)?;
        let health = Health::install(&device);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Hashavatar V1"),
            source: wgpu::ShaderSource::Wgsl(include_str!("native/render.wgsl").into()),
        });
        health.check(GpuError::Pipeline)?;
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Hashavatar V1"),
            layout: None,
            module: &shader,
            entry_point: Some("render"),
            compilation_options: Default::default(),
            cache: None,
        });
        health.check(GpuError::Pipeline)?;
        let layout = pipeline.get_bind_group_layout(0);
        health.check(GpuError::Pipeline)?;
        let limits = device.limits();
        let profile = DeviceProfile {
            backend: BACKEND,
            adapter: kind,
            protocol_version: PROTOCOL_VERSION,
            features: Features::ALL,
            max_clip_depth: 8,
            max_opacity_depth: 8,
            rgba8_readback: true,
            limits: Limits {
                max_buffer_bytes: limits.max_buffer_size,
                max_storage_binding_bytes: limits.max_storage_buffer_binding_size,
                max_storage_buffers: limits.max_storage_buffers_per_shader_stage,
                max_workgroup_size: [
                    limits.max_compute_workgroup_size_x,
                    limits.max_compute_workgroup_size_y,
                ],
                max_invocations: limits.max_compute_invocations_per_workgroup,
                max_workgroups_per_dimension: limits.max_compute_workgroups_per_dimension,
            },
        };
        Ok(Renderer {
            device,
            queue,
            pipeline,
            layout,
            health,
            profile,
            retired: false,
        })
    }
}

// This private device is used serially. Latch provider errors instead of
// letting the default uncaptured-error handler panic or print diagnostics.
#[derive(Default)]
struct Health(Arc<AtomicU8>);

impl Health {
    fn install(device: &wgpu::Device) -> Self {
        let health = Self::default();
        let lost = health.0.clone();
        device.set_device_lost_callback(move |_, _| {
            lost.fetch_or(4, Ordering::Release);
        });
        let errors = health.0.clone();
        device.on_uncaptured_error(Arc::new(move |error| {
            let code = if matches!(error, wgpu::Error::OutOfMemory { .. }) {
                2
            } else {
                1
            };
            errors.fetch_or(code, Ordering::Release);
        }));
        health
    }

    fn check(&self, failure: GpuError) -> Result<(), GpuError> {
        let bits = self.0.load(Ordering::Acquire);
        if bits & 4 != 0 {
            Err(GpuError::DeviceLost)
        } else if bits & 2 != 0 {
            Err(GpuError::Allocation)
        } else if bits != 0 {
            Err(failure)
        } else {
            Ok(())
        }
    }
}

/// A dedicated queue and cached compute pipeline. Only one render may be
/// in flight. Drop and reopen after device, submission, timeout or map errors.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    health: Health,
    profile: DeviceProfile,
    retired: bool,
}

/// Successful noncanonical image or an explicitly requested fallback decision.
#[must_use]
pub enum Outcome {
    /// Complete straight-alpha RGBA8 output.
    Rendered(Image),
    /// No pixels returned. The caller must separately admit and run CPU work.
    UseCpu(GpuError),
}

/// Tightly packed GPU result, deliberately distinct from a canonical CPU image.
#[must_use]
pub struct Image {
    pixels: Vec<u8>,
    dimensions: (u32, u32),
    adapter: AdapterKind,
}

impl Image {
    /// Borrow public straight-alpha RGBA8 pixels.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
    /// Transfer the pixel buffer to the caller.
    pub fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }
    /// Width and height in pixels.
    pub const fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }
    /// Native backend that produced these pixels.
    pub const fn backend(&self) -> Backend {
        BACKEND
    }
    /// Physical or explicitly authorized software adapter.
    pub const fn adapter(&self) -> AdapterKind {
        self.adapter
    }
    /// Noncanonical execution contract.
    pub const fn contract_id(&self) -> &'static str {
        CONTRACT_ID
    }
}

impl Renderer {
    /// Last observed status, with actual device limits. A snapshot never authorizes execution.
    pub fn status(&self) -> DeviceStatus {
        match self.health.check(GpuError::Submission) {
            Err(GpuError::DeviceLost) => DeviceStatus::Lost,
            Err(_) => DeviceStatus::Unavailable,
            Ok(()) if self.retired => DeviceStatus::Unavailable,
            Ok(()) => DeviceStatus::Available(self.profile),
        }
    }

    /// Render a validated scene using the selected device. The timeout covers
    /// waiting for GPU completion, not driver creation, host work or cancellation.
    /// A zero timeout skips submission. No partial image escapes on error.
    pub fn render(
        &mut self,
        avatar: &PreparedAvatar,
        policy: Policy,
        timeout: Duration,
    ) -> Result<Outcome, GpuError> {
        let req = Requirements::for_avatar(avatar).map_err(GpuError::Scene)?;
        if let Decision::UseCpu(reason) = req.negotiate(self.status(), policy)? {
            return Ok(Outcome::UseCpu(reason));
        }
        let result = if timeout.is_zero() {
            Err(GpuError::Timeout)
        } else {
            let upload = pack::pack(avatar, req)?;
            let result = self.execute(avatar, req, &upload, timeout);
            if result.is_err() {
                self.retired = true;
            }
            result
        };
        match result {
            Ok(image) => Ok(Outcome::Rendered(image)),
            Err(error) if policy.fallback == Fallback::AllowCpu => Ok(Outcome::UseCpu(error)),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hashavatar_core::{AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle};

    #[test]
    fn provider_errors_are_sticky_and_loss_takes_priority() {
        let health = Health::default();
        health.0.fetch_or(1, Ordering::Release);
        assert_eq!(
            health.check(GpuError::Submission),
            Err(GpuError::Submission)
        );
        health.0.fetch_or(2, Ordering::Release);
        assert_eq!(
            health.check(GpuError::Submission),
            Err(GpuError::Allocation)
        );
        health.0.fetch_or(4, Ordering::Release);
        assert_eq!(health.check(GpuError::Mapping), Err(GpuError::DeviceLost));
    }

    #[test]
    fn submitted_timeout_retires_device_or_completes_in_full() -> Result<(), GpuError> {
        let style = AvatarStyle::new(
            AvatarKind::Robot,
            AvatarBackground::Ocean,
            AvatarShape::Hexagon,
        );
        let prepared = AvatarRequest::new(512, 512, 5, b"timeout", style)
            .and_then(AvatarRequest::prepare)
            .map_err(GpuError::Scene)?;
        let policy = Policy {
            allow_software: true,
            max_total_bytes: 4 << 20,
            fallback: Fallback::Deny,
        };
        for adapter in Adapter::enumerate() {
            if adapter.kind() == AdapterKind::Unknown || !adapter.supports_shader_int64() {
                continue;
            }
            let mut renderer = adapter.open()?;
            match renderer.render(&prepared, policy, Duration::from_nanos(1)) {
                Err(GpuError::Timeout) => {
                    assert!(matches!(renderer.status(), DeviceStatus::Unavailable));
                    assert!(matches!(
                        renderer.render(&prepared, policy, Duration::from_secs(2)),
                        Err(GpuError::DeviceUnavailable)
                    ));
                }
                Ok(Outcome::Rendered(image)) => assert_eq!(image.pixels().len(), 512 * 512 * 4),
                _ => return Err(GpuError::Submission),
            }
        }
        Ok(())
    }

    #[test]
    fn destroyed_device_never_yields_pixels() -> Result<(), GpuError> {
        let style = AvatarStyle::new(
            AvatarKind::Robot,
            AvatarBackground::Ocean,
            AvatarShape::Hexagon,
        );
        let prepared = AvatarRequest::new(64, 64, 5, b"lost", style)
            .and_then(AvatarRequest::prepare)
            .map_err(GpuError::Scene)?;
        let policy = Policy {
            allow_software: true,
            max_total_bytes: 1 << 20,
            fallback: Fallback::Deny,
        };
        for adapter in Adapter::enumerate() {
            if adapter.kind() == AdapterKind::Unknown || !adapter.supports_shader_int64() {
                continue;
            }
            let mut renderer = adapter.open()?;
            renderer.device.destroy();
            let _ = renderer.device.poll(wgpu::PollType::Poll);
            assert!(
                renderer
                    .render(&prepared, policy, Duration::from_secs(2))
                    .is_err()
            );
            assert!(matches!(
                renderer.status(),
                DeviceStatus::Lost | DeviceStatus::Unavailable
            ));
        }
        Ok(())
    }
}
