---
name: bug-investigation-assist
description: "Assist with Arcanum bug investigation. Use when observed in-game behavior is described or when C source, x32dbg assembly, disassembly addresses, breakpoints, stack values, or memory dumps must be analyzed and tested to form and verify a fix hypothesis."
user-invocable: false
disable-model-invocation: false
---

# Arcanum Bug Investigation

## When to Use

Use this workflow for reproducible or suspected Arcanum bugs, including:

- Incorrect in-game behavior described by the developer
- A C function with corresponding x32dbg assembly
- Disassembly addresses, RVAs, conditional breakpoints, or unconditional breakpoints
- Register, stack, or memory-dump values collected during debugging
- A suspected game-data or engine-runtime cause
- A hypothesis that needs testing in the game or in code

## Repository Context

First classify the likely fix:

- **Game data:** changes under `modules/Arcanum/` or `data/`
- **Runtime engine patch:** changes under `engine/fixes/src/`
- **Debugging or tooling:** changes elsewhere in the repository

Arcanum engine scripts use `.scr` files and are developer-managed, outside the agent's direct read/write workflow. If the evidence points to a script, state that it requires developer inspection or editing with the appropriate tool (the local WorldEd manual identifies ScriptMaker for scripts and dialogue). Ask the developer to provide the relevant readable content or perform the script-side check/edit; do not claim to inspect or change `.scr` files unless an accessible representation is provided and the developer explicitly requests that work.

For proposed engine patches, read and follow `../create-engine-patch/SKILL.md` before implementing memory modifications.

Use repository-local source and public format documentation; do not copy external proprietary or licensed engine code.

## Inputs to Collect

Request only material that can improve the evidence. Useful inputs include:

1. Observed behavior and expected behavior
2. Reproduction steps, save state, location, and in-game configuration
3. Relevant C source and the corresponding disassembly or x32dbg listing
4. Executable address or RVA, breakpoint location, and game build details when available
5. Register values, stack values, and a sufficiently wide memory dump or debugger screenshot around relevant pointers
6. Whether another code path or saved state reproduces the same result

Do not invent addresses, RVAs, function boundaries, or field meanings. Clearly mark assumptions and missing evidence.
Do not ask the developer to calculate effective addresses, convert addresses to RVAs, or manually extract a byte range. If a value such as the bytes at `[ESI+8]` is needed, ask for a wider x32dbg memory dump or screenshot that includes the base address, surrounding bytes, and register values; perform the address arithmetic and byte selection yourself.

Keep the interaction in the regular chat. Ask concise, natural-language follow-up questions only when needed; do not present form-style prompts, menus of options, or requests to fill in fields.

## Investigation Procedure

### 1. Define the Failure

Write a short fault model:

- **Expected:** what should occur
- **Observed:** what actually occurs
- **Preconditions:** objects, flags, location, input, and save state
- **Scope:** one encounter, all saves, all game builds, or a specific build
- **Likely boundary:** game data, original engine code, UAP/runtime patch, or external tooling

Separate reproducible facts from hypotheses.

### 2. Trace the Data and Control Flow

Map C source to assembly as a hypothesis, because source lines need not correspond one-to-one to instructions.

Record:

- Function inputs and calling convention
- Return value and meaningful side effects
- Relevant registers, stack slots, and heap pointers
- Branch conditions and jump destinations
- Reads and writes to memory
- Object or prototype IDs and offsets involved
- Any value that differs between passing and failing states

For game rules and world-editor concepts, consult the local [Arcanum World Editor Manual](./references/Arcanum%20World%20Editor.txt). If it is absent or unreadable, do not fetch or assume manual content; rely on repository files and other available evidence, and state when relevant documentation is unavailable.

### 3. Design Breakpoints

Prefer the narrowest breakpoint that tests the hypothesis.

- **Unconditional breakpoint:** stop on entry to a known instruction or function to capture baseline state
- **Conditional breakpoint:** stop only when a register, pointer, value, return code, or object ID matches the hypothesis
- **Conditional memory breakpoint:** stop on a specific access when the debugger/runtime supports it
- **Two-stage breakpoint:** capture state at entry, continue, then inspect state after the suspected write or branch

When proposing a debugger command, explain conversationally:

- Address or symbol and its rationale
- Condition expressed in debugger syntax
- Values to capture
- What result would confirm or reject the hypothesis

Do not tell the developer to patch the executable until the instruction boundary and expected bytes are trustworthy.

### 4. Compare States

When values are supplied from breakpoints or dumps:

1. Normalize addresses to RVAs when possible.
2. Identify which values correspond across runs.
3. Compare passing and failing states using the same breakpoint location.
4. Explain every conflicting or missing value.
5. Correlate memory changes with C source assignments and assembly writes.

Prefer a small table with fields such as source value, observed value, location, and interpretation.

### 5. Form a Hypothesis

State one falsifiable hypothesis at a time:

- **Cause:** the suspected data or code fault
- **Mechanism:** instructions/data that produce the observed behavior
- **Test:** breakpoint condition or code change that distinguishes the hypothesis
- **Expected evidence:** values or behavior that confirm it
- **Contradicting evidence:** values or behavior that reject it

If a hypothesis requires information that is unavailable, request the smallest useful evidence in regular chat rather than guessing. Prefer asking for a wider memory dump or screenshot over asking the developer to perform address arithmetic or manually select bytes.

### 6. Propose the Smallest Fix

Choose the smallest change consistent with the evidence:

- Correct a prototype/resource field or script for a data bug
- Add or correct a runtime condition for an engine bug
- Improve logging or diagnostics if the failure remains unlocalized
- Record a known limitation when the evidence is incompatible across builds

For engine patches:

- Verify `Arcanum.exe` and exact bytes at the target RVA
- Preserve ABI state and overwritten instructions
- Add synchronized patch documentation under the fix module
- Build for `i686-pc-windows-msvc`
- State which in-game check is required

Never edit generated `.PATCH8` or `.dat` files as the primary source.

## Completion Criteria

A useful investigation result includes:

- A clear distinction between facts and hypotheses
- Reproduction and expected-behavior statements
- Relevant C/assembly/control-flow interpretation
- A breakpoint plan and captured-value comparison
- A falsifiable cause hypothesis
- The smallest justified fix or the exact missing evidence
- Validation steps and relevant build or in-game log checks
