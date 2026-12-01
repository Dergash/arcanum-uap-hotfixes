---
name: create-engine-patch
description: "Generate and implement an Arcanum engine memory patch for Universal ASI Loader. Use when given a C function, x32dbg assembly, a disassembly address or RVA, and instructions for changing original Arcanum.exe code, including writing an ASI detour"
user-invocable: false
disable-model-invocation: false
---

# Arcanum Engine Memory Patching

## When to Use

Use this skill when a fix requires redirecting or replacing code in `Arcanum.exe` at runtime, given one or more of:

- A reconstructed C function or function name from `../arcanum-ce`
- Assembly copied from x32dbg or another debugger/disassembler
- An RVA or address for an injection point
- A description of the intended behavior change
- Existing `.asm`, Rust, or assembly-patch examples in `engine/fixes/src`

## Repository Context

- The Rust ASI project is in `engine/` and builds an i686 Windows DLL
- Individual fixes live under `engine/fixes/src/<fix-name>/`
- Shared injection and runtime support is in `engine/fixes/src/lib.rs` and `engine/fixes/src/runtime.rs`
- The reverse-engineered C source is in the workspace's sibling repository [arcanum-ce](../../../../arcanum-ce/) (remote: [alexbatalov/arcanum-ce](https://github.com/alexbatalov/arcanum-ce))
- For WorldEd workflow or game-rule context, consult the local [Arcanum World Editor Manual](../bug-investigation-assist/references/Arcanum%20World%20Editor.txt) when present. If it is absent or unreadable, do not fetch or infer its contents
- Additional public resource-format documentation may be available at <https://github.com/Suvitruf/unity-arcanum/tree/master/documentation>

Do not copy external code without accounting for licensing
Prefer repository-local source and public format documentation.

## Inputs to Collect

The user may provide a C source file, its corresponding x32dbg assembly, and a behavioral request such as "add a null check before this line" or "extend this branch condition." 
They do not need to identify the injection instruction, address, or RVA

Use the provided source and assembly, repository code, and existing patches to determine the target function, map the requested C behavior to the relevant instructions, and select the safest detour point.
Treat any supplied address or executable-version detail as helpful context, not a prerequisite.

If essential binary-specific facts cannot be established from the available material, explain exactly what is missing and request only that information; never invent an address or instruction sequence.

## Procedure

### 1. Locate the Change in C and Assembly

Locate the function in `../arcanum-ce/src` when the user has not already supplied it, then compare the requested source-level change with the supplied assembly and repository context. Derive the injection point yourself by tracing the relevant instructions and control flow. Record:

- Calling convention and register use
- Inputs, outputs, and status/return values
- Stack allocations and register preservation
- Branch targets and the intended control-flow change
- The instruction boundary where the detour can safely begin, the complete instructions it will overwrite, and the correct points to resume each control-flow path
- Any data or constants used by the original code

The C implementation explains intended behavior; the assembly and verified executable bytes determine the actual patch site. 
A C source line does not necessarily correspond to one machine instruction.
Choose an instruction-aligned point that preserves required state and behavior, and calculate the RVA from trustworthy binary/disassembly evidence.
Do not ask the user to choose the detour point when it can be derived from the supplied materials.

### 2. Choose the Patch Shape

Prefer the smallest replacement that is correct:

- **Short conditional bypass**: redirect a branch or skip one instruction sequence
- **Detour**: replace enough bytes for a 32-bit near `E9` jump and replay overwritten instructions in allocated patch code
- **Direct instruction edit**: change only the verified opcode or operand when that fully fixes the behavior; do not build a detour for a one-byte branch-condition change

Keep existing patch structure separate:

- `constants.rs`: RVAs and exact expected bytes
- `detour.rs`: memory protection, byte detour, cache flushing
- `patch.rs`: machine-code generation or data
- `<fix-name>.rs`: verification, allocation, and installation

Before creating or restructuring files, inspect at least one existing fix with its installer, constants, patch generator, and `.asm` listing.
Follow the closest existing layout and naming conventions; do not introduce a parallel structure or extra abstraction without a concrete need.

### 3. Compute and Verify Addresses

Use the runtime game base plus a verified RVA, not a debugger address tied to a particular process session.

`Runtime::game_address(rva)` is the pattern used by current fixes. Before writing:

