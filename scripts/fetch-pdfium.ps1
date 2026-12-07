<#
.SYNOPSIS
  Download the pinned PDFium build (bblanchon/pdfium-binaries) into vendor/pdfium/<platform>/.
.DESCRIPTION
  Pinned to chromium/8179, the release that pdfium-render 0.9.7 binds with its `pdfium_latest`
  feature. The archive SHA-256 is verified before extraction. Result on Windows:
  vendor/pdfium/win-x64/bin/pdfium.dll (plus LICENSE and include/).
.PARAMETER Platform
  win-x64 (default), win-arm64, mac-arm64, mac-x64, linux-x64, linux-arm64.
.PARAMETER Force
  Re-download even if this pinned build is already present.
#>
param(
    [string]$Platform = "win-x64",
    [switch]$Force
)
$ErrorActionPreference = "Stop"

$Tag = "chromium/8179"
$Hashes = @{
    "win-x64"     = "836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6"
    "win-arm64"   = "9c659bf0cd9bdefcbf7ec0e4b1675c2961e0fdfd4ce097b411efd9742832fe06"
    "mac-arm64"   = "44b7c6f55dd33454d0909728bd0adf6c86a8e141b36f07a6b6f50e228e1dfb46"
    "mac-x64"     = "b29bbfe37efcad5b443fa3556c0485ec96fc1992d5b19d84df49d48fbed1d0d2"
    "linux-x64"   = "b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b"
    "linux-arm64" = "18bb6d568257b28d14f6c3b8bfb48caf73d4615b319ca4d43b424c2a03431d9f"
}
if (-not $Hashes.ContainsKey($Platform)) {
    throw "Unknown platform '$Platform'. Choose one of: $($Hashes.Keys -join ', ')"
}

$Root = Split-Path -Parent $PSScriptRoot
$Dest = Join-Path $Root "vendor/pdfium/$Platform"
$Library = switch -Wildcard ($Platform) {
    "win-*"   { Join-Path $Dest "bin/pdfium.dll" }
    "mac-*"   { Join-Path $Dest "lib/libpdfium.dylib" }
    default   { Join-Path $Dest "lib/libpdfium.so" }
}
# Skip only an install of this pinned build; one from an older pin is replaced.
$Stamp = "bblanchon/pdfium-binaries $Tag ($Platform)"
$StampFile = Join-Path $Dest "VERSION.txt"
if ((Test-Path $Library) -and (Test-Path $StampFile) -and ((Get-Content -Raw $StampFile).Trim() -eq $Stamp) -and -not $Force) {
    Write-Host "PDFium $Tag already present: $Library"
    exit 0
}

$Work = Join-Path ([System.IO.Path]::GetTempPath()) ("nuprint-pdfium-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $Work | Out-Null
try {
    $Archive = Join-Path $Work "pdfium.tgz"
    $Url = "https://github.com/bblanchon/pdfium-binaries/releases/download/$Tag/pdfium-$Platform.tgz"
    Write-Host "Downloading $Url"
    Invoke-WebRequest -Uri $Url -OutFile $Archive -UseBasicParsing

    $Actual = (Get-FileHash -Algorithm SHA256 $Archive).Hash.ToLowerInvariant()
    if ($Actual -ne $Hashes[$Platform]) {
        throw "SHA-256 mismatch for pdfium-$Platform.tgz: expected $($Hashes[$Platform]) but got $Actual"
    }

    $Extract = Join-Path $Work "extract"
    New-Item -ItemType Directory -Path $Extract | Out-Null
    # Prefer the Windows bsdtar: GNU tar (e.g. from Git Bash) treats "C:\..." as a remote host.
    $Tar = Join-Path $env:SystemRoot "System32/tar.exe"
    if (-not (Test-Path $Tar)) { $Tar = "tar" }
    & $Tar -xzf $Archive -C $Extract
    if ($LASTEXITCODE -ne 0) { throw "tar failed with exit code $LASTEXITCODE" }

    if (Test-Path $Dest) { Remove-Item -Recurse -Force $Dest }
    New-Item -ItemType Directory -Path (Split-Path -Parent $Dest) -Force | Out-Null
    Move-Item $Extract $Dest
    Set-Content -Path $StampFile -Value $Stamp
    if (-not (Test-Path $Library)) { throw "Expected library not found after extraction: $Library" }
    Write-Host "PDFium $Tag installed: $Library"
}
finally {
    Remove-Item -Recurse -Force $Work -ErrorAction SilentlyContinue
}
