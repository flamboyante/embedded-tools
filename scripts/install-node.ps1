param(
  [string]$NodeVersion = "v20.18.1"
)

$ErrorActionPreference = "Stop"
$nodeZip = "node-$NodeVersion-win-x64.zip"
$nodeUrl = "https://nodejs.org/dist/$NodeVersion/$nodeZip"
$toolsDir = Join-Path (Get-Location) ".tools"
$nodeDir = Join-Path $toolsDir "node-$NodeVersion-win-x64"
$zipPath = Join-Path $toolsDir $nodeZip

New-Item -ItemType Directory -Path $toolsDir -Force | Out-Null

if (Test-Path $nodeDir) {
  Write-Host "Node already exists: $nodeDir"
  exit 0
}

Write-Host "Downloading $nodeUrl"
Invoke-WebRequest -Uri $nodeUrl -OutFile $zipPath
Expand-Archive -Path $zipPath -DestinationPath $toolsDir -Force
Write-Host "Node extracted to $nodeDir"
