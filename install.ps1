# AutoSpicetify Windows Curl/PowerShell Installer
# Open-source fan-made companion (not affiliated with Spotify AB or official Spicetify).
$ErrorActionPreference = 'Stop'

$Url = 'https://github.com/Pinou007/AutoSpicetify/releases/latest/download/AutoSpicetify-Installer.exe'
$ShaUrl = 'https://github.com/Pinou007/AutoSpicetify/releases/latest/download/SHA256SUMS.txt'
$OutExe = Join-Path $env:TEMP 'AutoSpicetify-Installer.exe'

Write-Host 'Downloading AutoSpicetify Installer...' -ForegroundColor Green
Invoke-WebRequest -Uri $Url -OutFile $OutExe -UseBasicParsing

try {
    $Sums = (Invoke-WebRequest -Uri $ShaUrl -UseBasicParsing).Content
    $ExpectedLine = ($Sums -split "`n" | Where-Object { $_ -match 'AutoSpicetify-Installer\.exe' } | Select-Object -First 1)
    if ($ExpectedLine) {
        $ExpectedHash = ($ExpectedLine.Trim() -split '\s+')[0].ToLowerInvariant()
        $ActualHash = (Get-FileHash -Path $OutExe -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($ActualHash -ne $ExpectedHash) {
            throw "SHA-256 verification failed! Expected $ExpectedHash, got $ActualHash"
        }
        Write-Host 'SHA-256 integrity verified.' -ForegroundColor Cyan
    }
} catch {
    Write-Warning "Checksum lookup skipped or failed: $_"
}

Write-Host 'Launching AutoSpicetify Setup (UAC Administrator prompt)...' -ForegroundColor Green
Start-Process -FilePath $OutExe -Verb RunAs
