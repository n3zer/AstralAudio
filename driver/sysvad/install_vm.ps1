#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess)]
param(
    [Parameter(Mandatory)]
    [ValidateSet('Install','Update','Uninstall')]
    [string]$Action,
    [string]$InfPath,
    [string]$DevConPath,
    [ValidatePattern('^[0-9a-fA-F]{40}$')]
    [string]$TrustTestSigner
)

$ErrorActionPreference = 'Stop'
$id = 'ROOT\ASTRALAUDIO_VAD'
$inf = 'AstralAudioVad.inf'
$script:restart = $false

function Invoke-DriverTool([string]$Tool, [string[]]$Arguments) {
    Write-Host "$Tool $Arguments"
    & $Tool @Arguments
    $code = $LASTEXITCODE
    if ($code -eq 3010 -or ($Tool -eq $DevConPath -and $code -eq 1)) {
        $script:restart = $true
        Write-Warning 'Restart the test VM to complete this operation.'
    } elseif ($code -ne 0) {
        throw "$Tool failed with exit code $code."
    }
}

function Get-AstralDevice {
    Get-PnpDevice |
        Where-Object { $_.HardwareID -contains $id }
}

function Assert-TestSigning {
    # BCD changes only take effect after boot. Query the running kernel (winternl.h).
    if (!('AstralAudio.CodeIntegrity' -as [type])) {
        Add-Type -Namespace AstralAudio -Name CodeIntegrity -MemberDefinition @'
        [System.Runtime.InteropServices.DllImport("ntdll.dll")]
        public static extern int NtQuerySystemInformation(int infoClass,
            [System.Runtime.InteropServices.Out] int[] info, int length, out int returned);
'@
    }
    $info = [int[]](8, 0)
    $returned = 0
    $status = [AstralAudio.CodeIntegrity]::NtQuerySystemInformation(103, $info, 8, [ref]$returned)
    if ($status -ne 0 -or $returned -lt 8) { throw "Cannot query Code Integrity (status $status)." }
    if (!($info[1] -band 0x02)) {
        throw 'Test signing is inactive. Check bcdedit /enum "{current}", enable testsigning on the isolated VM and reboot before installing.'
    }
}

function Confirm-PackageTrust {
    $dir = Split-Path $InfPath
    $cat = Join-Path $dir 'AstralAudioVad.cat'
    $sys = Join-Path $dir 'AstralAudioVad.sys'
    $signer = (Get-AuthenticodeSignature -LiteralPath $cat).SignerCertificate
    if (!$signer -or (Get-AuthenticodeSignature -LiteralPath $sys).SignerCertificate.Thumbprint -ne $signer.Thumbprint) {
        throw 'Expected matching CAT and SYS test signatures. Rebuild the package.'
    }
    $thumb = $signer.Thumbprint
    if ($TrustTestSigner) {
        $cer = Join-Path (Split-Path $dir) 'package.cer'
        if ($TrustTestSigner -ne $thumb -or (Get-PfxCertificate -FilePath $cer).Thumbprint -ne $thumb) {
            throw 'The approved thumbprint must match package.cer and both package signers.'
        }
    }
    foreach ($store in 'Root','TrustedPublisher') {
        $path = "Cert:\LocalMachine\$store"
        if (Test-Path "$path\$thumb") { continue }
        if (!$TrustTestSigner) {
            throw "Signer $thumb missing from $path. Verify the build thumbprint and rerun with -TrustTestSigner <thumbprint> in the test VM."
        }
        Import-Certificate -FilePath $cer -CertStoreLocation $path | Out-Null
        if (!(Test-Path "$path\$thumb")) { throw "Could not trust $thumb in $path." }
    }
}

