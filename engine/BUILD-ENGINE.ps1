param(
    [switch]$PrepareOnly,
    [switch]$SkipBootstrap,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot '.work')
)
$ErrorActionPreference = 'Stop'
$lock = Get-Content (Join-Path $PSScriptRoot 'servo.lock.json') -Raw | ConvertFrom-Json
function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed ($LASTEXITCODE)." }
}
foreach ($tool in @('git','python')) {
    if (!(Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Install $tool first." }
}
if (!$PrepareOnly) {
    foreach ($tool in @('uv','cargo','rustup')) {
        if (!(Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Install $tool first; see engine/README.md." }
    }
}
$work = [IO.Path]::GetFullPath($WorkDirectory)
New-Item -ItemType Directory -Force $work | Out-Null
$source = Join-Path $work "servo-$($lock.tag)"
if (!(Test-Path $source)) {
    Invoke-Checked git @('init', $source)
    Invoke-Checked git @('-C',$source,'config','core.autocrlf','false')
    Invoke-Checked git @('-C',$source,'remote','add','origin',$lock.repository)
    Invoke-Checked git @('-C',$source,'fetch','--depth=1','origin',"refs/tags/$($lock.tag)")
    Invoke-Checked git @('-C',$source,'checkout','--detach',$lock.commit)
}
$actual = (& git -C $source rev-parse HEAD)
if ($LASTEXITCODE -ne 0 -or $actual -cne $lock.commit) { throw 'Wrong or incomplete Servo checkout. Choose a new WorkDirectory; existing files will not be reset.' }
Invoke-Checked python @((Join-Path $PSScriptRoot 'prepare.py'),$source)
if ($PrepareOnly) { Write-Host "Prepared source: $source"; return }
Push-Location $source
try {
    if (!$SkipBootstrap) { Invoke-Checked '.\mach' @('bootstrap') }
    Invoke-Checked '.\mach' @('build','--locked','--profile','release')
    Invoke-Checked '.\mach' @('package','--profile','release')
    $package = Join-Path $source 'target\release\msi\ServoShell.zip'
    if (!(Test-Path $package)) { throw "Expected packaged Servo ZIP not found: $package" }
    $dist = Join-Path $PSScriptRoot 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    $out = Join-Path $dist 'Velocity-Engine-Experimental-Windows-x64.zip'
    Copy-Item -LiteralPath $package -Destination $out -Force
    Get-FileHash -LiteralPath $out -Algorithm SHA256 | Format-List
    Write-Host "Experimental package: $out"
} finally { Pop-Location }
