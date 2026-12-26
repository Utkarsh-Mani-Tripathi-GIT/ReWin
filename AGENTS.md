# ReWin — Development Guide

> **Your Windows. Your rules.**  
> ReWin is an open-source Windows customization orchestrator written in Rust. It helps users discover Windows functionality, choose open-source alternatives, and manually install, configure, replace, or disable selected features.

This file is the project-level instruction set for contributors and AI coding assistants working in this repository. Treat the safety and product principles below as requirements, not suggestions.

---

## 1. Product definition

ReWin orchestrates changes; **the user decides what happens**.

ReWin is not an automatic debloater, optimizer, cleaner, antivirus, or Windows replacement operating system. It provides a catalog of Windows functionality and alternatives, prepares understandable operation plans, and executes only the operations the user explicitly approves.

### Non-negotiable principles

1. **Manual-only:** never automatically select, install, disable, uninstall, replace, or modify a Windows feature.
2. **Explicit consent:** show a human-readable plan and obtain confirmation immediately before every operation or logically separate operation group.
3. **No hidden changes:** no background modifications, scheduled cleanup, silent debloating, or surprise elevation.
4. **Reversibility first:** prefer reversible operations. Explain clearly when rollback is unavailable or incomplete.
5. **Least privilege:** run unelevated by default. Request administrator privileges only for a specific operation that demonstrably requires them.
6. **No protected-file deletion:** never directly delete, rename, or take ownership of protected Windows system files or folders.
7. **Transparent risk:** display what will change, why, the expected impact, prerequisites, and rollback limitations.
8. **Open-source preference:** prioritize actively maintained open-source alternatives. Clearly label freeware, source-available, and proprietary products; do not call them open source.
9. **Respect upstream projects:** install from official project release channels where practical, retain license notices, and do not imply affiliation.
10. **Local-first:** the MVP must work without an account or ReWin cloud service. Do not collect telemetry by default.

## 2. Initial scope

### MVP: build these first

- [ ] Windows version and architecture detection.
- [ ] Browse/search a small, curated catalog of Windows features and alternatives.
- [ ] Feature detail view: what the Windows feature does, proposed alternative, project link, license, support status, and risk.
- [ ] User chooses one of three intentions: **Install alternative**, **Disable/uninstall supported feature**, or **Learn more / do nothing**.
- [ ] Generate a preview plan before making changes.
- [ ] Require explicit confirmation for each plan.
- [ ] Install selected applications through Windows Package Manager (`winget`) when a verified package identifier is available.
- [ ] Show process output, exit status, and clear error messages.
- [ ] Record a local operation history.
- [ ] Offer rollback instructions or a rollback action only where it is genuinely supported.
- [ ] Allow users to export/import their chosen ReWin configuration; importing a profile must still require confirmation before applying changes.

### Explicitly out of scope for the first release

- Automatic debloating or recommendations that apply themselves.
- Deleting protected Windows components or system files.
- Replacing Windows shell components by patching system binaries.
- Silent/background execution or scheduled maintenance.
- Remote fleet management, accounts, cloud sync, paid features, and telemetry.
- Running arbitrary scripts supplied by catalog entries.
- Promising a complete rollback or guaranteed compatibility.
- Treating installation of an alternative as permission to remove the original Windows component.

## 3. Initial replacement catalog

The following are **candidate integrations**, not a claim that every Windows component can be completely removed or transparently replaced. Verify the current upstream repository, release, package identifier, license, signing status, Windows compatibility, and maintenance activity before enabling an executable install action.

