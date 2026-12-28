# Stages AvgD release files (seed, installer stages, portable ZIP).
# Usage: pwsh scripts/stage.ps1 -Version 1.0.0 [-Snapshot list\Shortpep_17801.xml] [-ExeDir target\release]
param(
  [string]$Version = "1.0.0",
  [string]$Snapshot = "list\Shortpep_17801.xml",
  [string]$ExeDir = "target\release",
  [switch]$SkipSeed
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
$dist = Join-Path $repo "dist"
$artifacts = Join-Path $dist "artifacts"
New-Item -ItemType Directory -Force -Path $artifacts | Out-Null

$exe = Join-Path $ExeDir "avgd.exe"
$dll = Join-Path $ExeDir "WebView2Loader.dll"
if (-not (Test-Path $exe)) { throw "avgd.exe not found in $ExeDir (build first: cargo build --release -p avgd)" }
if (-not (Test-Path $dll)) { throw "WebView2Loader.dll not found in $ExeDir" }

# 1) Seed database from the NACP snapshot XML.
$seed = Join-Path $dist "seed\registry.db"
if (-not $SkipSeed) {
  if (-not (Test-Path $Snapshot)) { throw "Snapshot XML not found: $Snapshot" }
  New-Item -ItemType Directory -Force -Path (Split-Path -Parent $seed) | Out-Null
  if (Test-Path $seed) { Remove-Item $seed -Force }
  $seedArgs = @("seed-db", "--snapshot", $Snapshot, "--out", $seed)
  $p = Start-Process -FilePath $exe -ArgumentList $seedArgs -Wait -PassThru -NoNewWindow
  if ($p.ExitCode -ne 0) { throw "seed-db failed with exit code $($p.ExitCode)" }
}
if (-not (Test-Path $seed)) { throw "Seed database not found: $seed" }

function New-Stage([string]$name) {
  $dir = Join-Path $dist $name
  if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
  New-Item -ItemType Directory -Force -Path (Join-Path $dir "seed") | Out-Null
  Copy-Item $exe (Join-Path $dir "avgd.exe")
  Copy-Item $dll (Join-Path $dir "WebView2Loader.dll")
  Copy-Item $seed (Join-Path $dir "seed\registry.db")
  Copy-Item "README.md","LICENSE","THIRD_PARTY_NOTICES.md","CHANGELOG.md" $dir
  Copy-Item "docs\USER_GUIDE.md" $dir
  return $dir
}

# Inno Setup stage
$stageInno = New-Stage "stage-inno"
Set-Content -Path (Join-Path $stageInno "install.json") -Value '{"mode":"inno"}' -Encoding ascii -NoNewline
# MSI stage
$stageMsi = New-Stage "stage-msi"
Set-Content -Path (Join-Path $stageMsi "install.json") -Value '{"mode":"msi"}' -Encoding ascii -NoNewline
# Portable stage (no install.json; marker file enables portable mode -> data\ next to exe)
$stagePortable = New-Stage "stage-portable"
Set-Content -Path (Join-Path $stagePortable "avgd.portable") -Value "portable" -Encoding ascii -NoNewline

$zip = Join-Path $artifacts "AvgD-$Version-portable.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stagePortable "*") -DestinationPath $zip -CompressionLevel Optimal
Write-Host "Portable ZIP: $zip"
Write-Host "Stages ready: $stageInno | $stageMsi | $stagePortable"