- Format hexadecimal addresses with the `0xFFFFFFFF` style: lowercase `0x` prefix and eight uppercase hexadecimal digits, including leading zeroes (for example, `0x000C2950`). Use this consistently in prose, constants comments, and `.asm` labels; keep encoded instruction bytes as two-digit byte values
- Compare `PATCH_INJECTION_BYTES` with the live bytes at the RVA
- For signature constants, comment where the address points and whether the bytes are an executable-eligibility check or the patch target. State why an eligibility signature means the fix is needed, and keep patch-target validation distinct from the version check
- For offset constants, state the base address constant they are relative to and identify which byte or field the offset selects
- Name opcode constants after their assembly mnemonic (for example, `JMP` or `JGE_SHORT`), not a generic role such as `BRANCH_OPCODE`; reuse them in byte signatures where applicable
- Use a 32-bit relative displacement for near jumps
- Calculate branch destinations from the address after the branch instruction
- Recreate every overwritten instruction in patch code, or jump only after restoring all required state
- Preserve `eax`, `ebx`, `ecx`, `edx`, `esi`, `edi`, `ebp`, and stack alignment when the patch contract requires it

### 4. Implement the ASI Patch

Add or update a module under `engine/fixes/src/<fix-name>/` and register it in `engine/fixes/src/lib.rs`.

At runtime:

1. Verify the target executable is `Arcanum.exe`
2. Verify exact bytes at the injection RVA
3. Allocate executable memory with `VirtualAlloc` when needed
4. Build or copy the patch code
5. Flush the instruction cache after writing executable memory
6. Change the target page with `VirtualProtect`, write the detour, restore protection, and flush again
7. Return specific success or failure errors for logging

Do not assume `0` or a null result means success; check Windows API return values explicitly.

### 5. Document Machine Code

Add a `.asm` file for every patch, following the matching format under `engine/fixes/src`:

- For generated patch code or a detour, use the x32dbg-style listing format:
  - Start with the established `patch.rs` documentation header and allocated-address note
  - List emitted instructions in execution order, using Intel syntax and `arcanum.<address>` / `xxxxxNN` branch notation
  - Align instruction comments and encoded byte lengths; include emitted instructions, replayed original instructions, branch paths, and resume destinations
- For direct edits to existing executable instructions, use a before/after diff format instead:
  - Start with `; the file is for illustrative purposes only to document patch result in-game`
  - Add a `; before` block containing only the original instructions that the patch changes
  - Add an `; after` block with the replacement instruction at each same address
  - Write each entry as `<absolute address>: <instruction>` (for example, `0x004C2A0F: jle 0x004C2A51`); retain x32dbg Intel syntax and the original branch destination when only the condition changes
  - Include every changed instruction exactly once in both blocks, in address order. Do not include unchanged surrounding instructions, byte lengths, or allocated-address notes; this format documents edits in the original executable, not generated patch code
- Keep comments short and specific. Avoid prose-only pseudocode and raw byte-diff-only documents; document instructions rather than repeating their encoded bytes
- Keep each listing synchronized with the actual emitted code or direct executable edits, including addresses and branch destinations. Verify mechanically where practical

Match Rust comment style in neighboring fixes. Use comments for non-obvious behavior and machine-code/ABI details only; keep them concise, avoid narrating obvious statements, and do not duplicate the function name, request, or surrounding code in comments. In `constants.rs`, use brief comments to identify the instruction, field, or purpose of a constant and refer to `patch.asm` where appropriate. Prefer named constants for meaningful values, but do not add comments or abstractions that obscure a simple, self-explanatory byte change.

### 6. Build and Validate

Build the i686 Windows workspace from `engine/`:

```powershell
cd c:\projects\arcanum-uap-hotfixes\engine
cargo build --target i686-pc-windows-msvc -p engine-fixes
```

Before declaring success:

- Run the smallest relevant tests or patch-generation checks
- Inspect the emitted code and `.asm` listing together for exact instruction order, byte lengths, branch destinations, and expected patch size
- Confirm branch displacements are in-range
- Confirm every return path restores the original ABI state
- Confirm byte validation prevents incompatible game builds from being patched silently
- Check `engine_fixes.log` after an in-game test for installation success or the exact failure reason

## Existing Examples

Use these repository patterns as references:

- `engine/fixes/src/voice_lines_fix/`: exact-byte verification, allocated code, near-jump detour, replayed instructions
- `engine/fixes/src/palette_modify_fix/`: pointer-validation patch with constants and patch code
- `engine/fixes/src/stale_animations_fix/`: handle recovery and stale-resource behavior
- `engine/fixes/src/stuck_sleeping/`: targeted condition patch

## Completion Criteria

A complete result includes:

- A new or updated fix module with explicit runtime byte verification
- A correct detour and resumable return path
- A successful i686 build or a precise, reproducible build error
- An explanation of the C/assembly behavior and the intended patch effect
- Clear notes about any address assumptions or compatibility limitations
