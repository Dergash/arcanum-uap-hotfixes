use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

mod constants;
mod detour;
mod patch;

use crate::runtime::Runtime;
use constants::{PATCH_INJECTION_BYTES, PATCH_INJECTION_RVA, PATCH_SIZE};

/// Rejects destroyed animation handles after recovery in `anim_recover_handles`
///
/// It obtains the in-game address for the injection point, and then:
/// - verifies that the injection point is correct (the game executable is compatible)
/// - allocates memory for the patch code sequence
/// - prepares and copies the patch code into allocated memory
/// - flushes the CPU instruction cache
/// - injects a detour in game memory to run the patch
pub fn install(runtime: &Runtime) -> Result<(), &'static str> {
    let injection_address = runtime.game_address(PATCH_INJECTION_RVA);
    let injection_pointer = injection_address as *const u8;
    let actual =
        unsafe { std::slice::from_raw_parts(injection_pointer, PATCH_INJECTION_BYTES.len()) };
    if actual != PATCH_INJECTION_BYTES {
        return Err("unexpected game bytes at the stale-animation patch site");
    }

    let patch = unsafe {
        VirtualAlloc(
            std::ptr::null(),
            PATCH_SIZE,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    };
    if patch.is_null() {
        return Err("VirtualAlloc failed for the stale-animation patch");
    }

    let patch_code = match patch::prepare_patch_code(patch as usize, runtime) {
        Ok(code) => code,
        Err(error) => {
            if unsafe { VirtualFree(patch, 0, MEM_RELEASE) } == 0 {
                return Err("VirtualFree failed after stale-animation patch preparation failed");
            }
            return Err(error);
        }
    };

    unsafe {
        std::ptr::copy_nonoverlapping(patch_code.as_ptr(), patch.cast::<u8>(), patch_code.len());
    }

    let flushed = unsafe {
        FlushInstructionCache(
            GetCurrentProcess(),
            patch.cast::<c_void>(),
            patch_code.len(),
        )
    };
    if flushed == 0 {
        if unsafe { VirtualFree(patch, 0, MEM_RELEASE) } == 0 {
            return Err("VirtualFree failed after stale-animation patch cache flush failed");
        }
        return Err("FlushInstructionCache failed for the stale-animation patch");
    }

    detour::detour(injection_address, patch as usize)
}
