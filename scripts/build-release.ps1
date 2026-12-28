# Local release build for AvgD (Windows).
# Requires cargo/rustc; Inno Setup (ISCC.exe) and WiX v5 (`dotnet tool install --global wix --version 5.0.2`) are optional —
# without them only the portable ZIP and checksums are produced (GitHub Actions builds all artifacts).
# Usage: pwsh scripts/build-release.ps1 [-Version 1.0.1] [-Snapshot list\Shortpep_17801.xml] [-SkipTests]
param(
  [string]$Version = "1.0.1",
  [string]$Snapshot = "list\Shortpep_17801.xml",
  [switch]$SkipTests
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
if (-not $SkipTests) {
  cargo test --workspace
  if ($LASTEXITCODE -ne 0) { throw "tests failed" }
}
cargo build --release -p avgd
if ($LASTEXITCODE -ne 0) { throw "release build failed" }
& (Join-Path $PSScriptRoot "stage.ps1") -Version $Version -Snapshot $Snapshot

$artifacts = Join-Path $repo "dist\artifacts"
# Inno Setup installer
$iscc = Get-Command iscc.exe -ErrorAction SilentlyContinue
if (-not $iscc) {
  foreach ($p in @("C:\Program Files (x86)\Inno Setup 6\ISCC.exe", "C:\Program Files\Inno Setup 6\ISCC.exe")) {
    if (Test-Path $p) { $iscc = Get-Item $p; break }
  }
}
if ($iscc) {
  $isccPath = if ($iscc.Source) { $iscc.Source } else { $iscc.FullName }
  $src = (Resolve-Path "dist\stage-inno").Path
  $art = (Resolve-Path "dist\artifacts").Path
  & $isccPath "/DAppVersion=$Version" "/DSourceRoot=$src" "/DArtifactsDir=$art" "installer\inno\AvgD.iss"
  if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }
} else {
  Write-Warning "ISCC.exe (Inno Setup) not found - setup.exe skipped"
}
# WiX MSI
$wix = Get-Command wix.exe -ErrorAction SilentlyContinue
if (-not $wix) {
  $cand = Join-Path $env:USERPROFILE ".dotnet\tools\wix.exe"
  if (Test-Path $cand) { $wix = Get-Item $cand }
}
if ($wix) {
  $wixPath = if ($wix.Source) { $wix.Source } else { $wix.FullName }
  $src = (Resolve-Path "dist\stage-msi").Path
  $out = Join-Path (Resolve-Path "dist\artifacts").Path "AvgD-$Version.msi"
  & $wixPath build -arch x64 "-d" "AppVersion=$Version" "-d" "StageDir=$src" "installer\wix\AvgD.wxs" "-o" "$out"
  if ($LASTEXITCODE -ne 0) { throw "wix build failed" }
} else {
  Write-Warning "wix.exe (WiX v5) not found - MSI skipped"
}
# Release notes for latest.json (section of CHANGELOG for this version, or generic text)
$notesFile = Join-Path $repo "dist\notes.md"
if (Test-Path "CHANGELOG.md") {
  $text = Get-Content "CHANGELOG.md" -Raw -Encoding UTF8
  $m = [regex]::Match($text, "(?ms)^## \[$([regex]::Escape($Version))\][^\n]*\n(.*?)(?=^## \[|\z)")
  if ($m.Success) { Set-Content -Path $notesFile -Value $m.Groups[1].Value.Trim() -Encoding UTF8 }
}
python scripts/make_latest.py --version $Version --tag "v$Version" --artifacts-dir dist/artifacts --notes-file dist/notes.md --out-dir dist
Write-Host "Release artifacts are in dist\artifacts (MSI/EXE are built where the tools are installed, e.g. GitHub Actions)."
