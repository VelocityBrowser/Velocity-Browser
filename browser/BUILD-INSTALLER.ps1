param([string]$Repository = $env:VELOCITY_RELEASE_REPO)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if ($Repository) {
  if ($Repository -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$' -or ($Repository.Split('/') | Where-Object { $_ -in '.', '..' })) { throw 'Use owner/repository for the update channel.' }
  $env:VELOCITY_RELEASE_REPO = $Repository
} else { Write-Warning 'No release repository configured. This installer will not receive updates.' }
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$version) { throw 'Version not found.' }
$iscc = @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 7\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (!$iscc) { $cmd=Get-Command ISCC.exe -ErrorAction SilentlyContinue; if ($cmd) { $iscc=$cmd.Source } }
if (!$iscc) { throw 'Install Inno Setup 6 or 7 from https://jrsoftware.org/isinfo.php and retry.' }
if (!(Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust and the MSVC build tools first.' }
# Generate a lockfile for local source-only builds, then use it for both commands.
if (!(Test-Path Cargo.lock)) {
  cargo generate-lockfile
  if ($LASTEXITCODE -ne 0) { throw 'Cargo dependency resolution failed.' }
}
# Tests share the optimized dependency artifacts with the release build.
# Tests fail the release rather than publishing a broken build.
cargo test --release --locked --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'Rust tests failed.' }
cargo build --release --locked --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/x86_64-pc-windows-msvc/release/velocity-browser.exe dist/Velocity.exe -Force
& $iscc "/DAppVersion=$version" installer/Velocity.iss
if ($LASTEXITCODE -ne 0) { throw 'Installer build failed.' }
Get-FileHash dist/Velocity-Setup.exe -Algorithm SHA256 | Format-List
Write-Host 'Created dist\Velocity-Setup.exe'
