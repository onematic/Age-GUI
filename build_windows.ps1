# build_windows.ps1
# Empaqueta Age-GUI como distribución portable para Windows (.exe + assets)
# Requisitos: Windows, Rust toolchain (rustup), PowerShell 5.1+

$ErrorActionPreference = "Stop"

$AppName     = "Age-GUI"
$BinaryName  = "age-gui"
$Version     = (Select-String '^version\s*=' Cargo.toml).Line -replace '.*"([^"]+)".*', '$1'
$DistDir     = "dist\$AppName"

Write-Host "==> Compilando en modo release..." -ForegroundColor Cyan
cargo build --release

$Binary = "target\release\$BinaryName.exe"
if (-not (Test-Path $Binary)) {
    Write-Error "Error: no se encontró el binario en $Binary"
    exit 1
}

Write-Host "==> Creando distribución portable en $DistDir..." -ForegroundColor Cyan
if (Test-Path $DistDir) { Remove-Item -Recurse -Force $DistDir }
New-Item -ItemType Directory -Path $DistDir | Out-Null

# Copiar binario
Copy-Item $Binary "$DistDir\$BinaryName.exe"

# Copiar assets y manuales (el programa los busca junto al .exe)
if (Test-Path "assets") {
    Copy-Item -Recurse "assets" "$DistDir\assets"
}
if (Test-Path "MANUAL_DE_USO.md") {
    Copy-Item "MANUAL_DE_USO.md" $DistDir
}
if (Test-Path "MANUAL_DE_USO.pdf") {
    Copy-Item "MANUAL_DE_USO.pdf" $DistDir
}

# Crear un acceso directo simple (opcional, requiere COM)
try {
    $WshShell = New-Object -ComObject WScript.Shell
    $Shortcut = $WshShell.CreateShortcut("$DistDir\$AppName.lnk")
    $Shortcut.TargetPath = "$DistDir\$BinaryName.exe"
    $Shortcut.WorkingDirectory = $DistDir
    $Shortcut.IconLocation = "$DistDir\assets\icon-256.png"
    $Shortcut.Description = "Age-GUI - Cifrado de archivos con age"
    $Shortcut.Save()
} catch {
    Write-Host "Aviso: no se pudo crear el acceso directo (.lnk)." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "==> Distribución portable creada: $DistDir" -ForegroundColor Green
Write-Host ""
Write-Host "Contenido:"
Get-ChildItem $DistDir -Recurse | Select-Object FullName | ForEach-Object { $_.FullName.Replace((Resolve-Path $DistDir).Path, ".") }
Write-Host ""
Write-Host "Para probar: ejecuta .\$DistDir\$BinaryName.exe"
Write-Host ""
Write-Host "Siguiente paso (instalador):"
Write-Host "  .\build_windows_installer.ps1"
Write-Host ""
Write-Host "Listo."
