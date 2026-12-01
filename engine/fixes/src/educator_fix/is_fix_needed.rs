use crate::runtime::Runtime;

use super::constants::{
    BASIC_SKILL_BYTES, BASIC_SKILL_RVA, TECH_SKILL_RANK_EXIT_BRANCH_ORIGINAL,
    TECH_SKILL_RANK_EXIT_BRANCH_RVA, TECH_SKILL_RANK_INCREMENT_ORIGINAL,
    TECH_SKILL_RANK_INCREMENT_RVA, TECH_SKILL_RANK_LOOP_BRANCH_ORIGINAL,
    TECH_SKILL_RANK_LOOP_BRANCH_RVA, TECH_SKILL_THRESHOLD_BRANCH_ORIGINAL,
    TECH_SKILL_THRESHOLD_BRANCH_RVA,
};

/// Checks that UAP 2.0.2's Educator patch is installed and the tech-skill branch is still patchable
pub fn is_fix_needed(runtime: &Runtime) -> bool {
    let basic_skill_address = runtime.game_address(BASIC_SKILL_RVA);
    let basic_skill_bytes = unsafe {
        std::slice::from_raw_parts(basic_skill_address as *const u8, BASIC_SKILL_BYTES.len())
    };

    // UAP 2.0.2 changes the basic-skill branch for Educator; vanilla does not have these bytes.
    // This identifies the UAP Educator patch, which leaves the tech-skill branch unchanged.
    // Verify each original instruction byte changed by the working patch.
    let threshold_branch = runtime.game_address(TECH_SKILL_THRESHOLD_BRANCH_RVA);
    let rank_increment = runtime.game_address(TECH_SKILL_RANK_INCREMENT_RVA);
    let rank_exit_branch = runtime.game_address(TECH_SKILL_RANK_EXIT_BRANCH_RVA);
    let rank_loop_branch = runtime.game_address(TECH_SKILL_RANK_LOOP_BRANCH_RVA);
    let tech_skill_bytes_match = unsafe {
        (threshold_branch as *const u8).read() == TECH_SKILL_THRESHOLD_BRANCH_ORIGINAL
            && (rank_increment as *const u8).read() == TECH_SKILL_RANK_INCREMENT_ORIGINAL
            && (rank_exit_branch as *const u8).read() == TECH_SKILL_RANK_EXIT_BRANCH_ORIGINAL
            && (rank_loop_branch as *const u8).read() == TECH_SKILL_RANK_LOOP_BRANCH_ORIGINAL
    };

    basic_skill_bytes == BASIC_SKILL_BYTES && tech_skill_bytes_match
}
