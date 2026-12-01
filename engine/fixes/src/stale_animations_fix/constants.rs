// `anim_recover_handles`, immediately after `sub_443F80` returns
pub const PATCH_INJECTION_RVA: usize = 0x0004DDE2;

// test eax,eax; je 44DE35; mov ecx,[esp+1C]
pub const PATCH_INJECTION_BYTES: [u8; 8] = [0x85, 0xC0, 0x74, 0x4F, 0x8B, 0x4C, 0x24, 0x1C];
// refer to patch.asm.
pub const PATCH_SIZE: usize = 43;

// `obj_field_int32_get`, used to read the recovered object's flags
pub const OBJ_FIELD_INT32_GET_RVA: usize = 0x0000_6CA0;

// `OBJ_F_FLAGS` field index and `OF_DESTROYED` bit
pub const OBJ_F_FLAGS: u8 = 0x13;
pub const OF_DESTROYED: u32 = 0x00000001;

// Original branches for failed recovery and successful recovery, respectively
pub const PATCH_ERROR_RVA: usize = 0x0004DE35;
pub const PATCH_RETURN_RVA: usize = 0x0004DDEA;
