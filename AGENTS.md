# Project Guidelines

## Scope

Arcanum is a videogame. UAP (Universal Arcanum Patch) is an unofficial patch for Arcanum by Drog Black Tooth; it is no longer actively developed, and its final released version is 2.0.2.

This repository contains two distinct types of fixes for Arcanum / UAP 2.0.2:

- **Game data fixes:** a set of changed Arcanum game-data files, packaged into `Arcanum.PATCH8` and `Arcanum8.dat` for the game's module and prototype systems
- **Game engine fixes:** runtime patches implemented in Rust and delivered as an ASI DLL (`engine_fixes.asi`). These modify original `Arcanum.exe` code in memory and support the DirectInput loader used to load the ASI

Arcanum engine scripts use `.scr` files and are developer-managed, outside the agent's direct read/write workflow. Do not claim to have inspected or modified a `.scr` file unless the developer has provided an accessible representation and explicitly asked for work on it. If a bug appears to involve a script, identify that dependency and ask the developer to inspect or edit it with the appropriate tool (the WorldEd manual identifies ScriptMaker for editing scripts and dialogue), or to provide the relevant readable content. Continue investigating other accessible evidence in the meantime.

## Repository Layout

- `modules/Arcanum/` contains resource changes specific to the main Arcanum module, distributed as `Arcanum.PATCH8`
- `data/` contains `.proto` changes that must be defined at the global level because the game doesn't support redefining `.proto` files at the individual module level, distributed as `Arcanum8.dat`
- `grey-legion/` contains controversial or "grey area" fixes that might go against UAP 2.0.2's vision or require more changes to the vanilla game than a simple bugfix
  - `grey-legion/modules/Arcanum/` has the same meaning as `modules/Arcanum/`
  - `grey-legion/data/` has the same meaning as `data/`
- `engine/dinput/` contains the DirectInput loader
- `engine/fixes/` contains the Rust engine-fixes ASI
- `engine/fixes/src/<fix-name>/` contains individual engine fixes; shared runtime support is in `runtime.rs` and patch registration is in `lib.rs`
- `utils/dbmaker.exe` packs module and data files
- `CHANGELOG.md` records user-visible fixes
- `SPOILERS.md` records restored dialogue

Keep binary/game assets, generated targets, and release artifacts out of unrelated source edits.
Existing untracked files or build output must not be overwritten or deleted without user approval.

## Engine Fix Conventions

- This is an i686 Windows build. Use the workspace target in `engine/.cargo/config.toml`; do not introduce architecture-dependent code or accidentally build x64 patches
- Verify the host executable is `Arcanum.exe` and compare exact bytes at every injection RVA before modifying memory; a growing range of game versions built from arcanum-ce has incompatible `Arcanum.exe` binaries
- RVAs and injection bytes belong in `constants.rs`; memory protection and detours belong in `detour.rs`; emitted machine code belongs in `patch.rs`; installation and allocation belong in the fix module
- Base calculations on runtime game addresses and verified RVAs, not debugger process addresses. Preserve overwritten instructions and ABI state, calculate 32-bit relative jumps from the address after the instruction, and flush instruction caches after executable-memory changes
- When referring to reverse-engineered C code, use the `file.c#function_name` convention (for example, `background.c#background_educate_followers`); do not refer to the function name or file separately when identifying its source
- Check Windows API return values explicitly. `NULL`/`0` is not always success. Release allocations if patch preparation fails and report actionable errors through `Runtime::log`
- Every machine-code patch needs a synchronized `.asm` file in the fix directory that documents addresses, branch destinations, register state, and stack effects
- Do not guess binary offsets or instruction sequences. If supplied assembly/source is insufficient to establish a trustworthy RVA or bytes, report exactly what is missing instead of inventing them
- Register successful and failed installation through `initialize_runtime` in `engine/fixes/src/lib.rs`, following existing logging patterns

For engine memory-patch work, first consult the repository-local `create-engine-patch` skill at `.agents/skills/create-engine-patch/SKILL.md`.

## Build and Validation

From the repository root, enter the engine workspace and run:

```powershell
Set-Location engine
cargo build --workspace --release --target i686-pc-windows-msvc
```

For a targeted `engine-fixes` build:

```powershell
cargo build -p engine-fixes --release --target i686-pc-windows-msvc
```

For module/data packaging, follow `.github/workflows/build.yml`. Run the workflow-equivalent commands inside `modules/Arcanum/` for `Arcanum.PATCH8` or `data/` for `Arcanum8.dat`:

```powershell
Copy-Item "../../utils/dbmaker.exe" "."
& "./dbmaker.exe" -r Arcanum.PATCH8 *
```

Use PowerShell syntax and paths relative to the repository root in examples.

Before completion:

- Build the smallest relevant Rust package or run the relevant patch-generation checks
- Inspect generated machine code and `.asm` for matching lengths and correct branch displacements
- Confirm exact-byte compatibility checks prevent silent patching of incompatible builds
- For resource/script changes, package through `dbmaker.exe` and verify the generated archive is valid; never hand-edit generated `.PATCH8` or `.dat` files as the primary source
- In-game validation should check `engine_fixes.log` for both successful installation and exact failure reasons

## Change Hygiene

- Make surgical changes and do not reformat unrelated Rust, script, map, or data files
- Do not use trailing periods in Markdown list items; when editing Markdown, remove trailing periods from existing list items
- Do not edit `CHANGELOG.md`; changelogs must be prepared manually by the developer
- Do not edit `SPOILERS.md`; spoilers must be prepared manually by the developer
- Preserve existing file encodings and line endings where possible
- Do not add dependencies unless required; prefer existing `windows-sys` APIs and workspace patterns
- Do not copy external proprietary or licensed engine code. Use repository-local reverse-engineering context and public format documentation only
- Do not make commits or open issues or pull requests; git-based interactions beyond simple reads are the developer's responsibility
