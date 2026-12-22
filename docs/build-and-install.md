# Build and Install

## Prerequisites

### Desktop App & Rust Workspace

- **OS**: Windows 11 x64 (required for `AstralAudioVad`, WASAPI virtual cables, per-app routing, global hotkeys, WinMM MIDI, and native Win32 plugin editors).
- **Rust toolchain**: Edition `2024` (verified in this repo with `rustc 1.100.0` / `cargo 1.100.0`), MSVC target.
- **Node.js & npm**: Node 24 (verified with `v24.22.1` / `npm 11.19.1`). Node 24 is also used to run `node --test` directly on `.test.mjs` files importing `.ts` modules.
- **Microsoft Edge WebView2 Runtime**: Required at runtime by Tauri v2 to render the mixer window.

### Virtual Audio Driver (`driver/sysvad`) — Only Needed When Building the Driver

Use an **isolated Windows 11 x64 VM** with **elevated 64-bit PowerShell** (`[Environment]::Is64BitProcess` must be `True`). Avoid 32-bit Developer PowerShell for VS, where SysWOW64 redirection can hide `bcdedit.exe` and WDK `InfVerif.dll` fails under the 32-bit MSBuild host.

```powershell
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --source winget --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre"
winget install -e --id Microsoft.WindowsSDK.10.0.26100 --source winget --silent
winget install -e --id Microsoft.WindowsWDK.10.0.26100 --version 10.1.26100.6584 --source winget --silent
```

Verified kit versions (from [driver/sysvad/README.md](../driver/sysvad/README.md)):
- Visual Studio 2022 Build Tools `17.14.47` (MSBuild `17.14.60`, MSVC v143 `14.44.35207` with x64/x86 Spectre-mitigated libraries)
- Windows 11 SDK `10.0.26100.9457` (`10.0.26100.0` kit directory)
- Windows WDK `10.1.26100.6584` (`10.0.26100.0` kit directory; provides `InfVerif.exe`, `Inf2Cat.exe`, `portcls.lib`, and x64 `devcon.exe`)

If Visual Studio 2022 Build Tools is already installed without Spectre libraries or `VCTools`:

```powershell
$vs = "${env:ProgramFiles(x86)}\Microsoft Visual Studio"
& "$vs\Installer\setup.exe" modify --installPath "$vs\2022\BuildTools" --quiet --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre
```

---

## Building the UI and Rust Binaries

Run from the repository root:

```powershell
# 1. Install locked frontend dependencies and build ui/dist (required before first Rust build)
npm --prefix crates/astral-app/ui ci
npm --prefix crates/astral-app/ui run build

# 2. Debug run (launches Tauri mixer UI)
cargo run -p astral-app

# 3. Release build (build both binaries to support optional VST3 process isolation)
cargo build --release -p astral-app -p astral-vst-host
```

Repeat `npm --prefix crates/astral-app/ui run build` after any change under `crates/astral-app/ui/`. Note that [crates/astral-app/tauri.conf.json](../crates/astral-app/tauri.conf.json) also declares `"beforeBuildCommand": "npm --prefix ui run build"` for Tauri CLI builds, while plain `cargo build` embeds the existing `crates/astral-app/ui/dist/` directory.

The release binaries are emitted at `target\release\astral-app.exe` and `target\release\astral-vst-host.exe`. **Keep both executables in the same directory** when enabling **Settings → Sandbox VST3 (experimental)**; `astral-app.exe` resolves the worker via `current_exe().with_file_name("astral-vst-host.exe")`.

### Optional ASIO Support (`--features astral-app/asio`)

Default builds are `WASAPI`-only and require no Steinberg ASIO SDK. To compile with optional ASIO host support, download and extract the Steinberg ASIO SDK **strictly outside the repository** (e.g., `D:\SDKs\asiosdk`; never copy SDK headers into the repo to keep `GPL-3.0-or-later` cleanliness).

For `asio-sys 0.2.6` + ASIO SDK `2.3.5` + Clang 18 against MSVC 14.44 headers, set these environment variables in your PowerShell session before building:

```powershell
$env:CPAL_ASIO_DIR = 'D:\SDKs\asiosdk'
$env:CXXFLAGS = '/ID:\SDKs\asiosdk'
$env:BINDGEN_EXTRA_CLANG_ARGS = '-ID:/SDKs/asiosdk -D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH'

cargo build --release -p astral-app -p astral-vst-host --features astral-app/asio
```

