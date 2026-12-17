# Age-GUI

**Interfaz gráfica multiplataforma para el cifrado de archivos con [age](https://age-encryption.org/) y soporte de firmas digitales Ed25519.**

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/version-0.3.0-green.svg)]()

Age-GUI es una aplicación de escritorio escrita en Rust que ofrece una interfaz sencilla y segura para cifrar y descifrar archivos mediante el formato **age** (X25519), con funcionalidades adicionales de firma y verificación digital mediante **Ed25519**.

Autor: Luis (`onematic@icloud.com`)  
Repositorio: https://github.com/onematic/Age-GUI

![Captura de pantalla Age-GUI](<assets/Captura de pantalla Age-GUI.jpg>)

---

## Características principales

- Generación y gestión de identidad principal (clave age + par de claves de firma Ed25519).
- Identidad protegida por contraseña maestra (derivación Argon2 + cifrado AES-GCM).
- Libreta de contactos con claves públicas de cifrado y de firma.
- Intercambio de claves públicas mediante códigos QR (importar/exportar contactos y generar QR propio).
- Cifrado a uno o varios destinatarios (incluyendo opción “Incluirme a mí”).
- Modo contraseña (`age -p`) y armadura ASCII.
- Descifrado con identidad o con contraseña.
- Firma de archivos (genera `.sig`), verificación de firmas y firma únicamente.
- Búsqueda del firmante en la libreta de contactos.
- Arrastrar y soltar, selección múltiple y archivos recientes.
- Modo carpeta: recorrido recursivo con filtro de extensión, exclusión de ocultos y de archivos ya cifrados. El cifrado escribe en una carpeta hermana `Nombre_age`.
- Barra de progreso por archivo, cancelación de operaciones largas y botón para abrir la carpeta del resultado.
- Sonidos configurables (menú **Age-GUI → Preferencias**), persistentes entre sesiones.
- Internacionalización: español, inglés y esperanto (manual incluido en los tres idiomas).
- Menú de ayuda: manual en el idioma activo, licencia GPLv3 y enlace al código fuente.
- **Acerca de** y las preferencias viven en el menú de la aplicación, no en Ayuda.
- Compilación verificada en **macOS** y **Windows**. Empaquetado para Linux: AppImage y `.deb`.

---

## Descarga e instalación

### Binarios precompilados

| Plataforma | Formato          | Notas                                      |
|------------|------------------|--------------------------------------------|
| Windows    | `.msi` / portable| Generar con los scripts de construcción    |
| macOS      | `.app` / `.dmg`  | Generar con los scripts de construcción    |
| Linux      | `.AppImage` / `.deb` | Generar con los scripts de construcción |

### Requisitos del sistema

- **macOS**: 11.0 o superior
- **Windows**: 10/11 (64 bits recomendado)
- **Linux**: cualquier distribución moderna con bibliotecas gráficas estándar

---

## Construcción desde el código fuente

### Requisitos comunes

- [Rust](https://rustup.rs/) (edición 2024, toolchain reciente)
- Git

```bash
git clone https://github.com/onematic/Age-GUI.git
cd Age-GUI
cargo build --release
```

El binario resultante se encuentra en `target/release/age-gui` (o `.exe` en Windows).

### macOS

```bash
./build_macos_app.sh
./build_dmg.sh
```

### Windows

```powershell
# Portable (exe + assets)
.\build_windows.ps1
# o desde cmd:
build_windows.bat

# Instalador MSI / Setup.exe
.\build_windows_installer.ps1
```

Herramientas opcionales para el instalador:
- `cargo install cargo-wix` (recomendado)
- WiX Toolset
- Inno Setup

### Linux

```bash
# AppImage portable (recomendado)
./build_appimage.sh
```

El script genera `Age-GUI-<versión>-x86_64.AppImage`. Hágalo ejecutable y láncelo:

```bash
chmod +x Age-GUI-*.AppImage
./Age-GUI-*.AppImage
```

```bash
# Paquete .deb (Debian/Ubuntu)
./build_deb.sh
```

El script genera `age-gui_<versión>_amd64.deb`. Instálelo con:

```bash
sudo dpkg -i age-gui_*.deb
# Si faltan dependencias:
sudo apt-get install -f
```

### Compilación manual (alternativa)


```bash
cargo build --release
# Copiar assets junto al binario
cp -r assets target/release/
# Opcional: empaquetar como AppImage o .deb
```

---

## Uso

Consulte el **Manual de uso** completo (se abre automáticamente en el idioma de la interfaz desde el menú Ayuda):

- [`assets/MANUAL_DE_USO.md`](assets/MANUAL_DE_USO.md) (español)
- [`assets/USER_MANUAL.md`](assets/USER_MANUAL.md) (English)
- [`assets/MANUALO.md`](assets/MANUALO.md) (Esperanto)

Resumen rápido:

1. Genere o importe una identidad (menú Identidad).
2. Añada contactos a la libreta (manualmente o desde QR).
3. Seleccione o arrastre archivos.
4. Elija destinatario(s) o active el modo contraseña.
5. Pulse **Cifrar**, **Cifrar y firmar**, **Descifrar**, **Solo firma** o **Verificar firma**.

Las claves privadas se manejan con las precauciones adecuadas (`secrecy`, `zeroize`). Se recomienda siempre proteger la identidad con contraseña maestra y conservar copias de seguridad seguras.

---

## Estructura del proyecto

```
src/
├── main.rs              # Punto de entrada y carga de icono
├── crypto.rs            # Operaciones criptográficas (age + Ed25519 + QR)
├── keys.rs              # Tipos de claves
├── ui.rs                # Estado principal de la interfaz
├── ui_*.rs              # Módulos de interfaz (identidad, contactos, diálogos, menús, etc.)
└── i18n.rs              # Internacionalización
assets/
├── i18n/                # Traducciones (en.json, es.json, eo.json)
├── MANUAL_DE_USO.md     # Manual en español
├── USER_MANUAL.md       # Manual in English
├── MANUALO.md           # Manlibro en Esperanto
├── LICENSE.md           # GNU GPL v3
├── Captura de pantalla Age-GUI.jpg
└── icon*.png            # Iconos
```

---

## Dependencias principales

| Crate            | Uso                              |
|------------------|----------------------------------|
| `eframe` / `egui`| Interfaz gráfica                 |
| `age`            | Cifrado/descifrado               |
| `ed25519-dalek`  | Firmas digitales                 |
| `argon2` + `aes-gcm` | Protección de identidad     |
| `qrcode` / `rqrr`| Generación y lectura de QR       |
| `rfd`            | Diálogos de archivos             |
| `secrecy` / `zeroize` | Manejo seguro de secretos   |

---

## Licencia

GPL-3.0. El texto completo está en [`assets/LICENSE.md`](assets/LICENSE.md). Desde la aplicación: **Ayuda → Licencia (GPLv3)**.

[![GPL-3.0](assets/gplv3-88x31.png)](https://www.gnu.org/licenses/gpl-3.0)

---

## Contribuir

Las contribuciones son bienvenidas. Áreas de mejora prioritarias:

- Flatpak (AppImage y `.deb` ya están).
- Firma de código (macOS notarization, Windows Authenticode).
- Pruebas automatizadas y CI.
- Leer la versión desde `Cargo.toml` también en los scripts de macOS y Windows (AppImage y `.deb` ya lo hacen).
- Traducciones adicionales. El rótulo del menú de cifrado sigue siendo «Cifrado» en inglés y en esperanto.

Por favor, abra una *issue* o *pull request* en el repositorio.
