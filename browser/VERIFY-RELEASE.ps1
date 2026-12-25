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
        # activation, stop; do not modify policy, exclusions, or scan results.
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
Update-MpSignature
$status = Get-MpComputerStatus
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
$started = (Get-Date).AddMinutes(-1)
& $scanner -Scan -ScanType 3 -File $full
if ($LASTEXITCODE -ne 0) { throw "Microsoft Defender scan failed or detected a threat ($LASTEXITCODE)." }
# Exit code zero may mean a threat was remediated; require the original bytes
# and check detection records from the scan period as well.
$hits = @(Get-MpThreatDetection | Where-Object { $_.InitialDetectionTime -ge $started -or @($_.Resources | Where-Object { "$_".IndexOf($full,[StringComparison]::OrdinalIgnoreCase) -ge 0 }).Count -gt 0 })
if ($hits.Count -gt 0) { throw 'Microsoft Defender reported a detection; investigate before distributing.' }
if (!(Test-Path -LiteralPath $full -PathType Leaf) -or (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash -ne $beforeHash) {
    throw 'The original executable is missing or changed after the scan.'
}
Write-Host "Defender custom scan completed; original SHA-256 $beforeHash. This is not a behavioral analysis or safety certification."
