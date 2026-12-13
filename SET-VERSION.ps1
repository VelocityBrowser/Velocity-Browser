param([Parameter(Mandatory=$true)][string]$Version)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if ($Version -notmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') { throw 'Use MAJOR.MINOR.PATCH' }
$old = [regex]::Match((Get-Content Cargo.toml -Raw),'(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$old -or [version]$Version -le [version]$old) { throw 'Choose a version newer than the current version' }
foreach($file in 'Cargo.toml','src/main.rs','ui/index.html','installer/Velocity.iss') {
  $path=Join-Path $PSScriptRoot $file
  [IO.File]::WriteAllText($path,[IO.File]::ReadAllText($path).Replace($old,$Version),[Text.UTF8Encoding]::new($false))
}
Write-Host "Updated version $old to $Version. Now edit RELEASE-NOTES.md, test, commit and tag v$Version."
