# build_windows_installer.ps1
# Genera un instalador MSI o Setup.exe para Age-GUI en Windows
# Requisitos previos: ejecutar primero build_windows.ps1
# Opciones:
#   1. WiX Toolset  (produce .msi)  -> https://wixtoolset.org/
#   2. Inno Setup   (produce setup.exe) -> https://jrsoftware.org/isinfo.php
#   3. cargo-wix    (produce .msi, integra con Cargo)

$ErrorActionPreference = "Stop"

$AppName    = "Age-GUI"
$BinaryName = "age-gui"
$Version    = "0.2.0"
$DistDir    = "dist\$AppName"
$OutputDir  = "dist"

if (-not (Test-Path "$DistDir\$BinaryName.exe")) {
    Write-Error "Error: no se encontró $DistDir\$BinaryName.exe"
    Write-Host "Ejecuta primero: .\build_windows.ps1"
    exit 1
}

Write-Host "==> Preparando instalador de $AppName v$Version" -ForegroundColor Cyan

# ─────────────────────────────────────────────────────────────
# Método 1: cargo-wix (recomendado si está instalado)
# ─────────────────────────────────────────────────────────────
if (Get-Command cargo-wix -ErrorAction SilentlyContinue) {
    Write-Host "Usando cargo-wix..." -ForegroundColor Green
    cargo wix init --force 2>$null
    # Ajustar el main.rs o usar el generador por defecto
    cargo wix --nocapture
    Write-Host "==> MSI generado (busca en target\wix o dist)" -ForegroundColor Green
    exit 0
}

# ─────────────────────────────────────────────────────────────
# Método 2: WiX Toolset (candle + light)
# ─────────────────────────────────────────────────────────────
$candle = Get-Command candle.exe -ErrorAction SilentlyContinue
$light  = Get-Command light.exe  -ErrorAction SilentlyContinue

if ($candle -and $light) {
    Write-Host "Usando WiX Toolset (candle/light)..." -ForegroundColor Green

    $WxsFile = "$OutputDir\Age-GUI.wxs"
    $MsiFile = "$OutputDir\$AppName-$Version.msi"

    # Generar archivo WiX mínimo
    @"
<?xml version="1.0" encoding="UTF-8"?>
<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
  <Product Id="*" Name="$AppName" Language="1033" Version="$Version.0" Manufacturer="Age-GUI" UpgradeCode="A1B2C3D4-E5F6-7890-ABCD-EF1234567890">
    <Package InstallerVersion="200" Compressed="yes" InstallScope="perMachine" />
    <MajorUpgrade DowngradeErrorMessage="A newer version of [ProductName] is already installed." />
    <MediaTemplate EmbedCab="yes" />

    <Directory Id="TARGETDIR" Name="SourceDir">
      <Directory Id="ProgramFilesFolder">
        <Directory Id="INSTALLFOLDER" Name="$AppName">
          <Component Id="MainExecutable" Guid="*">
            <File Id="AgeGuiExe" Source="$DistDir\$BinaryName.exe" KeyPath="yes" />
          </Component>
          <Component Id="ManualMd" Guid="*">
            <File Id="ManualMdFile" Source="$DistDir\MANUAL_DE_USO.md" />
          </Component>
          <Directory Id="AssetsDir" Name="assets">
            <Component Id="AssetsComponent" Guid="*">
              <File Id="Icon256" Source="$DistDir\assets\icon-256.png" />
              <File Id="Icon512" Source="$DistDir\assets\icon-512.png" />
              <Directory Id="I18nDir" Name="i18n">
                <Component Id="I18nComponent" Guid="*">
                  <File Id="EsJson" Source="$DistDir\assets\i18n\es.json" />
                  <File Id="EnJson" Source="$DistDir\assets\i18n\en.json" />
                  <File Id="EoJson" Source="$DistDir\assets\i18n\eo.json" />
                </Component>
              </Directory>
            </Component>
          </Directory>
        </Directory>
      </Directory>
      <Directory Id="ProgramMenuFolder">
        <Directory Id="ApplicationProgramsFolder" Name="$AppName">
          <Component Id="ApplicationShortcut" Guid="*">
            <Shortcut Id="ApplicationStartMenuShortcut"
                      Name="$AppName"
                      Description="Cifrado de archivos con age"
                      Target="[#AgeGuiExe]"
                      WorkingDirectory="INSTALLFOLDER" />
            <RemoveFolder Id="CleanUpShortCut" Directory="ApplicationProgramsFolder" On="uninstall" />
            <RegistryValue Root="HKCU" Key="Software\$AppName" Name="installed" Type="integer" Value="1" KeyPath="yes" />
          </Component>
        </Directory>
      </Directory>
    </Directory>

    <Feature Id="MainFeature" Title="$AppName" Level="1">
      <ComponentRef Id="MainExecutable" />
      <ComponentRef Id="ManualMd" />
      <ComponentRef Id="AssetsComponent" />
      <ComponentRef Id="I18nComponent" />
      <ComponentRef Id="ApplicationShortcut" />
    </Feature>
  </Product>
</Wix>
"@ | Out-File -FilePath $WxsFile -Encoding UTF8

    Push-Location $OutputDir
    try {
        & candle.exe "Age-GUI.wxs" -o "Age-GUI.wixobj"
        & light.exe  "Age-GUI.wixobj" -o "$AppName-$Version.msi" -ext WixUIExtension
        Write-Host "==> MSI creado: $MsiFile" -ForegroundColor Green
    } finally {
        Pop-Location
    }
    exit 0
}

