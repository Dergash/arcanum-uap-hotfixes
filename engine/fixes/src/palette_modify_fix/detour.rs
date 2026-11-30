use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_EXECUTE_READWRITE};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::relative_displacement;

use super::constants::PATCH_INJECTION_BYTES;

const JMP: u8 = 0xE9;

/// Replaces
/// ```
///     sub esp,8
///     push ebx
///     push ebp
/// ```
/// at `injection_address` with a
/// ```
///     jmp patch_address
/// ```
/// to run the source palette guard patch
///
/// It first prepares the detour byte sequence, then:
/// - changes memory page protection to `PAGE_EXECUTE_READWRITE`
/// - writes the detour into game memory
/// - restores original page protection
/// - flushes CPU instruction cache
pub fn detour(injection_address: usize, patch_address: usize) -> Result<(), &'static str> {
    let injection_pointer = injection_address as *mut u8;
    let mut detour = [0x90; PATCH_INJECTION_BYTES.len()];
    detour[0] = JMP;
    let detour_displacement = relative_displacement(injection_address + 5, patch_address)
        .ok_or("palette patch branch is out of range")?;
    detour[1..5].copy_from_slice(&detour_displacement.to_le_bytes());

    let mut previous_protection = 0;
    let changed = unsafe {
        VirtualProtect(
            injection_pointer.cast::<c_void>(),
            detour.len(),
            PAGE_EXECUTE_READWRITE,
            &mut previous_protection,
        )
    };
    if changed == 0 {
        return Err("VirtualProtect failed at the palette patch site");
    }

    unsafe {
        std::ptr::copy_nonoverlapping(detour.as_ptr(), injection_pointer, detour.len());
    }

    let mut ignored_protection = 0;
    let restored = unsafe {
        VirtualProtect(
            injection_pointer.cast::<c_void>(),
            detour.len(),
            previous_protection,
            &mut ignored_protection,
        )
    };
    if restored == 0 {
        return Err("unable to restore palette patch-site memory protection");
    }

    let flushed = unsafe {
        FlushInstructionCache(
            GetCurrentProcess(),
            injection_pointer.cast::<c_void>(),
            detour.len(),
        )
    };
    if flushed == 0 {
        return Err("FlushInstructionCache failed at the palette patch site");
    }

    Ok(())
}
