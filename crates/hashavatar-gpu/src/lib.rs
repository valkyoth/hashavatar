//! Allocation-free GPU preflight by default. The optional `metal` (macOS)
//! and `vulkan` (Linux and Windows) features add native RGBA8 rendering.

#![no_std]
#![forbid(unsafe_code)]

#[cfg(any(
    all(feature = "metal", target_os = "macos"),
    all(feature = "vulkan", any(target_os = "linux", target_os = "windows"))
))]
extern crate std;

#[cfg(any(
    all(feature = "metal", target_os = "macos"),
    all(feature = "vulkan", any(target_os = "linux", target_os = "windows"))
))]
pub mod native;

#[cfg(all(feature = "metal", target_os = "macos"))]
pub use native as metal;

#[cfg(all(feature = "vulkan", any(target_os = "linux", target_os = "windows")))]
pub use native as vulkan;

mod requirements;

pub use hashavatar_core::backend::v1::VERSION as PROTOCOL_VERSION;
pub use requirements::{Feature, Features, Requirements};

/// Caller-selected graphics API. No API is implicitly selected or initialized.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Backend {
    /// Vulkan compute queue.
    Vulkan,
    /// Metal compute queue.
    Metal,
    /// Direct3D 12 compute queue.
    Dx12,
    /// Browser WebGPU.
    WebGpu,
}

/// Class of the selected adapter, not an inference from its API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterKind {
    /// Physical integrated or discrete device.
    Hardware,
    /// Software implementation of a graphics API.
    Software,
    /// A device whose class is not established.
    Unknown,
}

/// Effective limits of the selected device and compute queue, not advertised
/// adapter maxima. The caller must report actual granted limits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Largest individual buffer.
    pub max_buffer_bytes: u64,
    /// Largest single storage binding.
    pub max_storage_binding_bytes: u64,
    /// Storage bindings available to the compute stage.
    pub max_storage_buffers: u32,
    /// Maximum workgroup sizes for X and Y.
    pub max_workgroup_size: [u32; 2],
    /// Maximum invocations in one workgroup.
    pub max_invocations: u32,
    /// Maximum number of workgroups along each dispatch axis.
    pub max_workgroups_per_dimension: u32,
}

/// Caller-reported device and backend snapshot. A device alone does not
/// imply support for the V1 drawing protocol.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceProfile {
    /// Selected backend.
    pub backend: Backend,
    /// Physical or software adapter classification.
    pub adapter: AdapterKind,
    /// Protocol revision implemented by the translator.
    pub protocol_version: u32,
    /// Translator capabilities, not native hardware feature bits.
    pub features: Features,
    /// Maximum simultaneously active clips supported by the translator.
    pub max_clip_depth: usize,
    /// Maximum simultaneously active opacity groups supported by the translator.
    pub max_opacity_depth: usize,
    /// Support for the sole V1 output: straight-alpha sRGB RGBA8 storage and readback.
    pub rgba8_readback: bool,
    /// Effective device limits.
    pub limits: Limits,
}

/// Status observed by the application before preflight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceStatus {
    /// No adapter was selected or found.
    NoAdapter,
    /// No usable device and compute queue pair.
    Unavailable,
    /// The device was lost; previous snapshots are invalid.
    Lost,
    /// A caller-selected device and compute queue with known capabilities.
    Available(DeviceProfile),
}

/// Explicit fallback policy, independent of software graphics adapters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fallback {
    /// Report failure without recommending the CPU.
    Deny,
    /// Return an explicit CPU decision retaining the reason.
    AllowCpu,
}

/// Caller choices for one preflight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    /// Permit a known software graphics adapter. Unknown adapters always fail.
    pub allow_software: bool,
    /// Ceiling for the sum of all three logical buffers.
    pub max_total_bytes: u64,
    /// How to report an unsupported or unavailable GPU.
    pub fallback: Fallback,
}

