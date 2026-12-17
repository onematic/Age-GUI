#!/usr/bin/env bash
# build_macos_app.sh
# Empaqueta Age-GUI como aplicación nativa de macOS (.app)
# Requisitos: macOS, Rust toolchain, opcionalmente create-dmg

set -euo pipefail

APP_NAME="Age-GUI"
BINARY_NAME="age-gui"
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
BUNDLE_ID="com.age-gui.Age-GUI"

echo "==> Compilando en modo release..."
cargo build --release

BINARY="target/release/${BINARY_NAME}"
if [[ ! -f "$BINARY" ]]; then
    echo "Error: no se encontró el binario en $BINARY"
    exit 1
fi

echo "==> Creando estructura del bundle .app..."
APP_BUNDLE="${APP_NAME}.app"
rm -rf "$APP_BUNDLE"
mkdir -p "${APP_BUNDLE}/Contents/MacOS"
mkdir -p "${APP_BUNDLE}/Contents/Resources"

# Copiar binario
cp "$BINARY" "${APP_BUNDLE}/Contents/MacOS/${BINARY_NAME}"
chmod +x "${APP_BUNDLE}/Contents/MacOS/${BINARY_NAME}"

# Copiar assets junto al binario (el código ya los busca ahí)
cp -R assets "${APP_BUNDLE}/Contents/MacOS/"
#cp MANUAL_DE_USO.md "${APP_BUNDLE}/Contents/MacOS/"

# Crear icono .icns si es posible (requiere sips + iconutil)
if command -v sips >/dev/null && command -v iconutil >/dev/null && [[ -f assets/icon-512.png ]]; then
    echo "==> Generando icono .icns..."
    ICONSET="AppIcon.iconset"
    rm -rf "$ICONSET"
    mkdir -p "$ICONSET"
    sips -z 16 16     assets/icon-512.png --out "$ICONSET/icon_16x16.png" >/dev/null
    sips -z 32 32     assets/icon-512.png --out "$ICONSET/icon_16x16@2x.png" >/dev/null
    sips -z 32 32     assets/icon-512.png --out "$ICONSET/icon_32x32.png" >/dev/null
    sips -z 64 64     assets/icon-512.png --out "$ICONSET/icon_32x32@2x.png" >/dev/null
    sips -z 128 128   assets/icon-512.png --out "$ICONSET/icon_128x128.png" >/dev/null
    sips -z 256 256   assets/icon-512.png --out "$ICONSET/icon_128x128@2x.png" >/dev/null
    sips -z 256 256   assets/icon-512.png --out "$ICONSET/icon_256x256.png" >/dev/null
    sips -z 512 512   assets/icon-512.png --out "$ICONSET/icon_256x256@2x.png" >/dev/null
    sips -z 512 512   assets/icon-512.png --out "$ICONSET/icon_512x512.png" >/dev/null
    cp assets/icon-512.png "$ICONSET/icon_512x512@2x.png"
    iconutil -c icns "$ICONSET" -o "${APP_BUNDLE}/Contents/Resources/AppIcon.icns"
    rm -rf "$ICONSET"
    ICON_FILE="AppIcon.icns"
else
    echo "Aviso: sips/iconutil no disponibles. Se usará el PNG directamente."
    cp assets/icon-256.png "${APP_BUNDLE}/Contents/Resources/AppIcon.png"
    ICON_FILE="AppIcon.png"
fi

# Info.plist
cat > "${APP_BUNDLE}/Contents/Info.plist" << PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>${BINARY_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>${ICON_FILE}</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key>
            <string>Age encrypted file</string>
            <key>CFBundleTypeRole</key>
            <string>Viewer</string>
            <key>LSItemContentTypes</key>
            <array>
                <string>public.data</string>
            </array>
            <key>CFBundleTypeExtensions</key>
            <array>
                <string>age</string>
            </array>
        </dict>
    </array>
</dict>
</plist>
PLIST

echo "==> Bundle creado: ${APP_BUNDLE}"
echo ""
echo "Para probarlo:"
echo "  open \"${APP_BUNDLE}\""
echo ""
echo "Para crear un DMG (opcional, requiere create-dmg):"
echo "  create-dmg --volname \"${APP_NAME}\" --window-size 600 400 \"${APP_NAME}-${VERSION}.dmg\" \"${APP_BUNDLE}\""
echo ""
echo "Listo."
