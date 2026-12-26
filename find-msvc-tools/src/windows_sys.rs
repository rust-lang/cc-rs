use crate::windows_sys_bindings as win;

// Private API
pub(crate) use win::*;

// Suppress unused warnings for types that can't be excluded from the bindings
#[allow(unused)]
use win::{IID_IUnknown as _, IUnknown_Vtbl as _};

// windows-bindgen 0.101 only emits `FARPROC` for x86, x86_64, arm64ec and aarch64,
// which breaks 32-bit ARM Windows (`thumbv7a-*-windows-msvc`), so declare
// `GetProcAddress` by hand. `FARPROC` returns a pointer-sized integer everywhere.
crate::windows_link::link!("kernel32.dll" "system" fn GetProcAddress(hmodule: HMODULE, lpprocname: PCSTR) -> Option<unsafe extern "system" fn() -> isize>);

// Public only for cc-rs
pub const FILE_ATTRIBUTE_TEMPORARY: u32 = win::FILE_ATTRIBUTE_TEMPORARY as u32;
pub const INFINITE: u32 = win::INFINITE;
pub const MAXIMUM_WAIT_OBJECTS: usize = win::MAXIMUM_WAIT_OBJECTS as usize;
pub const SYNCHRONIZE: u32 = win::SYNCHRONIZE as u32;
pub const WAIT_FAILED: u32 = win::WAIT_FAILED;
pub const WAIT_OBJECT_0: u32 = win::WAIT_OBJECT_0 as u32;
pub use win::{OpenSemaphoreA, PeekNamedPipe, WaitForMultipleObjects};