/// Reason preflight or execution failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum GpuError {
    /// No adapter was supplied.
    NoAdapter,
    /// No usable device or compute queue.
    DeviceUnavailable,
    /// The selected device is lost.
    DeviceLost,
    /// Software was not authorized or the adapter class was unknown.
    AdapterRejected(AdapterKind),
    /// The translator does not implement V1.
    ProtocolMismatch(u32),
    /// Straight-alpha RGBA8 readback is unsupported.
    UnsupportedOutput,
    /// The backend lacks required drawing operations.
    UnsupportedFeatures(Features),
    /// The backend cannot represent the required clip or opacity nesting.
    StackDepth,
    /// The compute stage needs two storage bindings and an 8 by 8 workgroup.
    ComputeLimits,
    /// Dispatch exceeds a device axis limit.
    DispatchLimit,
    /// An individual allocation exceeds the device limit.
    BufferLimit,
    /// A storage binding is too large.
    BindingLimit,
    /// The application budget is insufficient.
    BudgetExceeded,
    /// Host or device memory could not be allocated.
    Allocation,
    /// Core refused to supply a complete validated command stream.
    Scene(hashavatar_core::AvatarError),
    /// Native 64-bit shader integer arithmetic is unavailable.
    ShaderInt64Required,
    /// The fixed shader or pipeline was rejected.
    Pipeline,
    /// The device rejected work or failed to complete a submission.
    Submission,
    /// Completion timed out, or a zero timeout prevented submission.
    Timeout,
    /// Readback mapping or layout validation failed.
    Mapping,
}

impl core::fmt::Display for GpuError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "GPU operation failed: {self:?}")
    }
}

impl core::error::Error for GpuError {}

/// Explicit preflight outcome. Neither branch performs rendering.
#[must_use = "inspect the selected route before scheduling work"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    /// The reported backend profile meets the planning requirements.
    Compatible {
        /// Graphics API of the selected device.
        backend: Backend,
        /// Class of the selected adapter.
        adapter: AdapterKind,
    },
    /// The caller permitted CPU fallback for this reason.
    UseCpu(GpuError),
}

impl Requirements {
    /// Compare this scene with the selected device. An allowed fallback is
    /// reported to the caller, never executed. Recheck after device changes.
    pub fn negotiate(self, status: DeviceStatus, policy: Policy) -> Result<Decision, GpuError> {
        match self.check(status, policy) {
            Err(error) if policy.fallback == Fallback::AllowCpu => Ok(Decision::UseCpu(error)),
            result => result,
        }
    }

    fn check(self, status: DeviceStatus, policy: Policy) -> Result<Decision, GpuError> {
        let device = match status {
            DeviceStatus::NoAdapter => return Err(GpuError::NoAdapter),
            DeviceStatus::Unavailable => return Err(GpuError::DeviceUnavailable),
            DeviceStatus::Lost => return Err(GpuError::DeviceLost),
            DeviceStatus::Available(device) => device,
        };
        match device.adapter {
            AdapterKind::Hardware => {}
            AdapterKind::Software if policy.allow_software => {}
            other => return Err(GpuError::AdapterRejected(other)),
        }
        if device.protocol_version != PROTOCOL_VERSION {
            return Err(GpuError::ProtocolMismatch(device.protocol_version));
        }
        if !device.rgba8_readback {
            return Err(GpuError::UnsupportedOutput);
        }
        let missing = self.features().missing(device.features);
        if missing != Features::NONE {
            return Err(GpuError::UnsupportedFeatures(missing));
        }
        if self.clip_depth() > device.max_clip_depth
            || self.opacity_depth() > device.max_opacity_depth
        {
            return Err(GpuError::StackDepth);
        }
        let limits = device.limits;
        let [x, y] = limits.max_workgroup_size;
        if x < 8 || y < 8 || limits.max_invocations < 64 || limits.max_storage_buffers < 2 {
            return Err(GpuError::ComputeLimits);
        }
        if self
            .workgroups()
            .into_iter()
            .any(|n| n > limits.max_workgroups_per_dimension)
        {
            return Err(GpuError::DispatchLimit);
        }
        let largest = self.scene_bytes().max(self.output_bytes());
        if largest > limits.max_buffer_bytes {
            return Err(GpuError::BufferLimit);
        }
        if largest > limits.max_storage_binding_bytes {
            return Err(GpuError::BindingLimit);
        }
        if self.total_bytes() > policy.max_total_bytes {
            return Err(GpuError::BudgetExceeded);
        }
        Ok(Decision::Compatible {
            backend: device.backend,
            adapter: device.adapter,
        })
    }
}
