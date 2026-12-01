use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::relative_displacement;

use super::constants::PATCH_INJECTION_BYTES;

const JMP: u8 = 0xE9;
const NOP: u8 = 0x90;

/// Replaces
/// ```
///     test eax,eax
///     je arcanum.44DE35
///     mov ecx,dword ptr ss:[esp+1C]
/// ```
/// at `injection_address` with a
/// ```
///     jmp patch_address
///     nop
///     nop
///     nop
/// ```
/// to run the stale-animation handle recovery patch
///
/// It first prepares the detour byte sequence, then:
/// - changes memory page protection to `PAGE_EXECUTE_READWRITE`
/// - writes the detour into game memory
/// - restores original page protection
/// - flushes CPU instruction cache
pub fn detour(injection_address: usize, patch_address: usize) -> Result<(), &'static str> {
    let injection_pointer = injection_address as *mut u8;
    let mut detour = [NOP; PATCH_INJECTION_BYTES.len()];
    detour[0] = JMP;
    let displacement = relative_displacement(injection_address + 5, patch_address)
        .ok_or("stale-animation patch branch is out of range")?;
    detour[1..5].copy_from_slice(&displacement.to_le_bytes());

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
        return Err("VirtualProtect failed at the stale-animation patch site");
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
        return Err("unable to restore stale-animation patch-site memory protection");
    }

    let flushed = unsafe {
        FlushInstructionCache(
            GetCurrentProcess(),
            injection_pointer.cast::<c_void>(),
            detour.len(),
        )
    };
    if flushed == 0 {
        return Err("FlushInstructionCache failed at the stale-animation patch site");
    }

    Ok(())
}
