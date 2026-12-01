use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_EXECUTE_READWRITE};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

mod constants;
mod is_fix_needed;

use constants::{
    TECH_SKILL_PATCH_LENGTH, TECH_SKILL_RANK_EXIT_BRANCH_PATCHED, TECH_SKILL_RANK_EXIT_BRANCH_RVA,
    TECH_SKILL_RANK_INCREMENT_PATCHED, TECH_SKILL_RANK_INCREMENT_RVA,
    TECH_SKILL_RANK_LOOP_BRANCH_PATCHED, TECH_SKILL_RANK_LOOP_BRANCH_RVA,
    TECH_SKILL_THRESHOLD_BRANCH_PATCHED, TECH_SKILL_THRESHOLD_BRANCH_RVA,
};

/// Applies the fix for UAP 2.0.2 Educator patch not allowing followers' tech skills to reach Master
///
/// UAP 2.0.2 Educator patch changes the basic-skill branch for Educator, but leaves the tech-skill branch unchanged,
/// which results in tech-skills to erroneously cap at Expert
///
/// The fix checks if UAP Educator patch installed, then:
/// - makes the tech-skill instruction range writable and applies the four byte changes in place
/// - restores the range's original memory protection
/// - flushes the CPU instruction cache
///
/// See https://github.com/alexbatalov/arcanum-ce/blob/a7ff41b300ef712f0e7d088183a3d08957110cdd/src/game/background.c
pub fn install(runtime: &crate::runtime::Runtime) -> Result<(), &'static str> {
    if !is_fix_needed::is_fix_needed(runtime) {
        return Err("Educator fix skipped: UAP 2.0.2 Educator patch not found, fix not needed");
    }

    let patch_address = runtime.game_address(TECH_SKILL_THRESHOLD_BRANCH_RVA);

    let mut previous_protection = 0;
    let protection_changed = unsafe {
        VirtualProtect(
            patch_address as *mut c_void,
            TECH_SKILL_PATCH_LENGTH,
            PAGE_EXECUTE_READWRITE,
            &mut previous_protection,
        )
    };
    if protection_changed == 0 {
        return Err("VirtualProtect failed at the Educator tech-skill patch range");
    }

    unsafe {
        (patch_address as *mut u8).write(TECH_SKILL_THRESHOLD_BRANCH_PATCHED);
        (runtime.game_address(TECH_SKILL_RANK_INCREMENT_RVA) as *mut u8)
            .write(TECH_SKILL_RANK_INCREMENT_PATCHED);
        (runtime.game_address(TECH_SKILL_RANK_EXIT_BRANCH_RVA) as *mut u8)
            .write(TECH_SKILL_RANK_EXIT_BRANCH_PATCHED);
        (runtime.game_address(TECH_SKILL_RANK_LOOP_BRANCH_RVA) as *mut u8)
            .write(TECH_SKILL_RANK_LOOP_BRANCH_PATCHED);
    }

    let mut ignored_protection = 0;
    let protection_restored = unsafe {
        VirtualProtect(
            patch_address as *mut c_void,
            TECH_SKILL_PATCH_LENGTH,
            previous_protection,
            &mut ignored_protection,
        )
    };
    if protection_restored == 0 {
        return Err("unable to restore Educator tech-skill patch-range memory protection");
    }

    let cache_flushed = unsafe {
        FlushInstructionCache(
            GetCurrentProcess(),
            patch_address as *const c_void,
            TECH_SKILL_PATCH_LENGTH,
        )
    };
    if cache_flushed == 0 {
        return Err("FlushInstructionCache failed for the Educator tech-skill patch range");
    }

    Ok(())
}
