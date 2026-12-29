# Build into a new, disposable directory. Never install or replace stable Velocity.
param([switch]$SmokeTest)
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$out=Join-Path $PSScriptRoot 'out'
if (Test-Path $out) { throw 'An out folder already exists. Move it before building again.' }
if (Test-Path '../../browser/ui/index.html') {
    node prepare.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Unable to prepare shared UI' }
    node test.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Policy tests failed' }
}
if (!(Test-Path 'app/generated/domains.json')) { throw 'Missing generated assets.' }
$zip=Join-Path ([IO.Path]::GetTempPath()) ("electron-" + [guid]::NewGuid() + ".zip")
try {
    $ProgressPreference='SilentlyContinue'
    Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/electron/electron/releases/download/v45.8.2/electron-v45.8.2-win32-x64.zip' -OutFile $zip
    $expected='995589212d0daceb6e37e828dcc565765c343aba9bf2b7acbc4f912c8b1be3b3'
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) { throw 'Unexpected Electron runtime hash.' }
    Expand-Archive -LiteralPath $zip -DestinationPath $out
} finally { if (Test-Path $zip) { Remove-Item -LiteralPath $zip } }
if ($SmokeTest) {
    $env:VELOCITY_LAB_REPORT=Join-Path $PSScriptRoot 'smoke-result.txt'
    $proc=Start-Process -FilePath "$out\electron.exe" -ArgumentList 'smoke.cjs' -WorkingDirectory $PSScriptRoot -PassThru
    if (!$proc.WaitForExit(75000)) { $proc.Kill(); throw 'Smoke test timed out' }
    if (!(Test-Path $env:VELOCITY_LAB_REPORT)) {throw "Electron exited without a smoke-test result (exit $($proc.ExitCode))." }
    $result=Get-Content -Raw $env:VELOCITY_LAB_REPORT
    Write-Host $result
    if ($proc.ExitCode -ne 0 -or !$result.StartsWith('Passed ')) {throw 'Smoke test failed'}
}
Copy-Item -LiteralPath 'app' -Destination "$out\resources\app" -Recurse
Rename-Item -LiteralPath "$out\electron.exe" -NewName 'Velocity Chromium Lab.exe'
Copy-Item -LiteralPath 'README.md' -Destination $out
Write-Host "Built $out\Velocity Chromium Lab.exe"
