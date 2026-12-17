#!/usr/bin/env bash
# build_appimage.sh
# Empaqueta Age-GUI como AppImage portable para Linux.
# Requisitos: Linux x86_64, Rust toolchain, wget, y permisos de ejecución.
# Opcional: appimagetool (se descarga automáticamente si no está presente).

set -euo pipefail

APP_NAME="Age-GUI"
BINARY_NAME="age-gui"
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
ARCH="x86_64"

echo "==> Compilando Age-GUI ${VERSION} en modo release..."
cargo build --release

BINARY="target/release/${BINARY_NAME}"
if [[ ! -f "$BINARY" ]]; then
    echo "Error: no se encontró el binario en $BINARY"
    exit 1
fi

echo "==> Preparando estructura AppDir..."
rm -rf AppDir
mkdir -p AppDir/usr/bin
mkdir -p AppDir/usr/share/applications
mkdir -p AppDir/usr/share/icons/hicolor/256x256/apps
mkdir -p AppDir/usr/share/icons/hicolor/512x512/apps

# Binario
cp "$BINARY" "AppDir/usr/bin/${BINARY_NAME}"
chmod +x "AppDir/usr/bin/${BINARY_NAME}"

# Assets junto al binario (el código los busca relativos al ejecutable)
cp -R assets "AppDir/usr/bin/"

# Manuales (también junto al binario para la función open_user_manual)
cp assets/MANUAL_DE_USO.md "AppDir/usr/bin/" 2>/dev/null || true
cp assets/USER_MANUAL.md "AppDir/usr/bin/" 2>/dev/null || true
cp assets/MANUALO.md "AppDir/usr/bin/" 2>/dev/null || true
cp assets/LICENSE.md "AppDir/usr/bin/" 2>/dev/null || true
cp assets/i18n/en.json "AppDir/usr/bin/" 2>/dev/null || true
cp assets/i18n/eo.json "AppDir/usr/bin/" 2>/dev/null || true
cp assets/i18n/es.json "AppDir/usr/bin/" 2>/dev/null || true

# Iconos
if [[ -f assets/icon-256.png ]]; then
    cp assets/icon-256.png "AppDir/usr/share/icons/hicolor/256x256/apps/${BINARY_NAME}.png"
fi
if [[ -f assets/icon-512.png ]]; then
    cp assets/icon-512.png "AppDir/usr/share/icons/hicolor/512x512/apps/${BINARY_NAME}.png"
fi

# Archivo .desktop
cat > "AppDir/usr/share/applications/${BINARY_NAME}.desktop" << DESKTOP
[Desktop Entry]
Name=${APP_NAME}
Comment=Graphical frontend for age encryption with signature support
Exec=${BINARY_NAME}
Icon=${BINARY_NAME}
Type=Application
Categories=Utility;Security;
Terminal=false
StartupWMClass=${BINARY_NAME}
DESKTOP

# AppRun (punto de entrada del AppImage)
cat > AppDir/AppRun << 'APPRUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "${0}")")"
export PATH="${HERE}/usr/bin:${PATH}"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH:-}"
exec "${HERE}/usr/bin/age-gui" "$@"
APPRUN
chmod +x AppDir/AppRun

echo "==> Descargando linuxdeploy (si es necesario)..."
LINUXDEPLOY="linuxdeploy-${ARCH}.AppImage"
if [[ ! -f "$LINUXDEPLOY" ]]; then
    wget -q "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/${LINUXDEPLOY}" || {
        echo "Advertencia: no se pudo descargar linuxdeploy. Intentando con appimagetool..."
    }
    if [[ -f "$LINUXDEPLOY" ]]; then
        chmod +x "$LINUXDEPLOY"
    fi
fi

OUTPUT="${APP_NAME}-${VERSION}-${ARCH}.AppImage"

if [[ -f "$LINUXDEPLOY" ]]; then
    echo "==> Generando AppImage con linuxdeploy..."
    "./${LINUXDEPLOY}" --appdir AppDir --output appimage
    # linuxdeploy genera un nombre por defecto; lo renombramos
    GENERATED=$(ls -1 *.AppImage 2>/dev/null | grep -v linuxdeploy | head -1 || true)
    if [[ -n "$GENERATED" && "$GENERATED" != "$OUTPUT" ]]; then
        mv "$GENERATED" "$OUTPUT"
    fi
else
    echo "==> linuxdeploy no disponible. Generando AppImage manualmente con appimagetool si existe..."
    if command -v appimagetool >/dev/null; then
        appimagetool AppDir "$OUTPUT"
    else
        echo "Error: no se encontró linuxdeploy ni appimagetool."
        echo "Puede descargar appimagetool desde https://github.com/AppImage/AppImageKit/releases"
        echo "o ejecutar de nuevo este script con conexión a Internet."
        exit 1
    fi
fi

if [[ -f "$OUTPUT" ]]; then
    chmod +x "$OUTPUT"
    echo "==> AppImage creado: $OUTPUT"
    echo "    Tamaño: $(du -h "$OUTPUT" | cut -f1)"
    echo "    Para ejecutarlo: ./$OUTPUT"
else
    echo "Error: no se generó el AppImage."
    exit 1
fi
