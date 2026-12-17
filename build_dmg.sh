#!/usr/bin/env bash
# build_dmg.sh
# Crea un DMG de instalación a partir del .app generado por build_macos_app.sh
# Requisitos: macOS, el .app ya construido (ejecuta primero build_macos_app.sh)

set -euo pipefail

APP_NAME="Age-GUI"
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
APP_BUNDLE="${APP_NAME}.app"
DMG_NAME="${APP_NAME}-${VERSION}.dmg"
VOL_NAME="${APP_NAME}"

if [[ ! -d "$APP_BUNDLE" ]]; then
    echo "Error: no se encontró ${APP_BUNDLE}"
    echo "Ejecuta primero: ./build_macos_app.sh"
    exit 1
fi

echo "==> Creando DMG: ${DMG_NAME}"

# Método 1: create-dmg (si está instalado)
if command -v create-dmg >/dev/null 2>&1; then
    echo "Usando create-dmg..."
    rm -f "$DMG_NAME"
    create-dmg \
        --volname "$VOL_NAME" \
        --window-pos 200 120 \
        --window-size 600 400 \
        --icon-size 100 \
        --icon "${APP_NAME}.app" 150 190 \
        --hide-extension "${APP_NAME}.app" \
        --app-drop-link 450 190 \
        "$DMG_NAME" \
        "$APP_BUNDLE"
    echo "==> DMG creado: ${DMG_NAME}"
    exit 0
fi

# Método 2: hdiutil (nativo de macOS, sin dependencias)
echo "create-dmg no encontrado, usando hdiutil..."
rm -f "$DMG_NAME"
STAGING=$(mktemp -d)
cp -R "$APP_BUNDLE" "$STAGING/"
ln -s /Applications "$STAGING/Applications"

hdiutil create \
    -volname "$VOL_NAME" \
    -srcfolder "$STAGING" \
    -ov \
    -format UDZO \
    "$DMG_NAME"

rm -rf "$STAGING"
echo "==> DMG creado: ${DMG_NAME}"
echo ""
echo "Para instalar: abre el DMG y arrastra Age-GUI.app a la carpeta Aplicaciones."
