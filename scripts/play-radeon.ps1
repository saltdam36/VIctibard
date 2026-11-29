# The setup this fork is measured with on an AMD Radeon card (RX 7800 XT 16 GB, 32 GB RAM): the Series S
# profile with the title's own upscaling (no DLSS), no frame generation, and indirect batches at level 1
# (level 2, the launcher's own, flickered more in play here; with level 1 the scratch-buffer pool of this
# fork keeps the card's memory level). It only calls play-foxhound.ps1 with those choices.
#
#   scripts\play-radeon.ps1 -Exe <path to game_scarlett_master.exe> [-Build diag|release] [-Runtime <folder>]
#                           [-FrameGen] [NAME=VALUE ...]
#
# -Runtime: a folder for this setup's saves (state\) and caches (cache\), kept apart from other builds'.
#           Without it, the layer's usual folders are used.
# -FrameGen: AMD FSR 3 frame generation at 2x (Get-AMD-FSR.cmd fetches AMD's files once). Not measured here.
# NAME=VALUE: further switches for one run, e.g. VICTORY_USE_WATCH=1 or VICTORY_INDIRECT_BATCH=2.
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('diag', 'release')][string]$Build = 'release',
    [string]$Runtime = '',
    [switch]$FrameGen,
    [Parameter(ValueFromRemainingArguments)][string[]]$Switches = @()
)
if ($Runtime) {
    $env:VICTORY_DATA_DIR = Join-Path $Runtime 'state'
    $env:VICTORY_CACHE_DIR = Join-Path $Runtime 'cache'
}
$more = @{ VICTORY_INDIRECT_BATCH = '1' }
foreach ($pair in $Switches) {
    $name, $value = $pair -split '=', 2
    if ($name -notmatch '^VICTORY_[A-Z0-9_]+$' -or $null -eq $value) { Write-Host "Not NAME=VALUE: $pair"; return }
    $more[$name] = $value
}
$play = Join-Path $PSScriptRoot 'play-foxhound.ps1'
if ($FrameGen) {
    & $play -Exe $Exe -Build $Build -SeriesS -Dlss off -FrameGen -FgType fsr -More $more
} else {
    & $play -Exe $Exe -Build $Build -SeriesS -Dlss off -FgType dlss -NoFrameGenReady -More $more
}
