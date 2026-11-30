// `tig_palette_modify` entry point at 0x533EC0.
pub const PATCH_INJECTION_RVA: usize = 0x00133EC0;

// sub esp,8; push ebx; push ebp
pub const PATCH_INJECTION_BYTES: [u8; 5] = [0x83, 0xEC, 0x08, 0x53, 0x55];
// refer to patch.asm
pub const PATCH_SIZE: usize = 24;

// The lowest 64 KB of the Win32 address space is reserved.
pub const MIN_PALETTE_ADDRESS: u32 = 0x0001_0000;
