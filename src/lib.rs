#![no_std]

extern crate alloc;

#[cfg(not(test))]
extern crate wdk_panic;

#[cfg(not(test))]
use wdk_alloc::WdkAllocator;

#[cfg(not(test))]
#[global_allocator]
static GLOBAL_ALLOCATOR: WdkAllocator = WdkAllocator;

#[unsafe(export_name = "DriverEntry")]
pub unsafe extern "system" fn driver_entry(
    _driver_object: *mut wdk_sys::DRIVER_OBJECT,
    _registry_path: *const wdk_sys::UNICODE_STRING,
) -> wdk_sys::NtStatus {
    let string=alloc::ffi::CString::new("Hello, world!").unwrap();

    unsafe{
        wdk_sys::DbgPrint(c"%s".as_ptr().cast(), string.as_ptr());
    }

    
    
}
