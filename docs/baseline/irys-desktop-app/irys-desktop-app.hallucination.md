---
title: Decisions and open questions
description: Verified claims, unresolved platform questions, and the decisions that shaped IRYS.
slug: contributors/decisions
editUrl: https://github.com/the-khiem7/IRYS-desktop/edit/main/docs/baseline/irys-desktop-app/irys-desktop-app.hallucination.md
baseline_schema: "2.0"
pack: "irys-desktop-app"
document: "hallucination"
status: "active"
updated: "2026-08-24"
code_ref: "f0b78f0"
---

## Now verified (was unverified)

Confirmed by execution, not inspection. A Docker Linux toolchain closed the compile-and-test gap; Windows CI covered `platform/win.rs`; the first manual install covered runtime.

| Claim | Evidence |
|---|---|
| The 43 core tests pass | `cargo test`: **43 passed, 0 failed**, 0.01 s, on Linux **and** windows-msvc |
| The whole crate compiles, `platform/win.rs` included | Windows CI green |
| The hand-written Win32 FFI is correct | `GetWindowRect` returns `Result<()>`, `HWND == HWND::default()` is valid, `GetMonitorInfoW` returns `BOOL` - all three right first time |
| Zero clippy warnings under `-D warnings` | one unused import found and fixed |
| `cursor_position()` / `monitor_from_point()` exist on `WebviewWindow` | type-checks against Tauri 2.11 |
| `StoreExt`, `autolaunch()`, `TrayIconBuilder`, `MenuItem::set_text` exist as used | type-check |
| The schedule logic is correct, not merely plausible | both suppression rules, sleep/wake, pause/resume and clamping all asserted |
| Release profile (`lto`, `codegen-units = 1`, `panic = "abort"`) builds | `tauri build` on Windows, and locally via cargo-xwin |
| **The NSIS installer works** | per-user install into local app data, no admin prompt |
| **The tray icon appears** | eye icon visible, tooltip counts down live (`next break in 29:54`) |
| **`invoke` and events work under minimal capabilities** | settings window shows a live countdown - resolves open question 1 |
| **The overlay renders** | transparent frameless always-on-top did **not** come out black on Windows 11; ring sweeps, eye animates, Skip and Snooze visible |
| Windows GUI startup has no terminal panel | User confirmed this against the released v0.1.2 build carrying `1e735a5`. |
| Phase 15 UI and runtime scheduler behaviours work | User confirmed v0.1.2 Settings navigation, stored light/dark appearance, full-screen/Corner reminders, Escape/Skip/Snooze, idle/fullscreen suppression and sleep/wake. |
| **The release pipeline works end to end** | `v0.1.0` published non-draft with both installers. The tag check accepted `v0.1.0` against `0.1.0`, and the Windows gate ran before publishing |
| Linux packaging and release assets exist | `v0.1.2` publishes `.deb` and AppImage assets alongside the Windows installers. This is not evidence that a Linux desktop run has succeeded. |

## Still unverified - do not treat as fact

Everything now compiles, all tests pass, and the app has been installed and run. What is left is behaviour that needs a person at a desktop.

| Claim | Why it is still unverified |
|---|---|
| The MSI installs correctly | Only the NSIS build has been installed |
| Linux `.deb` / AppImage build, install, tray, and break runtime work | The `v0.1.2` GitHub release now carries both as real uploaded assets (checked via the GitHub API: `draft:false`, non-zero sizes, `state:uploaded`), so the pipeline itself is confirmed - but no install, tray, or break runtime was observed on a Linux desktop |

## Open questions

1. ~~**Do Irys's own `#[tauri::command]`s really need no capability grant?**~~ **RESOLVED on the first run: yes, no grant is needed.** The settings window shows a live countdown, which means both `invoke` and event delivery work with only `core:event:allow-listen` / `allow-unlisten` granted. `core:default` was not required. This had been the one security-relevant guess in the build, and it resolved in favour of least privilege: neither window can reach the store, the filesystem, the shell, or the network.

2. **Will the WebAudio chime ever sound?** Webviews start an `AudioContext` suspended until a user gesture. The first chime of a session may be silent. Judged acceptable - the setting is off by default and the visual reminder is the real signal - but if a chime is wanted reliably, it needs a different mechanism.

3. **Is the toast's fixed taskbar allowance right?** Tauri 2 exposes monitor bounds but not the work area, so the toast keeps clear of the bottom edge by a fixed 56 px logical allowance. Wrong for an unusually tall, auto-hidden, or side-docked taskbar.

4. ~~**Does `SystemTime`-based sleep detection behave on real hardware?**~~ **RESOLVED:** the user passed the v0.1.2 sleep/wake desktop check; no stale break was reported.

5. **Does each display get a full overlay on Windows?** The Rust test covers negative coordinates and duplicate origins. Mixed DPI, native focus, simultaneous dismissal and display changes still need the multi-monitor checks in the use guide.

6. ~~**Do the README's Escape/Skip/Snooze promises have manual evidence?**~~ **RESOLVED:** the user exercised all three on v0.1.2.

