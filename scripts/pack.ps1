param(
    [string]$Rcedit = "$env:TEMP\opencode\rcedit-x64.exe"
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    $selfContained = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
    $env:Path = "$env:USERPROFILE\.cargo\bin;$selfContained;$env:Path"

    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    if (-not (Test-Path $Rcedit)) {
        New-Item -ItemType Directory -Force (Split-Path $Rcedit) | Out-Null
        Invoke-WebRequest -Uri "https://github.com/electron/rcedit/releases/latest/download/rcedit-x64.exe" -OutFile $Rcedit -UseBasicParsing
    }

    $exe = Join-Path $root 'target\release\cloq.exe'
    $version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' |
        Select-Object -First 1).Matches[0].Groups[1].Value
    if (-not $version) { throw "Cargo.toml icinde surum bulunamadi" }
    $parts = @($version.Split('.'))
    while ($parts.Count -lt 4) { $parts += '0' }
    $fileVersion = ($parts[0..3] -join '.')
    & $Rcedit $exe `
        --set-icon (Join-Path $root 'assets\icon.ico') `
        --set-version-string 'ProductName' 'Cloq' `
        --set-version-string 'FileDescription' 'Cloq - geri sayim, kronometre ve saat' `
        --set-version-string 'OriginalFilename' 'Cloq.exe' `
        --set-version-string 'CompanyName' 'Cloq' `
        --set-file-version $fileVersion `
        --set-product-version $fileVersion
    if ($LASTEXITCODE -ne 0) { throw "rcedit failed" }

    $dist = Join-Path $root 'dist'
    if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
    New-Item -ItemType Directory -Path $dist | Out-Null
    Copy-Item $exe (Join-Path $dist 'Cloq.exe')
    Copy-Item (Join-Path $root 'packaging\OKUBENI.txt') (Join-Path $dist 'OKUBENI.txt')

    $lic = Join-Path $dist 'LISANSLAR'
    New-Item -ItemType Directory -Path $lic | Out-Null
    Copy-Item (Join-Path $root 'assets\OFL-Barlow.txt') (Join-Path $lic 'Barlow-OFL.txt')
    Copy-Item (Join-Path $root 'assets\OFL-IBMPlexMono.txt') (Join-Path $lic 'IBM-Plex-Mono-OFL.txt')

    Get-ChildItem $dist -Recurse -File | Select-Object FullName, Length
}
finally {
    Pop-Location
}
