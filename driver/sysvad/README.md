# AstralAudio Virtual Audio Driver (`AstralAudioVad`)

This Windows 11 x64 test driver exposes **8 full-duplex render/capture endpoint pairs** (32 miniports total: 16 wave + 16 topology, verified by [check_endpoints.ps1](check_endpoints.ps1)). All pins advertise **48,000 Hz stereo only**: 32-bit IEEE float (default) and packed signed PCM at 16, 24, or 32 bits. The service is `AstralAudioVad` and the hardware ID is `ROOT\ASTRALAUDIO_VAD`.

| Cable index | Windows Render / Capture Endpoint Names |
| --- | --- |
| `0` | `Astral Virtual Output 1` / `Astral Virtual Mic 1` |
| `1` | `Astral Virtual Output 2` / `Astral Virtual Mic 2` |
| `2`–`7` | `AstralAudio Virtual Cable 3`–`8` (same name for render and capture) |

The source is derived from [Microsoft Windows-driver-samples at bc620750](https://github.com/microsoft/Windows-driver-samples/tree/bc620750290b6bd463a8168ade5e54255ab9cac7/audio/simpleaudiosample), covered by [MS-PL](LICENSE). In this revision `SimpleAudioSample` lives alongside `audio/sysvad`, expanded to 8 endpoint pairs in [minipairs.h](SimpleAudioSample/Source/Filters/minipairs.h) and [AstralAudioVad.inx](SimpleAudioSample/Source/Main/AstralAudioVad.inx) with 48 kHz-only formats in [astral_formats.h](SimpleAudioSample/Source/Filters/astral_formats.h). No upstream Git metadata, APO, tablet driver, file writer, or tone generator is required.

## 1. Install the build tools

Use an isolated Windows 11 x64 VM with WinGet. Open **Terminal (Admin)** and use **elevated 64-bit PowerShell** throughout. Confirm `[Environment]::Is64BitProcess` returns `True`. Avoid **Developer PowerShell for VS**. It may run without elevation, triggering a `#Requires -RunAsAdministrator` error, or as a 32-bit process, where SysWOW64 redirection can hide `bcdedit.exe`. If the command is missing in 64-bit PowerShell, use `C:\Windows\System32\bcdedit.exe`. Allow each installer to finish and restart if requested.

```powershell
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --source winget --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre"
winget install -e --id Microsoft.WindowsSDK.10.0.26100 --source winget --silent
winget install -e --id Microsoft.WindowsWDK.10.0.26100 --version 10.1.26100.6584 --source winget --silent
```

The verified combination was Build Tools 17.14.47, MSBuild 17.14.60, MSVC v143 14.44.35207 with matching x64/x86 Spectre libraries, SDK 10.1.26100.9457 and WDK 10.1.26100.6584. Both kits use the `10.0.26100.0` directory. If WinGet no longer lists the WDK version, use the [Microsoft 26100.6584 downloads](https://learn.microsoft.com/windows-hardware/drivers/other-wdk-downloads). For an existing Build Tools installation missing components, run the following with the actual installation path and wait for setup to finish.

```powershell
$vs = "${env:ProgramFiles(x86)}\Microsoft Visual Studio"
& "$vs\Installer\setup.exe" modify --installPath "$vs\2022\BuildTools" --quiet --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre
```

## 2. Build and check the package

From the repository root in a fresh 64-bit PowerShell session, use the process-only policy override if scripts are blocked.

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\driver\sysvad\build.ps1
```

The script finds VS 2022 Build Tools through `vswhere` in the range `[17,18)` or its default installation directory. It runs `MSBuild\Current\Bin\amd64\MSBuild.exe` directly. On this VM, PATH selected VS 2026 (MSBuild 18), whose `v180` platform directory lacked `WindowsKernelModeDriver10.0`, causing MSB8020. The VS 2022 `v170` directory also lacked the WDK extension. In that case the script uses v143 and [wdk.props](wdk.props) to import the installed WDK rules locally. No global registration or VSIX is required for this build.

Expect a test-signed `Release|x64` rebuild with zero warnings and errors. The script runs `InfVerif /w`, checks the INF identifiers and compares the SYS and CAT signers to `package.cer`. It never installs the driver. The output under `driver\sysvad\SimpleAudioSample\x64\Release\` is

```text
package.cer
package\AstralAudioVad.sys
package\AstralAudioVad.inf
package\astralaudiovad.cat
```

Keep the package files together. The INF under `Source\Main` is an intermediate file. Windows matches the lowercase catalog name case-insensitively.

## 3. Enable test signing in the guest

Take a snapshot, shut down the VM and **disable Secure Boot** in its VM settings. Start Windows and run this in elevated 64-bit PowerShell inside the guest.

```powershell
bcdedit.exe /set testsigning on
```

**Reboot the VM before running `install_vm.ps1`.** The setting only takes effect at boot. Until then the installer stops with `Test signing is inactive`.

Reopen **Terminal (Admin)** with 64-bit PowerShell, return to the repository root and run `bcdedit.exe /enum '{current}'`. Confirm `testsigning Yes`. Repeat the process-only execution policy command from step 2 if needed.

## 4. Trust the test certificate

For a separate guest, copy `install_vm.ps1`, the complete `package` directory and the public `package.cer`, preserving the layout from step 2. Never copy the private key. Adjust the path below if your checkout differs.

```powershell
$cer = "C:\Users\vboxuser\Documents\AstralAudio\driver\sysvad\SimpleAudioSample\x64\Release\package.cer"
(Get-PfxCertificate -FilePath $cer).Thumbprint
```

Compare the thumbprint with the one on the build machine. Only [trust your own test certificate](https://learn.microsoft.com/windows-hardware/drivers/install/installing-a-test-certificate-on-a-test-computer) in the isolated guest. If it matches, add it to both local machine stores.

```powershell
certutil.exe -addstore Root $cer
certutil.exe -f -addstore TrustedPublisher $cer
```

On the fresh VM, `Import-Certificate` failed with `0x80070005 E_ACCESSDENIED`. Running `certutil.exe -addstore TrustedPublisher $cer` failed with `0x80070002 ERROR_FILE_NOT_FOUND` because the `TrustedPublisher` store did not yet exist. The `-f` flag allowed CertUtil to create it and import the certificate.

## 5. Install and verify

Once both stores contain the signer, run the installer from the repository root without `-TrustTestSigner`.

```powershell
.\driver\sysvad\install_vm.ps1 -Action Install
```

The script stages the package with PnPUtil, removes unbound, unclassified nodes matching `ROOT\ASTRALAUDIO_VAD` and reuses an existing bound device. Creating a device requires x64 DevCon from the WDK. If staging or cleanup requests a restart, reboot and repeat the install command.

### Verify after installation or update

```powershell
sc.exe query AstralAudioVad
Get-PnpDevice -PresentOnly | Where-Object { $_.FriendlyName -like '*Astral*' }
```

Expect `KERNEL_DRIVER`, `STATE : 4 RUNNING`, and `WIN32_EXIT_CODE : 0` for the service. All **17** PnP entries (`1` `MEDIA` device + `8` render + `8` capture `AudioEndpoint` entries) should show `Status : OK`:

| Class | Friendly name(s) |
| --- | --- |
| `MEDIA` | `AstralAudio Virtual Audio Device` |
| `AudioEndpoint` (Cables 1–2) | `Astral Virtual Output 1/2`, `Astral Virtual Mic 1/2` |
| `AudioEndpoint` (Cables 3–8) | `AstralAudio Virtual Cable 3`–`8` (render & capture pairs) |

Published INF names (`oem*.inf`), instance IDs, and versions can vary. Run `.\driver\sysvad\check_endpoints.ps1` to confirm INF/miniport consistency (32 unique miniports, 80 `AddInterface` lines).

### Optional diagnostics

For load and stream messages, start [Sysinternals DebugView](https://learn.microsoft.com/sysinternals/downloads/debugview) as administrator before installation. Enable **Capture Kernel** and **Enable Verbose Kernel Output**, then filter for `AstralAudio:`. If informational messages are missing, set the `IHVDRIVER` DWORD mask to `0x9` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Debug Print Filter` in the guest and reboot before capturing.

Look for `load`, `section created` and a successful `section create/map`. Start playback and recording to check for 48000 Hz stereo stream formats. Without a bridge client the mic is silent.

## 6. Update or uninstall


**Update.** Close audio clients and shared-memory handles. Rebuild, refresh the files in the guest and repeat step 4 if the signer changed. Run the command below and compare the reported version with `DriverVer`. PnPUtil honors driver rank.

```powershell
.\driver\sysvad\install_vm.ps1 -Action Update
```

**Uninstall.** Close clients, run the command below and restart if requested. It removes matching devices and AstralAudio driver-store packages. Certificate trust remains in place. Check for `unload` in DebugView and no results from either query. Restore the VM snapshot when testing is complete.

```powershell
.\driver\sysvad\install_vm.ps1 -Action Uninstall
Get-CimInstance Win32_PnPEntity -Filter "Service='AstralAudioVad'"
Get-WindowsDriver -Online | Where-Object ProviderName -eq AstralAudio
```

## Troubleshooting

### DevCon creates a device, then reports `devcon.exe failed with exit code 2`

On this VM the 2026-12-21 17:02:40 SetupAPI entry for `AstralAudioVad.inf` ended with `DRIVERSTORE IMPORT VALIDATE: exit(0x800b0109)` (`CERT_E_UNTRUSTEDROOT`). Windows rejected the catalog chain before service registration or driver load. The SYS and CAT matched `package.cer`, but its signer was absent from both machine stores. DevCon left a stopped `ROOT\MEDIA\0000` with no class or service. The instance ID can change. Check the hardware ID before removing anything.

```powershell
Select-String "$env:windir\INF\setupapi.dev.log" -Pattern 'AstralAudioVad|ASTRALAUDIO_VAD|0x800b0109' |
    Select-Object -Last 20
pnputil.exe /enum-devices /deviceid 'ROOT\ASTRALAUDIO_VAD'
bcdedit.exe /enum '{current}'
```

Follow steps 3 through 5 to activate test signing, trust the signer and let the installer clean up the orphan. A stopped device with a registered service needs separate diagnosis. Do not remove unrelated MEDIA devices.

### Other issues

- **MSB8020 or MSB8040** — Use the script from a fresh shell. Check the printed MSBuild path, v143 tools and matching Spectre libraries. Repair missing components using step 1.
- **MSB4062 or missing InfVerif DLL** — Check the 26100 WDK build tasks and x64 MSBuild host. The 32-bit host looks for `x86\InfVerif.dll`. Keep the SDK path unescaping in `wdk.props` for `Program Files (x86)`.
- **C4083 / C4005 / C2220** — Keep the Main project's kernel-only `stdint.h` include ahead of the user CRT. The shared ABI layout checks must still compile. C2065 for `MicArrayPinSupportedDeviceFormats` indicates stale single-format sample code.
- **SignTask MSB4018 / access denied** — Run the build under an account with access to its certificate store and private key, outside a restricted sandbox. For device startup errors, check test mode, certificate trust and `%SystemRoot%\inf\setupapi.dev.log`.
- **Package staged only** — Pass the full path to the WDK x64 `devcon.exe` with `-DevConPath` and rerun Install. For duplicate devices, uninstall before installing again.

For the optional user-mode ring tests, run `zig cc -x c++ -std=c++17 -O2 driver/sysvad/bridge_test.cpp -o bridge_test.exe` and then `.\bridge_test.exe`. The tests use an in-memory fixture and compiler atomics.


## Audio bridge

The driver creates the section in the system session at `\BaseNamedObjects\AstralAudio_Shm_v2`, the native target of Win32 [Global](https://learn.microsoft.com/windows/win32/termserv/kernel-object-namespaces). It rejects pre-existing sections. It locks the pages and obtains an MDL system address before publishing magic. It tears down the mapping at unload. Authenticated users and administrators across sessions can read and modify audio and counters. Use only in an isolated VM with trusted users.

The [v2 mapping](../shared/astral_shm.h) occupies 529472 bytes with eight fixed duplex slots. Use the current Rust client or rebuild the C++ probe. At offset 32, claim the aligned 64-bit word with a single compare-exchange from SERVER to SERVER | CLIENT with the caller's PID in the upper half. The PID uses four formerly reserved bytes. Existing audio offsets and the mapping version stay unchanged. Legacy clients that write only the low word cannot receive crash recovery.

On normal close, disable all slots before releasing CLIENT and the PID together. The driver's [process notification callback](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-pssetcreateprocessnotifyroutine) performs the same sequence on owner exit. Each direction discards old samples before acknowledging a new generation. Recovery relies on cooperative clients. The writable mapping does not protect against deliberate tampering.

With the mixer closed and the first two virtual cables unmuted, run `cargo run --release -p astral-io --example cable_recovery -- 60` from a non-elevated shell. The test plays two distinct stereo signals, kills only its own worker, checks ownership and silence, then runs the live mixer for 60 seconds.

On the host side ([crates/astral-io/src/live/cables.rs](../../crates/astral-io/src/live/cables.rs)), capture rings prime with **960 frames (20 ms) of silence only once at startup / generation reset** (not on steady-state empty rings), then track ring occupancy with `StereoResampler` ASRC (target 960 frames, 250 ms EMA smoothing, `±1,000 ppm` bound, shared L/R fractional position) and record local post-resampling drops via `LiveStream::discarded_capture_frames()` without changing SHM ABI v2.

Without a client the mic should return zeroes and rendered audio is discarded. With a client, test distinct left and right signals and verify capture underflow is zero-filled. There is no automatic loopback. Check `heartbeat` and `xrun_count` during sustained playback. A contended stream operation can return `STATUS_DEVICE_BUSY`; the timer skips a contested tick and uses elapsed time on the next tick.

### Driver-Side WaveRT Capture Packet Ring and Overrun Bounds

In [minwavertstream.h](SimpleAudioSample/Source/Main/minwavertstream.h) / [minwavertstream.cpp](SimpleAudioSample/Source/Main/minwavertstream.cpp), `CMiniportWaveRTStream` tracks capture metadata in a **16-slot** monotonic packet ring (`CaptureSlots = 16`, `m_capturePackets[index & (CaptureSlots - 1)]`, valid interval `[m_captureOldest, m_captureEnd)`, reset to `0` on `KSSTATE_STOP`). `PublishCapturePackets` writes every newly completed packet from `max(previous, oldest)` to `m_llPacketCounter` (recording pre-publication retirements in `slot.unpublished`) and publishes the batch with `InterlockedExchange64(&m_captureEnd, m_llPacketCounter)`. `GetReadPacket` consumes packets sequentially from `max(m_captureNext, oldest)`, sets `*MoreData = m_captureNext < end`, re-checks `m_captureOldest` after `KeMemoryBarrier()` against wrap/reclaim, and skips packets only if the reader falls behind `min(intact, 16)` periods (`m_captureStats.skipped` / `unpublished`, emitted via ETW `AstralCapture`/`AstralGap`, up to 16 gap records on `KSSTATE_STOP`). Before writing samples, `WriteBytes` retires invalidated packets (treating partial overwrites as invalidating the entire oldest packet). When `ByteDisplacement > m_ulDmaBufferSize`, `WriteBytes` skips `ByteDisplacement - m_ulDmaBufferSize` overwritten bytes without draining SHM into a scratch buffer and calls `read_capture_frames` only for the remaining final DMA revolution (`<= m_ulDmaBufferSize`, where [astral_bridge.cpp](astral_bridge.cpp) copies only when `used <= ASTRAL_CAPACITY`), while `UpdatePosition` still advances `m_ullPresentationPosition` and `m_ullLinearPosition` by the full wall-clock `ByteDisplacement`. If troubleshooting capture glitches beyond host-side clock drift, inspect `AstralGap` ETW events alongside `LiveStream::discarded_capture_frames()`.
