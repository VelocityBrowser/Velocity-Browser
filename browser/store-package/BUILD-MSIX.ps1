[CmdletBinding()]
param(
    [switch]$ValidationOnly,
    [string]$PackageName = $env:VELOCITY_STORE_PACKAGE_NAME,
    [string]$Publisher = $env:VELOCITY_STORE_PUBLISHER,
    [string]$DisplayName = $env:VELOCITY_STORE_DISPLAY_NAME,
    [string]$PublisherDisplayName = $env:VELOCITY_STORE_PUBLISHER_DISPLAY_NAME
)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if ($ValidationOnly) {
    $PackageName = 'VelocityBrowser.StoreValidation'
    $Publisher = 'CN=VelocityStoreValidation'
    $DisplayName = 'Velocity Browser (validation only)'
    $PublisherDisplayName = 'Validation only'
} else {
    if ([string]::IsNullOrWhiteSpace($PackageName) -or [string]::IsNullOrWhiteSpace($Publisher) -or [string]::IsNullOrWhiteSpace($DisplayName) -or [string]::IsNullOrWhiteSpace($PublisherDisplayName)) {
        throw 'All four Partner Center product identity values are required. Use -ValidationOnly to test without a real identity.'
    }
    if ($PackageName -eq 'VelocityBrowser.StoreValidation' -or $Publisher -eq 'CN=VelocityStoreValidation') { throw 'Validation identity cannot be used for submission.' }
}
if ($PackageName -cnotmatch '^[A-Za-z0-9][A-Za-z0-9.-]{2,49}$') { throw 'Invalid package identity name.' }
if ($Publisher -notmatch '^CN=') { throw 'Copy the exact publisher identity from Partner Center.' }
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$version -or ($version.Split('.') | Where-Object { [int]$_ -gt 65535 })) { throw 'Invalid package version.' }
# MSIX Store revision must be zero. Internal build version is monotonically increasing.
$msixVersion = "$version.0"
# Build a distinct executable: no GitHub update channel, even if present in CI.
$env:VELOCITY_RELEASE_REPO = ''
$env:VELOCITY_UPDATE_SIGNER_SHA256 = ''
if (!(Test-Path Cargo.lock)) {
    cargo generate-lockfile
    if ($LASTEXITCODE -ne 0) { throw 'Cargo lockfile generation failed.' }
}
& (Join-Path (Get-Location).Path 'FETCH-SITE-ICONS.ps1')
cargo test --release --locked --target x86_64-pc-windows-msvc --features microsoft-store
if ($LASTEXITCODE -ne 0) { throw 'Store edition tests failed.' }
cargo build --release --locked --target x86_64-pc-windows-msvc --features microsoft-store
if ($LASTEXITCODE -ne 0) { throw 'Store edition compilation failed.' }
$work = Join-Path ([IO.Path]::GetTempPath()) ("velocity-store-" + [guid]::NewGuid().ToString('N'))
$staging = Join-Path $work 'package'
$unpacked = Join-Path $work 'unpacked'
$assets = Join-Path $staging 'Assets'
$dest = Join-Path (Get-Location).Path 'dist-store'
try {
    New-Item -ItemType Directory -Force $assets, $dest | Out-Null
    Copy-Item -LiteralPath 'target/x86_64-pc-windows-msvc/release/velocity-browser.exe' -Destination (Join-Path $staging 'Velocity.exe')
    Copy-Item -LiteralPath '../LICENSE' -Destination (Join-Path $staging 'LICENSE.txt')
    [xml]$manifest = Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw
    $manifest.Package.Identity.Name = $PackageName
    $manifest.Package.Identity.Publisher = $Publisher
    $manifest.Package.Identity.Version = $msixVersion
    $manifest.Package.Properties.DisplayName = $DisplayName
    $manifest.Package.Properties.PublisherDisplayName = $PublisherDisplayName
    $manifest.Package.Applications.Application.VisualElements.DisplayName = $DisplayName
    $manifest.Save((Join-Path $staging 'AppxManifest.xml'))
    # Generate Store logos from the existing Velocity artwork, not placeholder art.
    # Target-size unplated assets let Windows use the logo's own alpha on taskbar,
    # Start search, Alt+Tab and other shell surfaces rather than an accent tile.
    Add-Type -AssemblyName System.Drawing
    $source = [System.Drawing.Image]::FromFile((Resolve-Path 'assets/velocity.png').Path)
    $logos = @(@{Name='StoreLogo.png';Size=50},@{Name='Square44x44Logo.png';Size=44},@{Name='Square150x150Logo.png';Size=150})
    $targetSizes = @(16,20,24,30,32,36,40,44,48,60,64,72,80,96,256)
    foreach ($n in $targetSizes) {
        $logos += @{Name="Square44x44Logo.targetsize-${n}_altform-unplated.png";Size=$n}
        $logos += @{Name="Square44x44Logo.targetsize-${n}_altform-lightunplated.png";Size=$n}
        $logos += @{Name="Square44x44Logo.targetsize-${n}.png";Size=$n}
    }
    try {
        foreach ($logo in $logos) {
            $n = [int]$logo.Size
            $bitmap = [System.Drawing.Bitmap]::new($n,$n,[System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
            $g = [System.Drawing.Graphics]::FromImage($bitmap)
            try {
                $g.Clear([System.Drawing.Color]::Transparent)
                $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
                $g.DrawImage($source,0,0,$n,$n)
                if ($bitmap.GetPixel(0,0).A -ne 0) { throw "Expected transparent logo corner: $($logo.Name)" }
                $bitmap.Save((Join-Path $assets $logo.Name),[System.Drawing.Imaging.ImageFormat]::Png)
            } finally { $g.Dispose(); $bitmap.Dispose() }
        }
    } finally { $source.Dispose() }
    $makeappx = Get-ChildItem -Path (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin') -Filter 'makeappx.exe' -Recurse -File |
        Where-Object { $_.Directory.Name -eq 'x64' } | Sort-Object { try { [version]$_.Directory.Parent.Name } catch { [version]'0.0' } } -Descending | Select-Object -First 1
    if (!$makeappx) { throw 'Windows SDK MakeAppx.exe not found.' }
    # MakeAppx alone does not index target-size candidates. Generate a PRI so
    # Windows actually resolves the unplated icon variants from the manifest.
    $makepri = Join-Path $makeappx.Directory.FullName 'makepri.exe'
    if (!(Test-Path -LiteralPath $makepri)) { throw 'Windows SDK MakePri.exe not found.' }
    $priConfig = Join-Path $work 'priconfig.xml'
    $priFile = Join-Path $staging 'resources.pri'
    & $makepri createconfig /cf $priConfig /dq en-GB
    if ($LASTEXITCODE -ne 0) { throw 'PRI configuration generation failed.' }
    & $makepri new /pr $staging /cf $priConfig /of $priFile
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $priFile)) { throw 'Store icon resource indexing failed.' }
    $label = if ($ValidationOnly) { 'Validation-Only' } else { 'Submission' }
    $out = Join-Path $dest "Velocity-$label-$msixVersion-x64.msix"
    & $makeappx.FullName pack /d $staging /p $out /o
    if ($LASTEXITCODE -ne 0) { throw 'MSIX packaging or manifest validation failed.' }
    & $makeappx.FullName unpack /p $out /d $unpacked /o
    if ($LASTEXITCODE -ne 0) { throw 'MSIX round-trip validation failed.' }
    $expected = (Get-FileHash (Join-Path $staging 'Velocity.exe') -Algorithm SHA256).Hash
    if ((Get-FileHash (Join-Path $unpacked 'Velocity.exe') -Algorithm SHA256).Hash -ne $expected) { throw 'Packaged executable hash mismatch.' }
    [xml]$packed = Get-Content (Join-Path $unpacked 'AppxManifest.xml') -Raw
    if ($packed.Package.Identity.Name -cne $PackageName -or $packed.Package.Identity.Publisher -cne $Publisher -or $packed.Package.Identity.Version -cne $msixVersion) { throw 'Packaged identity mismatch.' }
    if ($packed.Package.Applications.Application.VisualElements.BackgroundColor -ne 'transparent') { throw 'Store icon background must remain transparent.' }
    if (!(Test-Path -LiteralPath (Join-Path $unpacked 'resources.pri'))) { throw 'Packaged icon resource index missing.' }
    foreach ($logo in $logos) {
        $iconPath = Join-Path (Join-Path $unpacked 'Assets') $logo.Name
        if (!(Test-Path -LiteralPath $iconPath)) { throw "Packaged icon missing: $($logo.Name)" }
        $icon = [System.Drawing.Bitmap]::new($iconPath)
        try {
            if ($icon.Width -ne $logo.Size -or $icon.Height -ne $logo.Size -or $icon.GetPixel(0,0).A -ne 0) { throw "Packaged icon dimensions/alpha invalid: $($logo.Name)" }
        } finally { $icon.Dispose() }
    }
    Get-FileHash $out -Algorithm SHA256 | Format-List
    Write-Host "Created unsigned MSIX: $out"
    if ($ValidationOnly) { Write-Host 'Validation only: not a Store submission package and not intended for public installation.' }
    else { Write-Host 'Requires Store certification and Store signing; do not distribute this unsigned package as an installer.' }
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
