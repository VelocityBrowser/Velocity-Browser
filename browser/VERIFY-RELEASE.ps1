param([Parameter(Mandatory=$true)][string]$Path)
$ErrorActionPreference = 'Stop'
# Check an exact build output without executing it. Only enable protection on
# an ephemeral GitHub-hosted runner; never weaken its security configuration.
$full = (Resolve-Path -LiteralPath $Path).Path
$beforeHash = (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash
$status = Get-MpComputerStatus
if (!$status.AMServiceEnabled -or !$status.AntivirusEnabled -or !$status.RealTimeProtectionEnabled -or !$status.BehaviorMonitorEnabled) {
    if ($env:GITHUB_ACTIONS -eq 'true' -and $env:RUNNER_ENVIRONMENT -eq 'github-hosted') {
        Write-Host 'Attempting to enable Microsoft Defender protection on this temporary hosted runner.'
        # Use supported Defender commands only. If service or policy prevents
        # activation, stop; do not override policy or scan results.
        if ((Get-Service -Name WinDefend).Status -ne 'Running') {
            Start-Service -Name WinDefend
        }
        Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false
        $status = Get-MpComputerStatus
    }
    if (!$status.AMServiceEnabled -or !$status.AntivirusEnabled -or !$status.RealTimeProtectionEnabled -or !$status.BehaviorMonitorEnabled) {
        throw 'Microsoft Defender is not fully active on this runner. Release verification requires an authorized Windows scan runner.'
    }
}
# GitHub Windows 11 ARM runners have Defender but their normal signature update
# may fail. Use only the official Microsoft-signed ARM definition package on
# disposable hosted ARM runners. Do not bypass any protection or trust check.
$hosted = $env:GITHUB_ACTIONS -eq 'true' -and $env:RUNNER_ENVIRONMENT -eq 'github-hosted'
if ($hosted -and $env:RUNNER_ARCH -eq 'ARM64') {
    $update = Join-Path $env:RUNNER_TEMP ("velocity-defender-update-" + [guid]::NewGuid().ToString('N') + ".exe")
    try {
        Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/?LinkID=121721&arch=arm64' -OutFile $update
        $sig = Get-AuthenticodeSignature -LiteralPath $update
        if ($sig.Status -ne 'Valid' -or !$sig.SignerCertificate -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation(?:,|$)') {
            throw 'Microsoft security intelligence update signature invalid.'
        }
        $proc = Start-Process -FilePath $update -Wait -PassThru
        if ($proc.ExitCode -ne 0) { throw 'Microsoft security intelligence update failed.' }
    } finally {
        Remove-Item -LiteralPath $update -ErrorAction SilentlyContinue
    }
    # Stock hosted ARM images exclude entire drives. Remove only those known
    # exclusions to strengthen protection on the temporary runner; never add
    # exclusions or alter a persistent/self-hosted machine.
    $prefs = Get-MpPreference
    foreach ($excluded in @($prefs.ExclusionPath)) {
        if ($excluded -in @('C:\','D:\')) { Remove-MpPreference -ExclusionPath $excluded }
    }
    Start-Sleep -Seconds 15
} else {
    Update-MpSignature
}
$status = Get-MpComputerStatus
if (!$status.AMServiceEnabled -or !$status.AntivirusEnabled -or !$status.RealTimeProtectionEnabled -or !$status.BehaviorMonitorEnabled) {
    throw 'Defender protections are not fully active after updating.'
}
$prefs = Get-MpPreference
if (@($prefs.ExclusionPath | Where-Object { $_ }).Count -gt 0 -or @($prefs.ExclusionExtension | Where-Object { $_ }).Count -gt 0 -or @($prefs.ExclusionProcess | Where-Object { $_ }).Count -gt 0) {
    throw 'Defender scan exclusions remain. Release verification requires fully covered scanning.'
}
if ($null -eq $status.AntivirusSignatureLastUpdated -or $status.AntivirusSignatureLastUpdated -lt (Get-Date).AddDays(-2)) {
    throw 'Microsoft Defender security intelligence is unavailable or stale.'
}
Write-Host "Verifying $full (SHA-256 $beforeHash); Defender intelligence $($status.AntivirusSignatureVersion)"
$platform = Join-Path $env:ProgramData 'Microsoft\Windows Defender\Platform'
$scanner = Get-ChildItem -LiteralPath $platform -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'MpCmdRun.exe' } |
    Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
if (!$scanner) { $scanner = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe' }
if (!(Test-Path -LiteralPath $scanner -PathType Leaf)) { throw 'Microsoft Defender scanner is unavailable.' }
# Microsoft documents CheckExclusion exit 1 as not excluded; also require the
# explicit positive coverage message instead of accepting an arbitrary error.
$coverage = & $scanner -CheckExclusion -Path $full 2>&1
$coverageCode = $LASTEXITCODE
$coverage | Write-Host
if ($coverageCode -ne 1 -or ($coverage -join "`n") -notmatch '(?i)\bis not excluded\b') {
    throw 'Defender could not confirm the exact file is covered by scanning.'
}
$started = (Get-Date).AddMinutes(-1)
$scanOutput = & $scanner -Scan -ScanType 3 -File $full 2>&1
$scanCode = $LASTEXITCODE
$scanOutput | Write-Host
if ($scanCode -ne 0 -or ($scanOutput -join "`n") -match '(?i)\bskipped\b|\bexcluded\b|\bnot scanned\b' -or ($scanOutput -join "`n") -notmatch '(?i)\bfound no threats\b') {
    throw "Microsoft Defender scan failed, was skipped, detected a threat, or returned no clean verdict ($scanCode)."
}
$status = Get-MpComputerStatus
if (!$status.AMServiceEnabled -or !$status.AntivirusEnabled -or !$status.RealTimeProtectionEnabled -or !$status.BehaviorMonitorEnabled) { throw 'Defender protection changed during scanning.' }
# Exit code zero may mean a threat was remediated; require the original bytes
# and check detection records from the scan period as well.
$hits = @(Get-MpThreatDetection | Where-Object { $_.InitialDetectionTime -ge $started -or @($_.Resources | Where-Object { "$_".IndexOf($full,[StringComparison]::OrdinalIgnoreCase) -ge 0 }).Count -gt 0 })
if ($hits.Count -gt 0) { throw 'Microsoft Defender reported a detection; investigate before distributing.' }
if (!(Test-Path -LiteralPath $full -PathType Leaf) -or (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash -ne $beforeHash) {
    throw 'The original executable is missing or changed after the scan.'
}
Write-Host "Defender custom scan completed; original SHA-256 $beforeHash. This is not a behavioral analysis or safety certification."
