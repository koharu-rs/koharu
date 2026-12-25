//! AMD discovery through the Windows OpenCL ICD.

use std::{ffi::c_void, ptr::null_mut};

use libloading::{
    Library,
    os::windows::{self, LOAD_LIBRARY_SEARCH_SYSTEM32},
};
use opencl_sys::{
    CL_DEVICE_NAME, CL_DEVICE_TYPE_GPU, CL_SUCCESS,
    cl_function_types::{clGetDeviceIDs_t, clGetDeviceInfo_t, clGetPlatformIDs_t},
    cl_int, cl_uint,
};

use super::Target;
use crate::{Backend, Device};

const MAX_OBJECTS: cl_uint = 1024;
const MAX_INFO_SIZE: usize = 64 * 1024;

pub(in crate::hardware) fn probe() -> Vec<Device> {
    names()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| Some((name.parse::<Target>().ok()?, name)))
        .enumerate()
        .map(|(index, (target, name))| Device {
            name: format!("ROCm{index}"),
            index,
            description: name,
            backend: Backend::Rocm {
                target: target.into(),
            },
            integrated: target.integrated(),
        })
        .collect()
}

/// The name of every GPU OpenCL lists, in its order, or none without OpenCL.
fn names() -> Option<Vec<String>> {
    // A bare DLL name could select an application-local loader instead of the
    // system ICD loader.
    let library: Library =
        unsafe { windows::Library::load_with_flags("OpenCL.dll", LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .ok()?
            .into();
    let platform_ids = unsafe { library.get::<clGetPlatformIDs_t>(c"clGetPlatformIDs") }
        .ok()?
        .lift_option()?;
    let device_ids = unsafe { library.get::<clGetDeviceIDs_t>(c"clGetDeviceIDs") }
        .ok()?
        .lift_option()?;
    let device_info = unsafe { library.get::<clGetDeviceInfo_t>(c"clGetDeviceInfo") }
        .ok()?
        .lift_option()?;

    let mut names = Vec::new();
    for platform in ids(|capacity, values, count| unsafe { platform_ids(capacity, values, count) })
    {
        for device in ids(|capacity, values, count| unsafe {
            device_ids(platform, CL_DEVICE_TYPE_GPU, capacity, values, count)
        }) {
            names.extend(text(|size, value, written| unsafe {
                device_info(device, CL_DEVICE_NAME, size, value, written)
            }));
        }
    }
    Some(names)
}

/// The objects `query` lists: OpenCL's platforms, or a platform's devices.
fn ids(
    mut query: impl FnMut(cl_uint, *mut *mut c_void, *mut cl_uint) -> cl_int,
) -> Vec<*mut c_void> {
    let mut count = 0;
    if query(0, null_mut(), &mut count) != CL_SUCCESS || count == 0 || count > MAX_OBJECTS {
        return Vec::new();
    }

    let mut values = vec![null_mut(); count as usize];
    let mut reported = 0;
    if query(count, values.as_mut_ptr(), &mut reported) != CL_SUCCESS {
        return Vec::new();
    }
    values.truncate(reported.min(count) as usize);
    values.retain(|value| !value.is_null());
    values
}

/// The text `query` gives, up to its NUL.
fn text(mut query: impl FnMut(usize, *mut c_void, *mut usize) -> cl_int) -> Option<String> {
    let mut size = 0;
    if query(0, null_mut(), &mut size) != CL_SUCCESS || size > MAX_INFO_SIZE {
        return None;
    }

    let mut bytes = vec![0; size];
    let mut written = 0;
    if query(size, bytes.as_mut_ptr().cast(), &mut written) != CL_SUCCESS {
        return None;
    }
    bytes.truncate(written);
    let text = bytes.split(|&byte| byte == 0).next()?;
    Some(std::str::from_utf8(text).ok()?.trim().to_owned())
}