# ─────────────────────────────────────────────────────────────
# Método 3: Inno Setup (setup.exe)
# ─────────────────────────────────────────────────────────────
$iscc = Get-Command iscc.exe -ErrorAction SilentlyContinue
if (-not $iscc) {
    $iscc = Get-Command "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" -ErrorAction SilentlyContinue
}

if ($iscc) {
    Write-Host "Usando Inno Setup..." -ForegroundColor Green

    $IssFile = "$OutputDir\Age-GUI.iss"
    @"
[Setup]
AppId={{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
AppName=$AppName
AppVersion=$Version
AppPublisher=Age-GUI
DefaultDirName={autopf}\$AppName
DefaultGroupName=$AppName
OutputDir=$OutputDir
OutputBaseFilename=$AppName-$Version-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=assets\icon-256.png
UninstallDisplayIcon={app}\$BinaryName.exe

[Files]
Source: "$DistDir\$BinaryName.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "$DistDir\MANUAL_DE_USO.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "$DistDir\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\$AppName"; Filename: "{app}\$BinaryName.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\$AppName"; Filename: "{app}\$BinaryName.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\$BinaryName.exe"; Description: "Ejecutar $AppName"; Flags: nowait postinstall skipifsilent
"@ | Out-File -FilePath $IssFile -Encoding UTF8

    & $iscc.Source $IssFile
    Write-Host "==> Setup.exe creado en $OutputDir" -ForegroundColor Green
    exit 0
}

# ─────────────────────────────────────────────────────────────
# Ninguna herramienta encontrada
# ─────────────────────────────────────────────────────────────
Write-Host ""
Write-Host "No se encontró ninguna herramienta de instalación." -ForegroundColor Yellow
Write-Host ""
Write-Host "Opciones recomendadas:"
Write-Host "  1. cargo-wix (más sencillo):"
Write-Host "     cargo install cargo-wix"
Write-Host "     Luego vuelve a ejecutar este script."
Write-Host ""
Write-Host "  2. WiX Toolset (oficial de Microsoft para MSI):"
Write-Host "     https://wixtoolset.org/releases/"
Write-Host "     Instala WiX y añade candle.exe/light.exe al PATH."
Write-Host ""
Write-Host "  3. Inno Setup (produce setup.exe, muy popular):"
Write-Host "     https://jrsoftware.org/isdl.php"
Write-Host ""
Write-Host "La distribución portable ya está lista en: $DistDir"
exit 1
