use crate::{relative_displacement, runtime::Runtime};

use super::constants::{
    OBJ_F_FLAGS, OBJ_FIELD_INT32_GET_RVA, OF_DESTROYED, PATCH_ERROR_RVA, PATCH_RETURN_RVA,
    PATCH_SIZE,
};

const CALL: u8 = 0xE8;
const JMP: u8 = 0xE9;
const JZ_SHORT: u8 = 0x74;
const JNZ_SHORT: u8 = 0x75;

/// Prepares the patch to reject recovered animation handles that refer to destroyed objects.
/// 
/// In vanilla game destroying an object fails to clear all the associated animation handles, through such
/// handles sector where destroyed object was is retained in sector cache, causing slowdown as sector cache
/// is constantly repopulated by competing sectors necessary for the viewport and unnecessary sectors retained
/// through stale animation handles
/// 
/// Additional `OF_DESTROYED` check is added to existing check for invalid handles to log such handles and clear them 
///
/// The patch is:
/// - follow the original error path if handle recovery fails or the recovered object is destroyed
/// - otherwise replay the original instruction overwritten by the detour and resume successful recovery
pub fn prepare_patch_code(
    patch_address: usize,
    runtime: &Runtime,
) -> Result<Vec<u8>, &'static str> {
    let mut patch_code = Vec::with_capacity(PATCH_SIZE);

    // Keep the original failed-recovery path, and inspect flags only after recovery succeeds.
    patch_code.extend_from_slice(&[0x85, 0xC0, JZ_SHORT]);
    let recovery_failed_branch = patch_code.len();
    patch_code.push(0);

    // obj_field_int32_get(obj, OBJ_F_FLAGS), with the original 64-bit handle locals.
    patch_code.extend_from_slice(&[0x6A, OBJ_F_FLAGS]);
    patch_code.extend_from_slice(&[0xFF, 0x74, 0x24, 0x24]);
    patch_code.extend_from_slice(&[0xFF, 0x74, 0x24, 0x24]);
    patch_code.push(CALL);
    let flags_call_displacement = relative_displacement(
        patch_address + patch_code.len() + 4,
        runtime.game_address(OBJ_FIELD_INT32_GET_RVA),
    )
    .ok_or("stale-animation flags call is out of range")?;
    patch_code.extend_from_slice(&flags_call_displacement.to_le_bytes());
    patch_code.extend_from_slice(&[0x83, 0xC4, 0x0C]);
    patch_code.push(0xA9);
    patch_code.extend_from_slice(&OF_DESTROYED.to_le_bytes());
    patch_code.extend_from_slice(&[JNZ_SHORT]);
    let destroyed_object_branch = patch_code.len();
    patch_code.push(0);

    // Continue with the original successful-recovery flow.
    patch_code.extend_from_slice(&[0x8B, 0x4C, 0x24, 0x1C]);
    patch_code.push(JMP);
    let return_displacement = relative_displacement(
        patch_address + patch_code.len() + 4,
        runtime.game_address(PATCH_RETURN_RVA),
    )
    .ok_or("stale-animation patch return branch is out of range")?;
    patch_code.extend_from_slice(&return_displacement.to_le_bytes());

    let error_branch_offset = patch_code.len();
    for branch_offset in [recovery_failed_branch, destroyed_object_branch] {
        let displacement = error_branch_offset
            .checked_sub(branch_offset + 1)
            .and_then(|offset| u8::try_from(offset).ok())
            .ok_or("stale-animation error branch is out of range")?;
        patch_code[branch_offset] = displacement;
    }

    patch_code.push(JMP);
    let error_displacement = relative_displacement(
        patch_address + patch_code.len() + 4,
        runtime.game_address(PATCH_ERROR_RVA),
    )
    .ok_or("stale-animation error branch is out of range")?;
    patch_code.extend_from_slice(&error_displacement.to_le_bytes());

    debug_assert_eq!(patch_code.len(), PATCH_SIZE);
    Ok(patch_code)
}
