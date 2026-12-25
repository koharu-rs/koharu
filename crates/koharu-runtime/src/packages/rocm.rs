//! AMD's ROCm libraries, from TheRock's wheels.

use std::{
    ffi::CStr,
    path::{Path, PathBuf},
};

use amdhip64_sys::{Hip, hipDeviceProp_tR0600, hipSuccess};
use anyhow::{Context as _, Result};
use futures::future::BoxFuture;

use super::{Host, Package, extract, preload};
use crate::{Backend, Device, store};

pub(super) struct Rocm {
    /// The AMD GPU's LLVM target, whose kernels it downloads.
    pub(super) target: &'static str,
}

const VERSION: &str = "10.2.0";
const INDEX: &str = "https://stable.repo.amd.com/rocm/core/whl-next";

/// The libraries the others need, in load order.
#[cfg(windows)]
const LOAD: &[&str] = &[
    "_rocm_sdk_core/bin/amd_comgr.dll",
    "_rocm_sdk_core/bin/rocm_kpack.dll",
    "_rocm_sdk_core/bin/rocm-openblas.dll",
    "_rocm_sdk_core/bin/amdhip64_7.dll",
    "_rocm_sdk_core/bin/hiprtc-builtins0717.dll",
    "_rocm_sdk_core/bin/hiprtc0717.dll",
    "_rocm_sdk_libraries/bin/rocrand.dll",
    "_rocm_sdk_libraries/bin/hiprand.dll",
    "_rocm_sdk_libraries/bin/origami.dll",
    "_rocm_sdk_libraries/bin/libtensilelite-host.dll",
    "_rocm_sdk_libraries/bin/libhipblaslt.dll",
    "_rocm_sdk_libraries/bin/rocblas.dll",
    "_rocm_sdk_libraries/bin/hipblas.dll",
    "_rocm_sdk_libraries/bin/rocfft.dll",
    "_rocm_sdk_libraries/bin/hipfft.dll",
    "_rocm_sdk_libraries/bin/rocsolver.dll",
    "_rocm_sdk_libraries/bin/hipsolver.dll",
    "_rocm_sdk_libraries/bin/rocsparse.dll",
    "_rocm_sdk_libraries/bin/hipsparse.dll",
    "_rocm_sdk_libraries/bin/MIOpen.dll",
];

#[cfg(not(windows))]
const LOAD: &[&str] = &[
    "_rocm_sdk_core/lib/librocprofiler-register.so.0",
    "_rocm_sdk_core/lib/libamd_comgr.so.3",
    "_rocm_sdk_core/lib/libhsa-runtime64.so.1",
    "_rocm_sdk_core/lib/libamdhip64.so.7",
    "_rocm_sdk_core/lib/librocprofiler-sdk.so.1",
    "_rocm_sdk_core/lib/librocprofiler-sdk-roctx.so.1",
    "_rocm_sdk_core/lib/libroctracer64.so.4",
    "_rocm_sdk_core/lib/libroctx64.so.4",
    "_rocm_sdk_core/lib/libhiprtc-builtins.so.7",
    "_rocm_sdk_core/lib/libhiprtc.so.7",
    "_rocm_sdk_core/lib/rocm_sysdeps/lib/librocm_sysdeps_liblzma.so.5",
    "_rocm_sdk_core/lib/host-math/lib/librocm-openblas.so.0",
    "_rocm_sdk_libraries/lib/librocroller.so.1",
    "_rocm_sdk_libraries/lib/liborigami.so.1",
    "_rocm_sdk_libraries/lib/libtensilelite-host.so.1",
    "_rocm_sdk_libraries/lib/libhipblaslt.so.1",
    "_rocm_sdk_libraries/lib/librocblas.so.5",
    "_rocm_sdk_libraries/lib/libhipblas.so.3",
    "_rocm_sdk_libraries/lib/librocfft.so.0",
    "_rocm_sdk_libraries/lib/libhipfft.so.0",
    "_rocm_sdk_libraries/lib/librocrand.so.1",
    "_rocm_sdk_libraries/lib/libhiprand.so.1",
    "_rocm_sdk_libraries/lib/librocsolver.so.0",
    "_rocm_sdk_libraries/lib/libhipsolver.so.1",
    "_rocm_sdk_libraries/lib/librocsparse.so.1",
    "_rocm_sdk_libraries/lib/libhipsparse.so.4",
    "_rocm_sdk_libraries/lib/libhipsparselt.so.0",
    "_rocm_sdk_libraries/lib/libMIOpen.so.1",
    "_rocm_sdk_libraries/lib/libhipdnn_backend.so",
    "_rocm_sdk_libraries/lib/librccl.so.1",
];

