# Descarga la DLL precompilada de pdfium para Windows x64
# Fuente: https://github.com/bblanchon/pdfium-binaries
param(
    [string]$Version = "6996"
)

$url = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F$Version/pdfium-win-x64.tgz"
$dest = Join-Path $PSScriptRoot "..\pdfium"

New-Item -ItemType Directory -Force -Path $dest | Out-Null
$tgz = Join-Path $dest "pdfium-win-x64.tgz"

Write-Host "Descargando pdfium v$Version..."
Invoke-WebRequest -Uri $url -OutFile $tgz -UseBasicParsing

Write-Host "Extrayendo..."
tar -xzf $tgz -C $dest

Write-Host "pdfium descargado en $dest"
Write-Host "Archivos disponibles:"
Get-ChildItem $dest -Recurse -File | Select-Object FullName