| Windows workflow | Candidate alternative | Upstream repository | Initial ReWin treatment |
|---|---|---|---|
| Screenshots / capture | ShareX | https://github.com/ShareX/ShareX | Install alternative; user configures hotkeys |
| Clipboard history | Ditto | https://github.com/sabrogden/Ditto | Install alternative; explain Windows clipboard integration |
| Per-app volume mixer | EarTrumpet | https://github.com/File-New-Project/EarTrumpet | Install alternative; user chooses default workflow |
| App launcher / search workflow | Flow Launcher | https://github.com/Flow-Launcher/Flow.Launcher | Install alternative; do not claim it replaces Windows Search indexing |
| File management | Files | https://github.com/files-community/Files | Install alternative; default-app associations are a separate user-approved step |
| Text editing | Notepad++ | https://github.com/notepad-plus-plus/notepad-plus-plus | Install alternative; do not uninstall Notepad in MVP |
| Image viewing | ImageGlass | https://github.com/d2phap/ImageGlass | Install alternative; default-app associations are separate |
| Media playback | VLC | https://github.com/videolan/vlc | Install alternative; default-app associations are separate |
| PDF viewing | SumatraPDF | https://github.com/sumatrapdfreader/sumatrapdf | Install alternative; default-app associations are separate |
| Archive management | 7-Zip | https://github.com/ip7z/7zip | Install alternative; archive associations are separate |
| Terminal workflow | WezTerm | https://github.com/wez/wezterm | Install alternative; keep Windows Terminal unless user separately changes it |
| Start menu | Open-Shell | https://github.com/Open-Shell/Open-Shell-Menu | Research/advanced; shell integration and compatibility risks |
| Taskbar / shell behavior | ExplorerPatcher | https://github.com/valinet/ExplorerPatcher | Research only initially; elevated compatibility and update risks |
| File manager workflow | Files | https://github.com/files-community/Files | Do not imply Explorer can safely be removed |

### Catalog quality rules

- A replacement is not necessarily a one-for-one replacement. Describe exactly which workflow it improves and what remains Windows-controlled.
- Never label a feature “fully replaced” unless this has been tested and the claim is narrowly accurate.
- Do not assume the repository's primary license covers all bundled dependencies, icons, fonts, or assets.
- Do not hard-code stale versions or package identifiers. Keep metadata in catalog data and verify it before installation.
- Clearly distinguish `open_source`, `freeware`, `source_available`, and `proprietary`.
- Provide official project and license links.
- Include a maintenance/review date and supported Windows versions.
- A project being on GitHub does not by itself mean it is open source.

## 4. Technical direction

### Language and target

- Primary language: **Rust**.
- Initial platform: **Windows 11 x64**. Keep platform-specific code behind interfaces so future Windows versions and architectures can be evaluated.
- Editor: Visual Studio Code.
- Use stable Rust and pin toolchain expectations in `rust-toolchain.toml`.
- Use `cargo fmt`, `cargo clippy`, and `cargo test` in development and CI.

### Suggested MVP stack

Prefer a small, native-feeling Rust application without a web backend:

- UI: `eframe` / `egui` for the first working prototype.
- Serialization: `serde` plus `serde_json` (or TOML for human-maintained catalog source).
- Errors: `thiserror` for library/domain errors; `anyhow` at application boundaries if useful.
- Logging: `tracing` and `tracing-subscriber`; write logs locally with sensitive data minimized.
- Async/process work: start with `std::process` for simple operations; add `tokio` only when real concurrency is needed.
- Windows APIs: use the `windows` crate only for functionality that needs native Windows APIs.
- Installer discovery/execution: invoke `winget` as a child process with fixed argument arrays, never through a shell command string.

Do not add dependencies without a clear need. Check crate maintenance, license, security advisories, and Windows support before adoption.

### Suggested repository layout

```text
rewin/
├─ AGENTS.md
├─ README.md
├─ LICENSE
├─ CONTRIBUTING.md
├─ CODE_OF_CONDUCT.md
├─ SECURITY.md
├─ rust-toolchain.toml
├─ Cargo.toml
├─ Cargo.lock
├─ .gitignore
├─ .github/
│  └─ workflows/
│     └─ ci.yml
├─ catalog/
│  ├─ README.md
│  └─ features/
│     ├─ screenshots.json
│     ├─ clipboard.json
│     ├─ volume-mixer.json
│     └─ ...
├─ crates/
│  ├─ rewin-core/       # domain models, validation, planning
│  ├─ rewin-catalog/    # catalog loading and validation
│  ├─ rewin-executor/   # approved, allow-listed operations
│  └─ rewin-windows/    # Windows detection and supported integrations
└─ src/
   └─ main.rs           # application entry point and UI wiring
```