Notes:
- `CXXFLAGS` adds the SDK root so ASIO SDK `2.3.5`'s `host\asiodrivers.h` resolves `'host/pc/asiolist.h'`.
- `BINDGEN_EXTRA_CLANG_ARGS` uses forward slashes (avoiding `shlex` backslash stripping in `bindgen`) and bypasses MSVC `14.44`'s `STL1000` check when `LIBCLANG_PATH` points to Clang 18.
- You can also run `cargo clippy --workspace --all-targets --features astral-app/asio -- -D warnings` with the same environment variables.

---

### Virtual ASIO COM DLL (`astral_virtual_asio.dll`)

Build the user-space COM DLL alongside the release binaries (no Steinberg ASIO SDK headers required):

```powershell
cargo build --release -p astral-app -p astral-vst-host -p astral-virtual-asio
```

To register or unregister `AstralAudio Virtual ASIO` (`CLSID {B7A4E921-5C3D-4F18-9E2A-61D4B8F02C37}` under `HKCR\CLSID\...` and `HKLM\SOFTWARE\ASIO\AstralAudio Virtual ASIO`), run in **elevated PowerShell** or Command Prompt:

```powershell
# Register
regsvr32.exe D:\Projects\AstralAudio\target\release\astral_virtual_asio.dll

# Unregister
regsvr32.exe /u D:\Projects\AstralAudio\target\release\astral_virtual_asio.dll
```

