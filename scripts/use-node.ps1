param(
  [string]$NodeVersion = "v20.18.1"
)

$toolsDir = Join-Path (Get-Location) ".tools"
$nodeDir = Join-Path $toolsDir "node-$NodeVersion-win-x64"
$binDir = $nodeDir

if (-not (Test-Path $binDir)) {
  Write-Host "Node not found at $binDir"
  Write-Host "Run scripts/install-node.ps1 first."
  exit 1
}

$env:PATH = "$binDir;$env:PATH"
Write-Host "Temporary PATH updated for this session."
Write-Host "node: $(node --version)"
Write-Host "npm: $(npm --version)"
