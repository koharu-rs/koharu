#[cfg(any(target_os = "linux", target_os = "windows"))]
mod cuda;
#[cfg(all(
    target_arch = "x86_64",
    any(target_os = "linux", target_os = "windows")
))]
mod hip;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod metal;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod vulkan;

use std::{cmp::Reverse, sync::LazyLock};

use serde::Serialize;

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) use cuda::hold_primary_context;

use crate::{Backend, Device, Memory};

// The bundled CUDA 13.3 runtimes support compute capability 7.5 and newer.
const MIN_CUDA_VERSION: u32 = 13030;
const MIN_COMPUTE_CAPABILITY: u32 = 75;

/// A GPU a probe found, and what the runtime makes of it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, specta::Type)]
pub struct Gpu {
    /// The device as its probe found it, or as the runtime's packages see it
    /// once the runtime started on it.
    pub device: Device,
    pub status: Status,
}

/// What the runtime makes of a GPU.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Status {
    /// The runtime started on it, and every model runs on it; it has
    /// `memory` now.
    Running { memory: Memory },
    /// The runtime couldn't start on it, for `error` and its causes.
    Failed { error: String },
    /// The bundled runtimes can run models on it, but the runtime takes a
    /// better GPU.
    Usable,
    /// The bundled runtimes can't run models on it.
    Unusable { reason: Reason },
}

/// Why the bundled runtimes can't run models on a GPU.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Reason {
    /// Its driver supports an older CUDA than the runtimes were built with,
    /// as `cuDriverGetVersion` counts versions: 13010 for 13.1.
    Driver { version: u32, required: u32 },
    /// Its compute capability is older than the runtimes build kernels for,
    /// such as 61 for 6.1.
    Architecture {
        compute_capability: u32,
        required: u32,
    },
}

/// A GPU a probe found, which the bundled runtimes may or may not run models
/// on.
struct Candidate {
    device: Device,
    /// Its total memory where the probe reads it, which ranks it.
    memory: u64,
    /// The newest CUDA its driver supports, such as 13030 for 13.3, when the
    /// CUDA driver lists it.
    cuda: Option<u32>,
}

impl From<Device> for Candidate {
    /// A GPU whose probe reads only the device.
    fn from(device: Device) -> Self {
        Self {
            device,
            memory: 0,
            cuda: None,
        }
    }
}

/// Every GPU the probes found, best first, those the bundled runtimes can't
/// run models on last. Probed once: the runtime starts on one GPU for the
/// life of the process.
pub(crate) fn gpus() -> &'static [Gpu] {
    static GPUS: LazyLock<Vec<Gpu>> = LazyLock::new(|| {
        let mut candidates = probe();
        candidates.sort_by_key(rank);
        candidates.into_iter().map(judge).collect()
    });
    &GPUS
}

/// The GPU the runtime starts on: the first, when the bundled runtimes can
/// run models on it.
pub(crate) fn best() -> Option<&'static Gpu> {
    gpus().first().filter(|gpu| gpu.status == Status::Usable)
}

/// Every GPU each probe finds.
fn probe() -> Vec<Candidate> {
    let mut candidates = Vec::new();
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    candidates.push(Candidate::from(metal::probe()));
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        candidates.extend(cuda::probe());
        #[cfg(target_arch = "x86_64")]
        candidates.extend(hip::probe().into_iter().map(Candidate::from));
        candidates.extend(vulkan::probe().map(Candidate::from));
    }
    candidates
}

/// The GPU `candidate` is, usable or not.
fn judge(candidate: Candidate) -> Gpu {
    let status = match reason(&candidate) {
        Some(reason) => {
            tracing::warn!(
                gpu = %candidate.device.description,
                ?reason,
                "can't run models on this GPU"
            );
            Status::Unusable { reason }
        }
        None => Status::Usable,
    };
    Gpu {
        device: candidate.device,
        status,
    }
}

/// Why the bundled runtimes can't run models on `candidate`, if they can't:
/// a driver that supports an older CUDA than they were built with, or a CUDA
/// architecture they build no kernels for.
fn reason(candidate: &Candidate) -> Option<Reason> {
    if let Some(version) = candidate.cuda.filter(|&version| version < MIN_CUDA_VERSION) {
        return Some(Reason::Driver {
            version,
            required: MIN_CUDA_VERSION,
        });
    }
    match candidate.device.backend {
        Backend::Cuda { compute_capability } if compute_capability < MIN_COMPUTE_CAPABILITY => {
            Some(Reason::Architecture {
                compute_capability,
                required: MIN_COMPUTE_CAPABILITY,
            })
        }
        _ => None,
    }
}

/// Where `candidate` ranks, lowest first: Metal or a discrete NVIDIA GPU, a
/// discrete AMD GPU, integrated GPUs, then Vulkan, and after them all the GPUs
/// the bundled runtimes can't use. Within a rank, more memory and then a newer
/// CUDA architecture come first.
fn rank(candidate: &Candidate) -> (bool, u8, Reverse<u64>, Reverse<u32>, usize) {
    let device = &candidate.device;
    let (rank, compute_capability) = match (device.backend, device.integrated) {
        (Backend::Metal, _) => (0, 0),
        (Backend::Cuda { compute_capability }, false) => (0, compute_capability),
        (Backend::Rocm { .. }, false) => (1, 0),
        (Backend::Cuda { compute_capability }, true) => (2, compute_capability),
        (Backend::Rocm { .. }, true) => (3, 0),
        (Backend::Vulkan | Backend::Cpu, _) => (4, 0),
    };
    (
        reason(candidate).is_some(),
        rank,
        Reverse(candidate.memory),
        Reverse(compute_capability),
        device.index,
    )
}
