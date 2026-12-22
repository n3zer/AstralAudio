# Build only. Use the 64-bit host because WDK 26100 ships x64 InfVerif.dll.
$ErrorActionPreference = 'Stop'

function Require-File([string]$Path, [string]$Component) {
    if (!(Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Install or repair $Component. Missing file: $Path"
    }
}

$vsRoot = "${env:ProgramFiles(x86)}\Microsoft Visual Studio"
$vswhere = "$vsRoot\Installer\vswhere.exe"
$vs = $null
if (Test-Path -LiteralPath $vswhere) {
    $vs = & $vswhere -latest -version '[17,18)' -products Microsoft.VisualStudio.Product.BuildTools -property installationPath
}
if (!$vs) { $vs = "$vsRoot\2022\BuildTools" }
$msbuild = "$vs\MSBuild\Current\Bin\amd64\MSBuild.exe"
Require-File $msbuild 'Visual Studio 2022 Build Tools with MSBuild 17'
$vc = "$vs\MSBuild\Microsoft\VC\v170"
$versionFile = "$vs\VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt"
Require-File $versionFile 'VS 2022 C++ Build Tools (VCTools)'
$version = (Get-Content -Raw $versionFile).Trim()
$tools = "$vs\VC\Tools\MSVC\$version"
Require-File "$tools\bin\Hostx64\x64\cl.exe" 'MSVC v143 x64/x86 build tools'
Require-File "$tools\lib\spectre\x64\libcmt.lib" "MSVC v143 x64/x86 Spectre-mitigated libraries for $version"

$kit = '10.0.26100.0'
$kits = Get-ItemPropertyValue 'HKLM:\SOFTWARE\Microsoft\Windows Kits\Installed Roots' KitsRoot10 -ErrorAction SilentlyContinue
if (!$kits) { $kits = "${env:ProgramFiles(x86)}\Windows Kits\10" }
foreach ($file in "Include\$kit\um\Windows.h","Include\$kit\shared\ks.h","Lib\$kit\um\x64\kernel32.lib","bin\$kit\x86\signtool.exe") {
    Require-File (Join-Path $kits $file) 'Windows 11 SDK 26100'
}
foreach ($file in "Include\$kit\km\ntddk.h","Lib\$kit\km\x64\portcls.lib","bin\$kit\x86\Inf2Cat.exe",
    "build\$kit\bin\x64\InfVerif.dll","build\$kit\bin\Microsoft.DriverKit.Build.Tasks.17.0.dll",
    "build\$kit\WindowsDriver.Common.targets","Tools\$kit\x64\InfVerif.exe") {
    Require-File (Join-Path $kits $file) 'WDK 26100.6584'
}

$root = Join-Path $PSScriptRoot 'SimpleAudioSample'
$toolsets = "$vc\Platforms\x64\PlatformToolsets"
$kernel = "$toolsets\WindowsKernelModeDriver10.0"
$options = @('/m:1','/nr:false','/clp:ErrorsAndWarnings;Summary','/t:Rebuild','/p:Configuration=Release','/p:Platform=x64',
    '/p:SignMode=TestSign','/p:Inf2CatUseLocalTime=true','/p:SpectreMitigation=Spectre',
    '/p:VisualStudioVersion=17.0',"/p:WindowsTargetPlatformVersion=$kit")
if (!(Test-Path "$kernel\Toolset.props") -or !(Test-Path "$kernel\Toolset.targets")) {
    Write-Host 'No v170 WDK registration. Importing WDK 26100 locally over v143.'
    Require-File "$toolsets\v143\Toolset.props" 'MSVC v143 x64/x86 build tools'
    # Keep PlatformToolset=WindowsKernelModeDriver10.0 for WDK conditions.
    $targets = Join-Path $kits "build\$kit\WindowsDriver.Common.targets"
    $options += @('/p:_RelativeToolsetFolder=Platforms/x64/PlatformToolsets/v143/',
        "/p:ForceImportAfterCppProps=$PSScriptRoot\wdk.props",
        "/p:ForceImportAfterCppTargets=$targets")
}
Write-Host "Release|x64 via $msbuild (MSVC $version)"
& $msbuild "$root\SimpleAudioSample.sln" @options
if ($LASTEXITCODE -ne 0) { throw "MSBuild failed with exit code $LASTEXITCODE." }

$inf = Get-Item -LiteralPath "$root\x64\Release\package\AstralAudioVad.inf"
& (Join-Path $kits "Tools\$kit\x64\InfVerif.exe") /w $inf.FullName
if ($LASTEXITCODE -ne 0) { throw "InfVerif failed with exit code $LASTEXITCODE." }

foreach ($token in 'ROOT\ASTRALAUDIO_VAD','AddService=AstralAudioVad') {
    if (!(Select-String -LiteralPath $inf.FullName -SimpleMatch $token -Quiet)) { throw "Missing $token in INF." }
}
$names = foreach ($line in Get-Content -LiteralPath $inf.FullName) {
    if ($line -match '^\s*[^;=]+\.szPname\s*=\s*"([^"]+)"') { $Matches[1] }
}
foreach ($cable in 1..8) {
    foreach ($direction in 'Render','Capture') {
        $name = "AstralAudio Virtual Cable $cable ($direction)"
        if ($names -cnotcontains $name) { throw "Missing $name in INF." }
    }
}
$cert = Get-PfxCertificate -FilePath "$root\x64\Release\package.cer"
foreach ($extension in 'inf','sys','cat') {
    $item = Get-Item -LiteralPath (Join-Path $inf.DirectoryName "AstralAudioVad.$extension")
    if (!$item.Length) { throw "Empty file $item." }
    if ($extension -ne 'inf') {
        $signer = (Get-AuthenticodeSignature -LiteralPath $item.FullName).SignerCertificate
        if (!$signer -or $signer.Thumbprint -ne $cert.Thumbprint) { throw "Unexpected or missing test signer on $item." }
    }
    Write-Host "$($item.FullName) ($($item.Length) bytes)"
}
