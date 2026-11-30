use crate::relative_displacement;

use super::constants::{MIN_PALETTE_ADDRESS, PATCH_INJECTION_BYTES, PATCH_SIZE};

const JMP: u8 = 0xE9;
const JB_SHORT: u8 = 0x72;
const RET: u8 = 0xC3;

/// Prepares the patch to fix a rare crash caused by an uninitialized source palette in `tig_palette_modify`.
///
/// The patch is:
/// - return immediately if `src_palette` at `modify_info+8` is below the lowest valid Win32 address
/// - otherwise replay the original function prologue instructions overwritten by the detour and resume
///   the original function flow
pub fn prepare_patch_code(
    patch_address: usize,
    injection_address: usize,
) -> Result<Vec<u8>, &'static str> {
    let mut patch_code = Vec::with_capacity(PATCH_SIZE);

    // At function entry, the sole argument is the modify-info pointer at [ESP+4].
    patch_code.extend_from_slice(&[0x8B, 0x44, 0x24, 0x04]);

    // Return if src_palette at modify_info+8 is below the lowest valid Win32 address.
    patch_code.extend_from_slice(&[0x81, 0x78, 0x08]);
    patch_code.extend_from_slice(&MIN_PALETTE_ADDRESS.to_le_bytes());
    let src_guard_branch = append_short_branch(&mut patch_code);

    // A valid source pointer continues through the original function prologue.
    patch_code.extend_from_slice(&PATCH_INJECTION_BYTES);
    patch_code.push(JMP);
    let return_instruction_end = patch_address + patch_code.len() + 4;
    let return_displacement = relative_displacement(
        return_instruction_end,
        injection_address + PATCH_INJECTION_BYTES.len(),
    )
    .ok_or("palette patch return branch is out of range")?;
    patch_code.extend_from_slice(&return_displacement.to_le_bytes());

    let return_offset = patch_code.len();
    patch_code.push(RET);
    patch_short_branch(&mut patch_code, src_guard_branch, return_offset)?;

    debug_assert_eq!(patch_code.len(), PATCH_SIZE);
    Ok(patch_code)
}

fn append_short_branch(patch_code: &mut Vec<u8>) -> usize {
    patch_code.push(JB_SHORT);
    let displacement_offset = patch_code.len();
    patch_code.push(0);
    displacement_offset
}

fn patch_short_branch(
    patch_code: &mut [u8],
    displacement_offset: usize,
    target_offset: usize,
) -> Result<(), &'static str> {
    let branch_end = displacement_offset + 1;
    let displacement = target_offset
        .checked_sub(branch_end)
        .and_then(|offset| i8::try_from(offset).ok())
        .ok_or("palette guard branch is out of range")?;
    patch_code[displacement_offset] = displacement as u8;
    Ok(())
}
