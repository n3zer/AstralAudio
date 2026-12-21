$ErrorActionPreference = 'Stop'
$source = Join-Path $PSScriptRoot 'SimpleAudioSample\Source'
$header = Get-Content -Raw "$source\Filters\minipairs.h"
$inx = Get-Content "$source\Main\AstralAudioVad.inx"
$names = [regex]::Matches($header, 'L"((?:Wave|Topology)(?:Speaker|MicArray)\d*)"') |
    ForEach-Object { $_.Groups[1].Value }
if ($names.Count -ne 32 -or ($names | Sort-Object -Unique).Count -ne 32) {
    throw 'Expected 32 unique miniport references.'
}
$expected = foreach ($name in $names) {
    if ($inx -cnotcontains ('KSNAME_{0}="{0}"' -f $name) -or
        $inx -cnotcontains "[AstralAudioVad.I.$name]") {
        throw "Missing reference or interface section for $name"
    }
    $categories = if ($name.StartsWith('Topology')) { 'AUDIO','TOPOLOGY' }
                  elseif ($name.StartsWith('WaveSpeaker')) { 'AUDIO','REALTIME','RENDER' }
                  else { 'AUDIO','REALTIME','CAPTURE' }
    foreach ($category in $categories) {
        "AddInterface=%KSCATEGORY_$category%,%KSNAME_$name%,AstralAudioVad.I.$name"
    }
}
$actual = ($inx -match '^\s*AddInterface\s*=') -replace '\s',''
$diff = Compare-Object $expected $actual -CaseSensitive
if ($diff) { throw "Interface mismatch: $($diff.InputObject -join ', ')" }
Write-Host "Verified $($names.Count) references and $($actual.Count) interfaces."