Write-Host "AstralAudio $Action on $env:COMPUTERNAME (Windows 11 test VM only)"
if (!$PSCmdlet.ShouldProcess("$env:COMPUTERNAME $id", $Action)) { return }
$devices = @(Get-AstralDevice)
if ($Action -eq 'Uninstall') {
    $packages = @(Get-WindowsDriver -Online | Where-Object {
        $_.ProviderName -eq 'AstralAudio' -and
        [IO.Path]::GetFileName($_.OriginalFileName) -eq $inf -and
        $_.Driver -match '^oem[0-9]+\.inf$'
    })
    foreach ($device in $devices) {
        Invoke-DriverTool pnputil.exe @('/remove-device', $device.PNPDeviceID)
    }
    foreach ($package in $packages) {
        Invoke-DriverTool pnputil.exe @('/delete-driver', $package.Driver, '/uninstall')
    }
    Write-Host "Processed $($devices.Count) device(s) and $($packages.Count) package(s)."
    return
}

if (!$InfPath) {
    $matchesFound = @(Get-ChildItem $PSScriptRoot -Recurse -Filter $inf -File | Where-Object {
        $_.FullName -match '\\x64\\Release\\' -and
        (Test-Path (Join-Path $_.DirectoryName 'AstralAudioVad.cat'))
    })
    if ($matchesFound.Count -ne 1) { throw 'Specify the packaged Release x64 INF with -InfPath.' }
    $InfPath = $matchesFound[0].FullName
}
$InfPath = (Resolve-Path -LiteralPath $InfPath).Path
if ([IO.Path]::GetFileName($InfPath) -ne $inf -or
    !(Select-String -LiteralPath $InfPath -SimpleMatch $id -Quiet)) {
    throw "Expected $inf for $id."
}
foreach ($file in 'AstralAudioVad.sys','AstralAudioVad.cat') {
    if (!(Test-Path -LiteralPath (Join-Path (Split-Path $InfPath) $file))) { throw "Missing $file." }
}
if (!$devices.Count -and $Action -eq 'Update') { throw 'Device missing. Run -Action Install first.' }
Assert-TestSigning
Confirm-PackageTrust
if ($Action -eq 'Install') {
    # Validate the entire package before removing or creating a root node.
    Invoke-DriverTool pnputil.exe @('/add-driver', $InfPath)
    if ($script:restart) { return }
    foreach ($device in $devices) {
        if (!$device.Service -and (!$device.Class -or $device.Class -eq 'Unknown')) {
            Invoke-DriverTool pnputil.exe @('/remove-device', $device.PNPDeviceID)
            if ($script:restart) { return }
        }
    }
    $devices = @(Get-AstralDevice)
}
if ($devices.Count -gt 1) { throw 'Duplicate AstralAudio devices. Uninstall before reinstalling.' }
if (!$DevConPath) {
    $DevConPath = (Get-Command devcon.exe -ErrorAction SilentlyContinue).Source
    if (!$DevConPath) {
        $DevConPath = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Tools\*\x64\devcon.exe" -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
}
if (!$devices.Count) {
    if (!$DevConPath) {
        throw 'Package staged only. PnPUtil cannot create the root device. Supply the WDK x64 devcon.exe with -DevConPath and rerun Install.'
    }
    Invoke-DriverTool $DevConPath @('install', $InfPath, $id)
} else {
    Invoke-DriverTool pnputil.exe @('/add-driver', $InfPath, '/install')
    if ($DevConPath -and !$script:restart) {
        Invoke-DriverTool $DevConPath @('update', $InfPath, $id)
    }
}
if (!$script:restart) {
    $active = @(Get-AstralDevice)
    if ($active.Count -ne 1 -or [int]$active[0].ConfigManagerErrorCode -ne 0 -or $active[0].Service -ne 'AstralAudioVad') {
        throw 'Device not ready. Check test signing, certificate trust and Device Manager status in the VM.'
    }
    Get-CimInstance Win32_PnPSignedDriver | Where-Object DeviceID -eq $active[0].PNPDeviceID |
        Select-Object DeviceName, DriverVersion, InfName
    Write-Host 'AstralAudio device started. Check the active version above. PnPUtil honors driver rank.'
}
