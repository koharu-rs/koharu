use std::{
    ffi::{CStr, c_int},
    ptr::null_mut,
    sync::LazyLock,
};

use nvcuda_sys::{
    CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR, CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR,
    CU_DEVICE_ATTRIBUTE_INTEGRATED, CUDA_SUCCESS, CUdevice, CUdevice_attribute, CUresult, Cuda,
};

use super::{Candidate, Reason};
use crate::{Backend, Device};

// The bundled runtimes are built with CUDA 13.3 and run on any CUDA 13 driver,
// as long as each holds compiled code for compute capability 7.5 and newer: a
// driver older than the toolkit can't compile its PTX.
const MIN_VERSION: u32 = 13000;
const MIN_COMPUTE_CAPABILITY: u32 = 75;

/// The driver, started once, or none on a system without an NVIDIA GPU.
static DRIVER: LazyLock<Option<Cuda>> = LazyLock::new(|| {
    let cuda = unsafe { Cuda::load() }.ok()?;
    (unsafe { (cuda.cuInit)(0) } == CUDA_SUCCESS).then_some(cuda)
});

/// Every device the driver lists, whatever its driver and architecture.
pub(super) fn probe() -> Vec<Candidate> {
    candidates().unwrap_or_default()
}

fn candidates() -> Option<Vec<Candidate>> {
    let cuda = DRIVER.as_ref()?;
    let version = read(|version| unsafe { (cuda.cuDriverGetVersion)(version) })?;
    let version = u32::try_from(version).ok()?;
    let count = read(|count| unsafe { (cuda.cuDeviceGetCount)(count) })?;
    Some(
        (0..count)
            .filter_map(|index| candidate(cuda, version, index))
            .collect(),
    )
}

/// The device at `index`, with its total memory and `version`, the newest CUDA
/// the driver supports.
fn candidate(cuda: &Cuda, version: u32, index: c_int) -> Option<Candidate> {
    let device = read(|device| unsafe { (cuda.cuDeviceGet)(device, index) })?;
    let major = attribute(cuda, device, CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR)?;
    let minor = attribute(cuda, device, CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR)?;
    let compute_capability = major * 10 + minor;
    let integrated = attribute(cuda, device, CU_DEVICE_ATTRIBUTE_INTEGRATED);
    let memory = read(|bytes| unsafe { (cuda.cuDeviceTotalMem_v2)(bytes, device) });
    let name = format!("CUDA{index}");
    Some(Candidate {
        device: Device {
            description: description(cuda, device).unwrap_or_else(|| name.clone()),
            name,
            index: usize::try_from(index).ok()?,
            backend: Backend::Cuda { compute_capability },
            integrated: integrated.is_some_and(|value| value != 0),
        },
        memory: memory.unwrap_or(0) as u64,
        reason: reason(version, compute_capability),
    })
}

/// Why the bundled runtimes can't run models on a device, if they can't: they
/// hold no code for its `compute_capability`, which no driver update helps, or
/// `version`, the newest CUDA its driver supports, is older than they run on.
fn reason(version: u32, compute_capability: u32) -> Option<Reason> {
    if compute_capability < MIN_COMPUTE_CAPABILITY {
        Some(Reason::Architecture {
            compute_capability,
            required: MIN_COMPUTE_CAPABILITY,
        })
    } else if version < MIN_VERSION {
        Some(Reason::Driver {
            version,
            required: MIN_VERSION,
        })
    } else {
        None
    }
}

fn attribute(cuda: &Cuda, device: CUdevice, attribute: CUdevice_attribute) -> Option<u32> {
    let value = read(|value| unsafe { (cuda.cuDeviceGetAttribute)(value, attribute, device) })?;
    u32::try_from(value).ok()
}

fn description(cuda: &Cuda, device: CUdevice) -> Option<String> {
    let mut name = [0u8; 256];
    let result =
        unsafe { (cuda.cuDeviceGetName)(name.as_mut_ptr().cast(), name.len() as c_int, device) };
    if result != CUDA_SUCCESS {
        return None;
    }
    let name = CStr::from_bytes_until_nul(&name).ok()?;
    Some(name.to_string_lossy().into_owned())
}

/// What `call` writes, when the driver says it succeeded.
fn read<T: Default>(call: impl FnOnce(*mut T) -> CUresult) -> Option<T> {
    let mut value = T::default();
    (call(&mut value) == CUDA_SUCCESS).then_some(value)
}

/// Holds a reference to the primary context of the device at `index` for the
/// rest of the process.
///
/// libtorch destroys its cached cuFFT plans in a static destructor as its DLL
/// shuts down. A `torch_cuda.dll` built by the CUDA 13.3 toolkit has let the
/// context go by then, while the driver, loaded first by the probe, still runs
/// `cufftDestroy` for real and reads the context's freed memory: an access
/// violation as the process exits. libtorch and llama.cpp use this same context,
/// so this only creates it before their first use.
pub(crate) fn hold_primary_context(index: usize) {
    let Some(cuda) = DRIVER.as_ref() else {
        return;
    };
    let (mut device, mut context) = (0, null_mut());
    let mut result = unsafe { (cuda.cuDeviceGet)(&mut device, index as c_int) };
    if result == CUDA_SUCCESS {
        result = unsafe { (cuda.cuDevicePrimaryCtxRetain)(&mut context, device) };
    }
    if result != CUDA_SUCCESS {
        tracing::warn!(status = result, "couldn't hold the CUDA primary context");
    }
}