#[cfg(windows)]
const HIP: &str = "_rocm_sdk_core/bin/amdhip64_7.dll";
#[cfg(not(windows))]
const HIP: &str = "_rocm_sdk_core/lib/libamdhip64.so.7";

impl Rocm {
    fn folder(&self) -> PathBuf {
        version().join(self.target)
    }
}

fn version() -> PathBuf {
    store::root().join("rocm").join(VERSION)
}

impl Package for Rocm {
    /// Downloads ROCm with the target's kernels. Libraries come with their data
    /// files, such as rocBLAS's kernels, so each wheel's tree is kept whole.
    fn download(&self, host: Host, _: Backend) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            let target = self.target;
            let platform = match host {
                Host::WindowsX64 => "win_amd64",
                Host::LinuxX64 => "linux_x86_64",
                _ => anyhow::bail!("ROCm wheels exist only for Windows and Linux on x86-64"),
            };
            store::put(
                &version(),
                self.folder(),
                |folder| LOAD.iter().all(|library| folder.join(library).is_file()),
                move |stage| async move {
                    let wheel = |project: &str, name: &str| {
                        format!("{INDEX}/{project}/{name}-{VERSION}-py3-none-{platform}.whl")
                    };
                    extract(
                        &wheel("rocm-sdk-core", "rocm_sdk_core"),
                        &stage,
                        &["_rocm_sdk_core/**/*"],
                    )
                    .await?;
                    extract(
                        &wheel("rocm-sdk-libraries", "rocm_sdk_libraries"),
                        &stage,
                        &["_rocm_sdk_libraries/**/*"],
                    )
                    .await?;
                    extract(
                        &wheel(
                            &format!("rocm-sdk-device-{target}"),
                            &format!("rocm_sdk_device_{target}"),
                        ),
                        &stage,
                        &["_rocm_sdk_libraries/**/*"],
                    )
                    .await?;
                    Ok(stage)
                },
            )
            .await?;
            Ok(())
        })
    }

    /// Loads ROCm and readdresses `gpu` by its index among the GPUs HIP lists,
    /// which can differ from the order the system probe saw.
    fn load(&self, _: Host, gpu: &mut Device) -> Result<()> {
        let folder = self.folder();
        for library in LOAD {
            preload(&folder.join(library), true)?;
        }
        gpu.index = index(&folder, self.target)?;
        gpu.name = format!("ROCm{}", gpu.index);
        Ok(())
    }

    fn versions(&self) -> Vec<PathBuf> {
        vec![version()]
    }
}

/// The index of the GPU with `expected` as its target among those HIP lists.
fn index(folder: &Path, expected: &str) -> Result<usize> {
    // HIP is already loaded, so this opens the same image.
    let hip = unsafe { Hip::new(folder.join(HIP)) }?;
    let mut count = 0;
    let status = unsafe { hip.hipGetDeviceCount(&mut count) };
    anyhow::ensure!(
        status == hipSuccess && (0..=128).contains(&count),
        "HIP reported status {status} and {count} devices"
    );

    (0..count)
        .find(|&index| target(&hip, index).as_deref() == Some(expected))
        .map(|index| index as usize)
        .with_context(|| format!("HIP lists no {expected}"))
}

/// The target of the GPU at `index`, such as `gfx1100`, without the features
/// HIP lists after it, as in `gfx1100:sramecc-:xnack-`.
fn target(hip: &Hip, index: i32) -> Option<String> {
    let mut properties = hipDeviceProp_tR0600::default();
    if unsafe { hip.hipGetDevicePropertiesR0600(&mut properties, index) } != hipSuccess {
        return None;
    }
    let architecture = unsafe { CStr::from_ptr(properties.gcnArchName.as_ptr()) };
    let target = architecture.to_str().ok()?.split(':').next()?;
    Some(target.to_owned())
}