This is a suggested starting structure, not a requirement to create empty crates immediately. Start with a compiling, tested vertical slice and split crates when boundaries become real.

## 5. Architecture and safety boundaries

Keep these responsibilities separate:

1. **Catalog:** describes features, alternatives, metadata, and supported actions. It must not execute code.
2. **Planner:** converts a user's explicit choices into a readable plan, checks prerequisites and conflicts, and identifies risk.
3. **Executor:** performs only known, implemented operation types after approval.
4. **Platform adapter:** wraps supported Windows operations and reports capabilities.
5. **UI:** displays choices, previews, progress, results, and rollback options.

### Declarative operation model

Catalog entries may request only a finite set of operation types implemented by ReWin. Do not allow catalog data to contain arbitrary PowerShell, CMD, batch, or executable commands.

Initial operation types may include:

- `InstallWingetPackage` — only after package identity and source are verified.
- `OpenOfficialProjectPage` — opens a project page; does not modify the system.
- `OpenWindowsSettings` — guides the user to a supported settings page.
- `SetDefaultApp` — defer until a supported, transparent Windows implementation is designed; do not bypass Windows consent/UI protections.
- `UninstallWingetPackage` — only for packages ReWin can reliably identify as installed by ReWin, with explicit confirmation.
- `DisableSupportedFeature` — do not implement until each specific Windows feature has a documented, supported API and rollback plan.

Every operation must have a preview representation, risk classification, prerequisites, execution result, and rollback description.

### Execution safety requirements

- Never concatenate untrusted strings into shell commands.
- Prefer direct process invocation with argument arrays and validated package IDs.
- Never run a downloaded installer without verifying its origin and, where available, Authenticode signature and/or a pinned cryptographic hash.
- Do not silently accept package source agreements or elevation prompts on the user's behalf.
- Do not request administrator privileges at application startup.
- Do not execute catalog-provided scripts.
- Do not weaken Windows Defender, firewall, UAC, Secure Boot, Windows Update, or other security controls as a convenience feature.
- Do not modify registry keys or services unless the exact operation is documented, reviewed, tested, and reversible where possible.
- Treat process output, catalog text, package metadata, and downloaded files as untrusted input.
- Use timeouts and cancellation where safe; do not terminate installers in a way that may corrupt an installation.
- Log the exact operation type, target, timestamp, and outcome. Avoid logging secrets or unnecessary personal data.

### Confirmation flow

For every change, the UI must show:

1. What feature/workflow is affected.
2. What ReWin will install, change, disable, or uninstall.
3. The exact package/project identity and source.
4. Whether administrator privileges are required and why.
5. Expected impact and known compatibility caveats.
6. Whether rollback exists and what it can/cannot restore.

The user must explicitly confirm. A profile import, batch selection, or previous confirmation must not bypass this step.

## 6. Catalog data model

Use a versioned schema. Example starter entry:

```json
{
  "schema_version": 1,
  "id": "workflow.screenshots",
  "name": "Screenshot and screen capture",
  "description": "Capture, annotate, and automate screenshots.",
  "category": "productivity",
  "windows_component": {
    "name": "Snipping Tool",
    "relationship": "workflow_alternative",
    "removal_supported": false
  },
  "alternatives": [
    {
      "id": "sharex",
      "name": "ShareX",
      "repository_url": "https://github.com/ShareX/ShareX",
      "project_url": "https://getsharex.com/",
      "license_spdx": "GPL-3.0",
      "software_type": "open_source",
      "package_manager": "winget",
      "package_id": null,
      "supported_actions": ["install"],
      "risk": "low",
      "notes": [
        "Installing ShareX does not remove Snipping Tool.",
        "Hotkey configuration is a separate user-controlled step."
      ],
      "last_reviewed": "YYYY-MM-DD"
    }
  ]
}
```

The `package_id` above is intentionally `null`: maintainers must verify the current official package identifier before enabling installation. Validate catalog entries at load time and reject unknown schema versions or operation types.

## 7. Development workflow in VS Code

### Prerequisites