In DAWs (Ableton Live, FL Studio, Reaper), buffer size **`256`** or **`512`** (matching AstralAudio's `256`-frame host block size) provides the steadiest callback cadence. (`128` bursts two callbacks per 256-frame host tick.)

Note: `AstralAudio Virtual ASIO` is automatically filtered out of AstralAudio's own physical ASIO dropdown in **Settings → Audio** to prevent accidental self-loopback.

---

## Running Checks and Tests

### Standard Verification Loop

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Baseline suite counts (Windows 11 x64; `v0.5.2` adds 2 regression tests in `crates/astral-engine/src/resample.rs`):
- Rust workspace: **163 passed, 0 failed, 11 ignored** (`astral-app`: 54 passed / 1 ignored; `astral-engine`: 28 passed; `astral-io`: 36 passed / 1 ignored; `astral-plugin-host`: 22 passed / 3 ignored; `astral-virtual-asio`: 3 lib / 3 ignored `tests/smoke.rs`; `astral-vst-host`: 12 lib + 1 bin + 4 `tests/audio.rs` + 3 passed / 3 ignored `tests/worker.rs`).
- Frontend UI (`node --test`): **4 passed, 0 failed**.

### Frontend Unit Tests

`crates/astral-app/ui/package.json` defines only `"build"`; run the Node test runner directly from the workspace root:

```powershell
node --test crates/astral-app/ui/routing.test.mjs crates/astral-app/ui/xruns.test.mjs
```

### Ignored Live & Plugin Tests

These tests are marked `#[ignore]` because they require hardware/driver setup, modify per-PID Windows overrides, or load an external commercial VST3:

| Test | Crate | Requirement | Command |
| --- | --- | --- | --- |
| `live_three_cables` | `astral-app` | Installed `AstralAudioVad`, mixer closed (exclusive SHM ABI v2 client) | `cargo test -p astral-app live_three_cables -- --ignored --nocapture` |
| `diag_probe` | `astral-io` | Windows; writes and clears own-PID override in HKCU Audio DefaultEndpoint | `cargo test -p astral-io diag_probe -- --ignored --nocapture` |
| `pro_q_editor_state_reaches_playback` | `astral-plugin-host` | Windows + `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-plugin-host pro_q_editor_state_reaches_playback -- --ignored --nocapture` |
| `pro_q_live_gain` | `astral-plugin-host` | Windows + `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-plugin-host pro_q_live_gain -- --ignored --nocapture` |
| `pro_q_sidechain` | `astral-plugin-host` | `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-plugin-host pro_q_sidechain -- --ignored --nocapture` |
| `sandbox_pro_q_insert` | `astral-vst-host` | Windows + `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-vst-host --test worker sandbox_pro_q_insert -- --ignored --nocapture` |
| `crash_and_reload` | `astral-vst-host` | Windows + `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-vst-host --test worker crash_and_reload -- --ignored --nocapture` |
| `pro_q_state` | `astral-vst-host` | Windows + `ASTRAL_PRO_Q4` env var pointing to a trusted Pro-Q 4 `.vst3` | `$env:ASTRAL_PRO_Q4 = "C:\Path\To\Pro-Q 4.vst3"; cargo test -p astral-vst-host --test worker pro_q_state -- --ignored --nocapture` |
| `registered_com_activation_and_contract` | `astral-virtual-asio` | Registered `astral_virtual_asio.dll` via `regsvr32`, `astral-app` closed | `cargo test -p astral-virtual-asio --test smoke registered_com_activation_and_contract -- --ignored --nocapture` |
| `registered_com_offline_host_safety` | `astral-virtual-asio` | Registered `astral_virtual_asio.dll` via `regsvr32`, `astral-app` closed | `cargo test -p astral-virtual-asio --test smoke registered_com_offline_host_safety -- --ignored --nocapture` |
| `registered_com_live_shm_round_trip_and_host_drop` | `astral-virtual-asio` | Registered `astral_virtual_asio.dll` via `regsvr32`, `astral-app` closed | `cargo test -p astral-virtual-asio --test smoke registered_com_live_shm_round_trip_and_host_drop -- --ignored --nocapture` |

### Driver & Headless Verification Utilities

- **INF/miniport consistency check** (32 unique miniports, 80 `AddInterface` lines):
  ```powershell
  .\driver\sysvad\check_endpoints.ps1
  ```
- **User-mode ring test** (optional, requires `zig`):
  ```powershell
  zig cc -x c++ -std=c++17 -O2 driver/sysvad/bridge_test.cpp -o bridge_test.exe
  .\bridge_test.exe
  ```
- **60-second headless glitch test** (requires `AstralAudioVad` ABI v2 and mixer closed; physical endpoints at non-48 kHz rates are resampled automatically):
  ```powershell
  cargo run --release -p astral-io --example glitch_test -- --seconds 60 --pairs 1:4,2:5,3:6 --events target/glitch-60.csv --wav target/glitch-60.wav
  ```
  Defaults (no flags): `--seconds 180 --pairs 1:4,2:5,3:6` (after 2-second warmup). `--wav` writes the first pair's stereo capture as 48 kHz PCM16. Both output files are overwritten.
- **Crash-recovery test** (requires `AstralAudioVad`, mixer closed, Cables 1 & 2 unmuted, non-elevated shell):
  ```powershell
  cargo run --release -p astral-io --example cable_recovery -- 60
  ```
  Terminates only its own child worker process to verify driver process-exit cleanup and silence, then runs a 60-second live mix check.
- **Legacy ABI v1 probe examples** (`shm_probe`, `shm_active_probe`, `shm_loopback_probe`): Target `Global\AstralAudio_Shm_v1` (not the v2 mapping created by the current driver).

---

## Virtual Audio Driver Setup (`AstralAudioVad`)

All commands below assume an isolated Windows 11 x64 VM and **elevated 64-bit PowerShell**. If script execution is blocked, run `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass` first.

### 1. Build the Driver Package

```powershell
.\driver\sysvad\build.ps1
```

[build.ps1](../driver/sysvad/build.ps1) locates VS 2022 Build Tools via `vswhere` (`[17,18)`), invokes 64-bit MSBuild with `Release|x64`, `SignMode=TestSign`, and `SpectreMitigation=Spectre` (falling back to local [wdk.props](../driver/sysvad/wdk.props) over `v143` if no global WDK `v170` extension is registered), runs `InfVerif.exe /w`, checks required INF tokens, and confirms the `.sys` and `.cat` signers match `package.cer`.

Outputs under `driver\sysvad\SimpleAudioSample\x64\Release\`:

```text
package.cer
package\AstralAudioVad.sys
package\AstralAudioVad.inf
package\astralaudiovad.cat
```

Keep the files in `package\` together.

### 2. Enable Test Signing

Shut down the VM, **disable Secure Boot** in VM settings, boot Windows, and run:

```powershell
bcdedit.exe /set testsigning on
```

Reboot before installing. Confirm `testsigning Yes` with:

```powershell
bcdedit.exe /enum '{current}'
```

### 3. Trust the Test Certificate

Inspect the thumbprint of `package.cer` (never copy any private key onto a separate guest VM):

```powershell
$cer = ".\driver\sysvad\SimpleAudioSample\x64\Release\package.cer"
(Get-PfxCertificate -FilePath $cer).Thumbprint
```

After confirming it matches your build machine's certificate, add it to both local machine stores (`-f` creates `TrustedPublisher` if it does not exist yet):

```powershell
certutil.exe -addstore Root $cer
certutil.exe -f -addstore TrustedPublisher $cer
```

(Alternatively, `install_vm.ps1` accepts `-TrustTestSigner <40-hex-thumbprint>`, though `Import-Certificate` can fail with `E_ACCESSDENIED` on some fresh VMs compared to `certutil.exe`.)

### 4. Install and Verify

```powershell
.\driver\sysvad\install_vm.ps1 -Action Install
```

Optional parameters on [install_vm.ps1](../driver/sysvad/install_vm.ps1):
- `-Action Install | Update | Uninstall` (required)
- `-InfPath <path>` (required if more than one Release x64 `AstralAudioVad.inf` exists under `driver\sysvad\`)
- `-DevConPath <path>` (if WDK x64 `devcon.exe` is not auto-discovered under `Windows Kits\10\Tools\*\x64\devcon.exe`)
- `-TrustTestSigner <40-hex-thumbprint>`

Verify service status and PnP devices:

```powershell
sc.exe query AstralAudioVad
Get-PnpDevice -PresentOnly | Where-Object { $_.FriendlyName -like '*Astral*' }
```

Expect `KERNEL_DRIVER`, `STATE : 4 RUNNING`, `WIN32_EXIT_CODE : 0`, and `Status : OK` for the `MEDIA` device (`AstralAudio Virtual Audio Device`) and its 8 render + 8 capture audio endpoints (`Astral Virtual Output 1/2`, `Astral Virtual Mic 1/2`, and `AstralAudio Virtual Cable 3`–`8`).

### 5. Update the Driver

> [!NOTE]
> Upgrading to **`v0.5.2`** does **not** require rebuilding, re-signing, or reinstalling `AstralAudioVad`; no driver files were modified.

Close all audio clients (including `astral-app`), rebuild with `build.ps1`, re-trust `package.cer` if the signer changed, and run:

```powershell
.\driver\sysvad\install_vm.ps1 -Action Update
```

Reboot if prompted.

---

## Clean Uninstall & Resetting App Audio Endpoints

### Remove the Driver

Close `astral-app` and any apps playing into or recording from Astral virtual endpoints, then run in elevated 64-bit PowerShell:

```powershell
.\driver\sysvad\install_vm.ps1 -Action Uninstall
```

Verify nothing remains (reboot if prompted):

```powershell
Get-CimInstance Win32_PnPEntity -Filter "Service='AstralAudioVad'"
Get-WindowsDriver -Online | Where-Object ProviderName -eq AstralAudio
```

`Uninstall` removes matching `ROOT\ASTRALAUDIO_VAD` devices and `AstralAudio` driver-store packages (`oem*.inf`), while leaving certificate trust in place. To remove startup auto-launch, disable **Launch on Windows startup** in Settings or delete the value:

```powershell
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'AstralAudio' -ErrorAction SilentlyContinue
```

To remove user configuration, scenes, and bindings, delete `%APPDATA%\AstralAudio\`.

### Reset Per-App Audio Endpoints

On a **clean quit** (tray → **Quit**, or closing via app exit), `astral-app` automatically resets all currently routed apps (`eConsole`, `eMultimedia`, and `eCommunications`) back to the Windows default output.

If `astral-app` was force-killed or crashed while apps were routed to a virtual cable:
- Open **Windows Settings → System → Sound → Volume mixer** (Windows 11), find the affected app, and change its **Output device** back to **Default** (or click **Reset** under **Reset sound devices and volumes for all apps to the recommended defaults**).
- If `AstralAudioVad` is already uninstalled, restarting the affected app typically makes Windows fall back to the default playback device automatically.
- If `astral-app` crashed or was force-killed while apps were routed, **relaunching `astral-app`** automatically recovers leftover overrides from `%APPDATA%\AstralAudio\active_app_routes.json` (resetting recorded PIDs and matching live processes by `exe_path`) and clears the journal afterward. Otherwise reset the affected app manually in Windows Volume mixer.
