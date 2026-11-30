# The setup this fork is measured with on an AMD Radeon card (RX 7800 XT 16 GB, 32 GB RAM): the Series S
# profile with the title's own upscaling (no DLSS), no frame generation, and indirect batches at level 1
# (level 2, the launcher's own, flickered more in play here; with level 1 the scratch-buffer pool of this
# fork keeps the card's memory level). It only calls play-foxhound.ps1 with those choices, and these, each
# compared on that card on 2026-11-29 from one save:
#   - the light estimate whole and the air's cap at 1 (the launcher's 0.8 and 1.5: dark objects and blinding
#     dust indoors), the reflection estimate off;
#   - the texture queue's line at 85 % of the card's budget (94 %: the card went past its budget sooner);
#   - AMD's FSR upscaler in the title's own's place, 720 to 1080, where Get-AMD-FSR.cmd has put its file
#     (FSR 4.1.2 on that card; sharper, the same frame rate). With it the reflections' miss program is
#     kept (VICTORY_RAYMISS_KEEP=1): without, mirrors, windows and bottles came out untextured (three runs
#     from one save: upscaler on broken, on with this right, off right; slight grain on faces and eyes);
#   - the PC-memory rule that lets idle texture copies go after one second off (VICTORY_HOST_TEXTURE_SWEEP=0):
#     on 32 GB the PC's memory is tight from world entry, and with the rule a frame of about 200 ms came in
#     40 to 54 of every 58 seconds on the ground, without it in 0 to 2. The card's own rule still applies.
#
#   scripts\play-radeon.ps1 -Exe <path to game_scarlett_master.exe> [-Build diag|release] [-Runtime <folder>]
#                           [-FrameGen] [-NoUpscaler] [NAME=VALUE ...]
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
    [switch]$NoUpscaler,
    [Parameter(ValueFromRemainingArguments)][string[]]$Switches = @()
)
if ($Runtime) {
    $env:VICTORY_DATA_DIR = Join-Path $Runtime 'state'
    $env:VICTORY_CACHE_DIR = Join-Path $Runtime 'cache'
}
$more = @{
    VICTORY_INDIRECT_BATCH = '1'; VICTORY_TEXTURE_ROOM_PERCENT = '85'
    VICTORY_AMBIENT = '1'; VICTORY_AMBIENT_AIR = '1'; VICTORY_AMBIENT_SPECULAR = '0'
    VICTORY_HOST_TEXTURE_SWEEP = '0'
}
$fx = if ($env:VICTORY_FIDELITYFX_DIR) { $env:VICTORY_FIDELITYFX_DIR } else { Join-Path $PSScriptRoot '..\amd-sdk\FidelityFX\bin' }
if (-not $NoUpscaler -and (Test-Path -LiteralPath (Join-Path $fx 'amd_fidelityfx_upscaler_dx12.dll'))) {
    $more.VICTORY_FSR_UPSCALE = '1'; $more.VICTORY_DLSS_MODE = 'quality'; $more.VICTORY_RAYMISS_KEEP = '1'
    $more.VICTORY_FIDELITYFX_DIR = (Resolve-Path -LiteralPath $fx).ProviderPath
}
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
