Se han creado cuatro scripts en el directorio `Age-GUI`, análogos a los de macOS:

| Archivo                       | Función                                                      |
| ----------------------------- | ------------------------------------------------------------ |
| `build_windows.ps1`           | Compila en modo release y genera una distribución portable en `dist\Age-GUI\` (exe + assets + manual) |
| `build_windows.bat`           | Wrapper para ejecutar el script anterior desde cmd.exe       |
| `build_windows_installer.ps1` | Genera un instalador (MSI o setup.exe) a partir de la distribución portable |
| `build_windows_installer.bat` | Wrapper para el script de instalador                         |

### Uso

1. **Generar el ejecutable y la carpeta portable**

   ```powershell
   .\build_windows.ps1
   ```

   Resultado: `dist\Age-GUI\age-gui.exe` junto con la carpeta `assets\` y el manual. Se puede ejecutar directamente.

2. **Generar el instalador**

   ```powershell
   .\build_windows_installer.ps1
   ```

   El script detecta automáticamente la herramienta disponible y actúa en este orden:

   - **cargo-wix** (recomendado) → produce un `.msi`
   - **WiX Toolset** (candle + light) → produce un `.msi`
   - **Inno Setup** → produce un `Age-GUI-0.2.0-Setup.exe`

   Si ninguna está instalada, muestra las instrucciones para instalarlas.

### Instalación de las herramientas de empaquetado (opcional)

```powershell
# Opción más sencilla (MSI)
cargo install cargo-wix

# O bien WiX Toolset
# https://wixtoolset.org/releases/

# O bien Inno Setup
# https://jrsoftware.org/isdl.php
```

Los scripts respetan la misma estructura de búsqueda de recursos que ya usa el programa (assets e i18n junto al ejecutable), por lo que tanto la versión portable como la instalada funcionan correctamente.



**Sí, funcionará de forma equivalente tanto en Windows de 32 bits (x86) como en Windows de 64 bits (AMD64 / x86_64).**

### Aclaración de términos

- **x86** → arquitectura de 32 bits (`i686`).
- **AMD / AMD64 / x86_64** → arquitectura de 64 bits (usada tanto por procesadores Intel como AMD actuales).

El código de Age-GUI es Rust puro y no contiene instrucciones específicas de arquitectura. Las dependencias principales (`eframe`, `egui`, `age`, `rfd`, `muda`, etc.) son compatibles con ambos targets de Windows.

### Cómo compilar para cada arquitectura

| Arquitectura              | Target de Rust           | Comando                                                      |
| ------------------------- | ------------------------ | ------------------------------------------------------------ |
| **64 bits** (recomendado) | `x86_64-pc-windows-msvc` | `cargo build --release`                                      |
| **32 bits**               | `i686-pc-windows-msvc`   | `rustup target add i686-pc-windows-msvc`<br>`cargo build --release --target i686-pc-windows-msvc` |

El binario resultante (`age-gui.exe`) se comporta de la misma manera en ambos casos: misma interfaz, mismas funciones de cifrado, firmas, contactos, etc.

### Recomendaciones prácticas

- En Windows modernos (10 y 11) lo habitual y más eficiente es la versión de **64 bits**.
- La versión de 32 bits funciona, pero tiene limitaciones de memoria (espacio de direcciones de 2-4 GB) y puede tener menor rendimiento en operaciones criptográficas intensivas.
- Los scripts `build_windows.ps1` y `build_windows_installer.ps1` generan por defecto la versión de 64 bits. Si necesita la de 32 bits, basta con añadir el flag `--target i686-pc-windows-msvc` en el comando `cargo build` dentro del script.

En resumen: el programa es compatible con ambas arquitecturas; solo hay que compilarlo para el target correspondiente.