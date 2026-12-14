param([Parameter(Mandatory=$true)][string]$Version,[string]$PublicVersion)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if ($Version -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') { throw 'Internal build must be MAJOR.MINOR.PATCH' }
$old = [regex]::Match((Get-Content Cargo.toml -Raw),'(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$old -or [version]$Version -le [version]$old) { throw 'Choose an internal build newer than the current build' }
$oldPublic=(Get-Content PUBLIC-VERSION -Raw).Trim()
function Normalize-Public([string]$Label) {
  if ($Label -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)(\.(0|[1-9]\d*))?$') { throw 'Use public MAJOR.MINOR or MAJOR.MINOR.PATCH' }
  if (($Label -split '\.').Count -eq 2) { return [version]"$Label.0" }
  return [version]$Label
}
$previous=Normalize-Public $oldPublic
if (!$PublicVersion) { $PublicVersion="$($previous.Major).$($previous.Minor).$($previous.Build+1)" }
$next=Normalize-Public $PublicVersion
if ($next -le $previous) { throw 'Choose a newer public version' }
foreach($file in 'Cargo.toml','installer/Velocity.iss') {
  $path=Join-Path $PSScriptRoot $file
  [IO.File]::WriteAllText($path,[IO.File]::ReadAllText($path).Replace($old,$Version),[Text.UTF8Encoding]::new($false))
}
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'PUBLIC-VERSION'),($PublicVersion + [Environment]::NewLine),[Text.UTF8Encoding]::new($false))
Write-Host "Public version v$PublicVersion; internal build $Version. Set the release-notes heading to '# Velocity v$PublicVersion', then open a pull request."
