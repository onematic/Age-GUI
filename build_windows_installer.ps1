# build_windows_installer.ps1
# Construye el MSI de Age-GUI utilizando WiX Toolset 7
# Ejecutar previamente build_windows.ps1

$ErrorActionPreference = "Stop"

$AppName = "Age-GUI"
$BinaryName = "age-gui"

# Directorio del proyecto
Set-Location $PSScriptRoot

# Obtener version desde Cargo.toml
$Version = (
    Select-String -Path "Cargo.toml" `
        -Pattern '^\s*version\s*=\s*"([^"]+)"' |
    Select-Object -First 1
).Matches.Groups[1].Value

$DistDir = Join-Path $PSScriptRoot "dist\Age-GUI"
$OutputDir = Join-Path $PSScriptRoot "dist"

$ExeFile = Join-Path $DistDir "$BinaryName.exe"
$ManualFile = Join-Path $DistDir "MANUAL_DE_USO.md"
$AssetsDir = Join-Path $DistDir "assets"

$WxsFile = Join-Path $OutputDir "Age-GUI.wxs"
$MsiFile = Join-Path $OutputDir "$AppName-$Version.msi"

Write-Host "==> Preparando instalador de $AppName v$Version" `
    -ForegroundColor Cyan

# Comprobar ejecutable
if (-not (Test-Path $ExeFile)) {
    throw "No existe $ExeFile. Ejecuta primero build_windows.ps1"
}

# Comprobar recursos
if (-not (Test-Path $AssetsDir)) {
    throw "No existe el directorio de recursos: $AssetsDir"
}

# Detectar WiX
$WixCmd = Get-Command wix.exe -ErrorAction SilentlyContinue

if (-not $WixCmd) {
    throw "WiX Toolset no está instalado o no está en PATH."
}

Write-Host "WiX Toolset encontrado:" -ForegroundColor Green
& $WixCmd.Source --version

# Crear carpeta dist si no existe
New-Item -ItemType Directory -Force -Path $OutputDir |
    Out-Null

# Documento opcional
$ManualComponent = ""

if (Test-Path $ManualFile) {
    $ManualComponent = @"
      <Component Id="Manual" Guid="*">
        <File Source="$ManualFile" KeyPath="yes" />
      </Component>
"@
}

# Eliminar archivos residuales de macOS
Write-Host "Limpiando archivos de macOS..." -ForegroundColor Cyan

$BasuraMac = Get-ChildItem -LiteralPath $DistDir -Recurse -Force |
    Where-Object {
        $_.Name -like "._*" -or
        $_.Name -eq ".DS_Store" -or
        $_.Name -eq "__MACOSX"
    }

$BasuraMac |
    Sort-Object FullName -Descending |
    Remove-Item -Recurse -Force

Write-Host "Archivos residuales eliminados: $($BasuraMac.Count)"

# Generar archivo WiX 7
$WxsContent = @"
<?xml version="1.0" encoding="UTF-8"?>

<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">

  <Package
      Name="$AppName"
      Manufacturer="Age-GUI"
      Version="$Version"
      Language="1034"
      Scope="perMachine"
      UpgradeCode="A1B2C3D4-E5F6-7890-ABCD-EF1234567890">

    <MajorUpgrade
        DowngradeErrorMessage="Ya existe una versión más reciente instalada." />

    <MediaTemplate EmbedCab="yes" />

    <StandardDirectory Id="ProgramFiles64Folder">
      <Directory Id="INSTALLFOLDER" Name="$AppName" />
    </StandardDirectory>

    <StandardDirectory Id="ProgramMenuFolder" />

    <Feature Id="MainFeature" Title="$AppName" Level="1">
      <ComponentGroupRef Id="AppFiles" />
    </Feature>

  </Package>

  <Fragment>

    <ComponentGroup Id="AppFiles" Directory="INSTALLFOLDER">

      <Component Id="MainExecutable" Guid="*">

        <File
            Id="AgeGuiExe"
            Source="$ExeFile"
            KeyPath="yes" />

        <Shortcut
            Id="StartMenuShortcut"
            Directory="ProgramMenuFolder"
            Name="$AppName"
            Description="Cifrado de archivos con age"
            Target="[#AgeGuiExe]"
            WorkingDirectory="INSTALLFOLDER" />

      </Component>

$ManualComponent

        <Files
            Directory="INSTALLFOLDER"
            Subdirectory="assets"
            Include="$AssetsDir\**">
        </Files>

    </ComponentGroup>

  </Fragment>

</Wix>
"@

# Guardar XML en UTF-8
$Utf8 = New-Object System.Text.UTF8Encoding($true)

[System.IO.File]::WriteAllText(
    $WxsFile,
    $WxsContent,
    $Utf8
)

Write-Host "Archivo WiX generado: $WxsFile" `
    -ForegroundColor Cyan

# Compilar MSI
Write-Host "==> Construyendo MSI..." `
    -ForegroundColor Cyan

& $WixCmd.Source build $WxsFile -arch x64 -o $MsiFile

if ($LASTEXITCODE -ne 0) {
    throw "Error al construir el MSI con WiX."
}

if (-not (Test-Path $MsiFile)) {
    throw "WiX no generó el archivo MSI esperado."
}

Write-Host ""
Write-Host "========================================" `
    -ForegroundColor Green
Write-Host " INSTALADOR MSI GENERADO" `
    -ForegroundColor Green
Write-Host "========================================" `
    -ForegroundColor Green

Write-Host "Archivo: $MsiFile"
Write-Host "Version: $Version"