- Windows 11 x64 development machine.
- Rust stable toolchain via rustup.
- Visual Studio Build Tools with the **Desktop development with C++** workload (MSVC linker and Windows SDK).
- Visual Studio Code.
- VS Code extensions: `rust-analyzer`, `CodeLLDB` (optional debugger), and a TOML/JSON editor if desired.
- Windows Package Manager (`winget`) for testing package installation.

### Useful commands

```powershell
# Verify toolchain
rustc --version
cargo --version
rustup show

# Create the initial application (if starting from an empty directory)
cargo new --bin rewin
cd rewin

# Run
cargo run

# Format and lint
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings

# Test
cargo test --all

# Build release
cargo build --release
```

When adding `eframe`, choose a current stable version compatible with the project's MSRV and document the selected version in `Cargo.toml`. Commit `Cargo.lock` for this application.

### Definition of done for a change

- Code compiles on the supported Windows target.
- Relevant unit/integration tests pass.
- `cargo fmt` and `cargo clippy` pass.
- No operation can run without a fresh explicit user confirmation.
- New catalog entries pass schema validation.
- Errors are visible and actionable; failures are not reported as success.
- User-facing text accurately describes the actual effect and rollback limitations.
- Documentation and security notes are updated when behavior changes.

## 8. First development milestones

### Milestone 1 — UI skeleton and catalog browser

- Create a Rust desktop app.
- Add ReWin name, tagline, navigation, and dark-friendly UI.
- Load a small local catalog.
- Display feature cards and detail pages.
- Add search and category filters.
- No system modifications yet.

### Milestone 2 — operation planner

- Add explicit user selections.
- Generate a preview plan.
- Add risk levels and prerequisites.
- Add a confirmation screen.
- Test planning without executing changes.

### Milestone 3 — safe installation

- Implement one installer adapter using `winget`.
- Start with ShareX or another verified catalog entry.
- Invoke `winget` without a shell.
- Display output and exit status.
- Add cancellation only where safe.
- Record operation history.

### Milestone 4 — user-controlled configuration

- Add links/instructions for default-app and hotkey configuration.
- Investigate supported Windows APIs for selected settings.
- Do not automate protected/default-app flows by bypassing Windows safeguards.

### Milestone 5 — disable/uninstall support

- Research one narrowly scoped, supported Windows capability at a time.
- Document the exact Windows versions and prerequisites.
- Require a separate preview and confirmation.
- Implement a rollback path or clearly mark the action irreversible.
- Do not offer generic “remove Windows component” functionality.

## 9. Open-source and contribution policy

- Project license: **MIT** for ReWin-owned code.
- Third-party projects retain their own licenses. Never relicense bundled upstream code as MIT.
- Keep a third-party notices/dependency inventory before redistributing any binaries.
- Prefer downloading upstream releases rather than repackaging them.
- Contributions to catalog entries must include official repository, license evidence, supported Windows versions, installation source, risks, and review date.
- Security-sensitive changes require extra review.
- Do not accept catalog contributions that execute arbitrary scripts or conceal system changes.

## 10. Product copy

**Name:** ReWin  
**Tagline:** Your Windows. Your rules.

**Short description:**  
ReWin is an open-source Windows customization orchestrator. Choose the built-in Windows functionality you want to replace or disable, select an alternative, review the proposed changes, and decide when to apply them.

**Project philosophy:**  
ReWin orchestrates. You decide.

---

## Instructions for AI coding assistants

When working in this repository:

1. Read this file before proposing or making code changes.
2. Preserve the manual-only product philosophy.
3. Do not implement destructive operations unless explicitly requested and their safety requirements are specified.
4. Do not invent package IDs, licenses, compatibility claims, or rollback guarantees. Mark unknown values as unverified and leave execution disabled.
5. Prefer small, compiling increments with tests over large speculative scaffolding.
6. Explain the purpose and risk of Windows API calls.
7. Keep catalog data separate from execution code.
8. Never turn catalog text into executable commands.
9. Do not add telemetry, network services, accounts, or proprietary dependencies without explicit product approval.
10. If a requested feature conflicts with this guide, explain the conflict and ask before changing the product requirements.
