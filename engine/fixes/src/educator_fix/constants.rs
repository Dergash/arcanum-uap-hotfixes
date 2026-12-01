pub const JLE_SHORT: u8 = 0x7E;
pub const JL_SHORT: u8 = 0x7C;
pub const INC_ESI: u8 = 0x46;
pub const NOP: u8 = 0x90;
pub const JGE_SHORT: u8 = 0x7D;
pub const JE_SHORT: u8 = 0x74;

// Signature for the basic-skill branch in `background.c#background_educate_followers`
// with the UAP Educator patch installed, confirming this fix is needed.
pub const BASIC_SKILL_RVA: usize = 0x000C29AE;
pub const BASIC_SKILL_BYTES: [u8; 5] = [0x83, 0xFD, 0x01, JL_SHORT, 0x40];

// Tech-skill instruction RVAs and original/replacement opcodes; see patch.asm.
pub const TECH_SKILL_THRESHOLD_BRANCH_RVA: usize = 0x000C2A0F;
pub const TECH_SKILL_THRESHOLD_BRANCH_ORIGINAL: u8 = JLE_SHORT;
pub const TECH_SKILL_THRESHOLD_BRANCH_PATCHED: u8 = JL_SHORT;

pub const TECH_SKILL_RANK_INCREMENT_RVA: usize = 0x000C2A2B;
pub const TECH_SKILL_RANK_INCREMENT_ORIGINAL: u8 = INC_ESI;
pub const TECH_SKILL_RANK_INCREMENT_PATCHED: u8 = NOP;

pub const TECH_SKILL_RANK_EXIT_BRANCH_RVA: usize = 0x000C2A2E;
pub const TECH_SKILL_RANK_EXIT_BRANCH_ORIGINAL: u8 = JGE_SHORT;
pub const TECH_SKILL_RANK_EXIT_BRANCH_PATCHED: u8 = JE_SHORT;

pub const TECH_SKILL_RANK_LOOP_BRANCH_RVA: usize = 0x000C2A44;
pub const TECH_SKILL_RANK_LOOP_BRANCH_ORIGINAL: u8 = JL_SHORT;
pub const TECH_SKILL_RANK_LOOP_BRANCH_PATCHED: u8 = JE_SHORT;

// Memory range from the first changed instruction through the last changed opcode.
pub const TECH_SKILL_PATCH_LENGTH: usize = 0x36;