## Closed decisions

| Decision | Resolution | Rationale |
|---|---|---|
| Where the timer lives | **Rust, not JavaScript** | Webviews throttle timers in hidden/minimised windows, and Irys spends its life with no window shown. A JS timer would drift silently - fatal for the app's only job. |
| Break presentation | **Both Overlay and Toast, user-selectable** | User's explicit choice: "both, let user choose on their need". One component tree serves both. |
| Configurability | **Full settings window + persistence** | User's explicit choice over hard-coded 30/30/30. Also makes a 1-minute test interval possible. |
| Background behaviours | **All four: tray, autostart, idle-skip, fullscreen-defer** | User selected all four. |
| Idle vs fullscreen handling | **Asymmetric: idle *resets*, fullscreen *defers*** | Idle means the eyes already rested, so a reminder is noise. A fullscreen app means the break is still owed - just not over someone's presentation. |
| Frontend directory | **`src-vue/`, not `src/`** | User's explicit request. `src-tauri/src/` keeps its name; cargo fixes it. |
| Plugin work location | **All in Rust; no JS plugin packages** | Deviation from plan, strictly tighter. Frontend then needs zero plugin permissions, so the always-on-top break window has no path to store, filesystem, shell or network. |
| `Effect::Chime` | **Dropped from the effect enum** | The break window plays the chime on the phase change it observes, removing a race where the event could arrive before the window finished loading. |
| `prewarn` setting | **Added to `Settings`** | The plan listed a heads-up notification under plugins but omitted it from the settings shape. |
| Multi-monitor overlay | **Implemented, Windows runtime verification pending** | Overlay covers distinct display origins at break start. Corner mode uses one window. Only the base window requests focus and plays the optional chime. |
| TypeScript version | **Pinned `~5.9`, not latest `7.x`** | 7.x is the native rewrite; `vue-tsc` 3.x is validated against the TS 5 compiler API. |
| Vite minifier | **`minify: true`, not `'esbuild'`** | Verified failure: Vite 8 builds on rolldown and does not ship esbuild, so naming it fails to resolve. |
| `windows` crate version | **Pinned `0.61`** | Matches Tauri's own dependency so cargo shares one compiled copy. |
| Local MSVC install | **Abandoned** | Policy block, not a fixable error. |
| Local Rust verification | **Docker, Linux containers only** | Owner decision: do not install or invoke Rust tooling on the host. The Docker toolchain runs fmt, clippy and all 43 tests while its Cargo/target caches remain in volumes. |
| Windows containers for `platform/win.rs` | **Not possible here** | Verified: needs the privileged `com.docker.service` plus the Containers Windows feature, both admin-gated. The per-user install that works without admin is precisely the one that cannot switch engines. `-SwitchDaemon` fails with `context deadline exceeded`. Don't retry. |
| Where `platform/win.rs` gets verified | **Windows CI only** | No local option exists. It is ~40 lines of FFI, so the exposure is bounded. |
| Local Windows builds | **`cargo-xwin` in the Linux container** | Fetches Microsoft's Windows SDK and links with `lld-link`, producing a real PE32 NSIS installer without MSVC on the host. `llvm-rc` handles the Windows icon and manifest resources; `makensis` packages. Verified end to end. |
| MSI locally | **Not possible** | WiX is Windows-only. NSIS is the build that matters anyway, since it installs per-user without admin. |
| Local build profile | **Dev by default, release on request** | The release profile's `lto = true` and `codegen-units = 1` keep the binary small but disable parallel codegen and add a single-threaded whole-program pass. Measured: 386 s cold release, 249 s cold dev, **35 s incremental dev**. Windows builds now hide the console; use debugger/log capture for diagnostics. |
| Division of labour | **Docker for development, CI for release** | Explicit owner decision. The container gives a 35 s edit-rebuild loop; CI covers `platform/win.rs` and the MSI, and publishes on a tag. |
| Release trigger | **`v*` tag, published not drafted** | Pushing a version tag is already deliberate, so the tag is the gate. `release.yml` re-runs every gate on Windows first, because passing locally never compiled `platform/win.rs`. |
| Version scheme | **`v0.1.3` is the next release** | `v0.1.2` is already published. The tag must carry all three semver parts: `release.yml` compares the stripped tag against `tauri.conf.json`, so `v0.1` would fail against `0.1.3`. |
| Corporate identifiers in docs | **Scrubbed and prohibited** | A hostname and account names had been written into `PLAN.md`. Never pushed; removed by amend + `reflog expire` + `gc --prune=now`, verified absent from the whole object store. |
| Diagram format in `PLAN.md` | **Mermaid for the architecture graph, ASCII for the file tree** | User's correction - a file tree reads better as ASCII. |
| Desktop UI direction | **IRYS + Fluent settings; dark break** | User-facing product name is `IRYS`. Phase 15 is implemented and user-verified on v0.1.2. The temporary review artifacts were retired after acceptance in `f0b78f0`. |
