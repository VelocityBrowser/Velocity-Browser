# Snapshot real site favicons at build time, never send browsing history.
# Google favicon service is queried only for these fixed public preset domains.
$ErrorActionPreference = 'Stop'
$domains = @('youtube.com','netflix.com','twitch.tv','spotify.com','google.com','discord.com','github.com','gmail.com','wikipedia.org','reddit.com','roblox.com','maths.sparx-learning.com')
$icons = [ordered]@{}
foreach ($domain in $domains) {
  try {
    $u = 'https://www.google.com/s2/favicons?domain=' + [uri]::EscapeDataString($domain) + '&sz=32'
    $tmp = [System.IO.Path]::GetTempFileName()
    try {
      Invoke-WebRequest -Uri $u -OutFile $tmp -TimeoutSec 8 -MaximumRedirection 3 -ErrorAction Stop
      $bytes = [System.IO.File]::ReadAllBytes($tmp)
      if ($bytes.Length -lt 24 -or $bytes.Length -gt 8800) { throw 'Unexpected favicon size' }
      if ([Convert]::ToHexString($bytes[0..7]) -ne '89504E470D0A1A0A') { throw 'Not a PNG' }
      $icons[$domain] = 'data:image/png;base64,' + [Convert]::ToBase64String($bytes)
      Write-Host "Cached real favicon: $domain"
    } finally { Remove-Item -LiteralPath $tmp -ErrorAction SilentlyContinue }
  } catch { Write-Warning "Favicon unavailable for $domain; use the visited-site icon or generic globe." }
}
$dest = Join-Path $PSScriptRoot 'assets/site-icons.json'
$icons | ConvertTo-Json -Compress | Set-Content -LiteralPath $dest -Encoding utf8NoBOM
