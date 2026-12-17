#!/usr/bin/env bash
# build_deb.sh
# Empaqueta Age-GUI como paquete .deb para Debian/Ubuntu.
# Requisitos: Linux, Rust toolchain, dpkg-deb (paquete dpkg).

set -euo pipefail

APP_NAME="age-gui"
DISPLAY_NAME="Age-GUI"
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
ARCH="amd64"
PKG_DIR="deb-package"
DEB_NAME="${APP_NAME}_${VERSION}_${ARCH}.deb"

echo "==> Compilando Age-GUI ${VERSION} en modo release..."
cargo build --release

BINARY="target/release/${APP_NAME}"
if [[ ! -f "$BINARY" ]]; then
    echo "Error: no se encontró el binario en $BINARY"
    exit 1
fi

echo "==> Preparando estructura del paquete Debian..."
rm -rf "$PKG_DIR"
mkdir -p "${PKG_DIR}/DEBIAN"
mkdir -p "${PKG_DIR}/usr/bin"
mkdir -p "${PKG_DIR}/usr/share/age-gui"
mkdir -p "${PKG_DIR}/usr/share/applications"
mkdir -p "${PKG_DIR}/usr/share/icons/hicolor/256x256/apps"
mkdir -p "${PKG_DIR}/usr/share/icons/hicolor/512x512/apps"
mkdir -p "${PKG_DIR}/usr/share/doc/${APP_NAME}"

# Binario
cp "$BINARY" "${PKG_DIR}/usr/bin/${APP_NAME}"
chmod 755 "${PKG_DIR}/usr/bin/${APP_NAME}"

# Assets y manuales
cp -R assets "${PKG_DIR}/usr/share/age-gui/"
#cp assets/MANUAL_DE_USO.md "${PKG_DIR}/usr/share/age-gui/" 2>/dev/null || true
#cp assets/USER_MANUAL.md "${PKG_DIR}/usr/share/age-gui/" 2>/dev/null || true
#cp assets/MANUALO.md "${PKG_DIR}/usr/share/age-gui/" 2>/dev/null || true

# Eliminar basura de macOS
find "${PKG_DIR}/usr/share/age-gui" -name '.DS_Store' -delete
find "${PKG_DIR}/usr/share/age-gui" -name '._*' -delete

# Iconos
if [[ -f assets/icon-256.png ]]; then
    cp assets/icon-256.png "${PKG_DIR}/usr/share/icons/hicolor/256x256/apps/${APP_NAME}.png"
fi
if [[ -f assets/icon-512.png ]]; then
    cp assets/icon-512.png "${PKG_DIR}/usr/share/icons/hicolor/512x512/apps/${APP_NAME}.png"
fi

# Archivo .desktop
cat > "${PKG_DIR}/usr/share/applications/${APP_NAME}.desktop" << DESKTOP
[Desktop Entry]
Name=${DISPLAY_NAME}
Comment=Graphical frontend for age encryption with signature support
Exec=${APP_NAME}
Icon=${APP_NAME}
Type=Application
Categories=Utility;Security;
Terminal=false
StartupWMClass=${APP_NAME}
DESKTOP

# Control file
cat > "${PKG_DIR}/DEBIAN/control" << CONTROL
Package: ${APP_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Maintainer: Luis <onematic@icloud.com>
Depends: libgtk-3-0, libxcb1, libxkbcommon0, libc6
Description: Graphical frontend for age encryption with Ed25519 signature support
 Age-GUI is a cross-platform desktop application that provides a simple
 graphical interface for encrypting and decrypting files using the age
 format, with additional support for Ed25519 digital signatures.
 .
 Features include contact book, QR code exchange, password-protected
 identity, multiple recipients, ASCII armor, and multilingual interface
 (Spanish, English, Esperanto).
Homepage: https://github.com/onematic/Age-GUI
CONTROL

# Copyright / changelog mínimo
cat > "${PKG_DIR}/usr/share/doc/${APP_NAME}/copyright" << COPYRIGHT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: age-gui
Source: https://github.com/onematic/Age-GUI

Files: *
Copyright: 2026 Luis <onematic@icloud.com>
License: GPL-3.0
COPYRIGHT

cat > "${PKG_DIR}/usr/share/doc/${APP_NAME}/changelog.Debian" << CHANGELOG
${APP_NAME} (${VERSION}) unstable; urgency=low

  * Initial Debian package.

 -- Luis <onematic@icloud.com>  $(date -R)
CHANGELOG
gzip -9n "${PKG_DIR}/usr/share/doc/${APP_NAME}/changelog.Debian"

# postinst para actualizar la caché de iconos y menús
cat > "${PKG_DIR}/DEBIAN/postinst" << 'POSTINST'
#!/bin/sh
set -e
if [ "$1" = "configure" ]; then
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q /usr/share/applications || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q /usr/share/icons/hicolor || true
    fi
fi
exit 0
POSTINST
chmod 755 "${PKG_DIR}/DEBIAN/postinst"

# postrm
cat > "${PKG_DIR}/DEBIAN/postrm" << 'POSTRM'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q /usr/share/applications || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q /usr/share/icons/hicolor || true
    fi
fi
exit 0
POSTRM
chmod 755 "${PKG_DIR}/DEBIAN/postrm"

echo "==> Construyendo el paquete .deb..."
if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "Error: dpkg-deb no está instalado. Instálelo con: sudo apt install dpkg"
    exit 1
fi

dpkg-deb --build --root-owner-group "$PKG_DIR" "$DEB_NAME"

if [[ -f "$DEB_NAME" ]]; then
    echo "==> Paquete creado: $DEB_NAME"
    echo "    Tamaño: $(du -h "$DEB_NAME" | cut -f1)"
    echo "    Para instalarlo: sudo dpkg -i $DEB_NAME"
    echo "    (si faltan dependencias: sudo apt-get install -f)"
else
    echo "Error: no se generó el paquete .deb."
    exit 1
fi
