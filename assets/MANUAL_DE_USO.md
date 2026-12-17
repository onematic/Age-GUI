# Manual de uso de Age-GUI

**Versión 0.3.0**

Age-GUI es una aplicación de escritorio multiplataforma que proporciona una interfaz gráfica sencilla para el cifrado y descifrado de archivos mediante el formato **age**, con soporte adicional para firmas digitales Ed25519.

Licencia: GPL-3.0. El texto completo está en `assets/LICENSE.md` y se abre desde **Ayuda → Licencia (GPLv3)**.

---

## 1. Descripción general

Age-GUI permite:

- Generar y gestionar una identidad principal (claves de cifrado age + claves de firma Ed25519).
- Proteger la identidad con contraseña maestra (Argon2 + AES-GCM).
- Mantener una libreta de contactos con las claves públicas de otras personas.
- Intercambiar claves públicas mediante códigos QR.
- Cifrar archivos para uno o varios destinatarios.
- Cifrar con contraseña (modo `age -p`) y generar salida en armadura ASCII.
- Descifrar archivos dirigidos a la identidad principal o protegidos por contraseña.
- Firmar archivos (genera archivo `.sig`) y verificar firmas.
- Firmar únicamente (sin cifrar) y buscar el firmante en la libreta.
- Trabajar con selección múltiple de archivos, arrastrar y soltar, y archivos recientes.
- Procesar una carpeta entera (recorrido recursivo, con filtros).
- Mostrar el progreso de las operaciones largas, archivo a archivo, y cancelarlas.
- Avisos sonoros configurables.

La interfaz está organizada en marcos claramente diferenciados: identidad principal, libreta de contactos, destinatario de cifrado y documento a tratar. Una barra de estado fija en la parte inferior informa del resultado de cada acción y del progreso de las operaciones.

El idioma de la interfaz se cambia desde el menú de la aplicación (**Age-GUI → Idioma**): Español, English o Esperanto. También se puede cargar un archivo JSON de traducción.

---

## 2. Nociones básicas de age y del tipo de firma empleado

### age

**age** (Actually Good Encryption) es un formato y herramienta de cifrado de archivos moderno, simple y seguro. Utiliza criptografía de clave pública basada en X25519. Cada usuario posee:

- Una **clave privada** (secreta) que solo él conoce.
- Una **clave pública** que puede compartir libremente.

Cualquiera que posea la clave pública puede cifrar un archivo para ese usuario. Solo quien posea la correspondiente clave privada puede descifrarlo.

En Age-GUI las claves de cifrado se presentan en el formato estándar de age (cadenas que comienzan por `age1...`). También se aceptan claves públicas SSH.

### Firma digital Ed25519

Además del cifrado, Age-GUI incorpora soporte para **firmas digitales** mediante el algoritmo **Ed25519**.

Una firma permite demostrar que un archivo concreto fue producido por el poseedor de una clave privada de firma determinada, sin revelar dicha clave. El receptor verifica la firma utilizando la clave pública de firma correspondiente.

**Importante:** la firma y el cifrado son independientes. Un archivo puede estar cifrado, firmado, ambas cosas o ninguna. La firma se almacena en un archivo auxiliar con extensión `.sig` junto al archivo firmado.

---

## 3. Marco de la identidad principal (emisor/receptor)

Este marco gestiona las claves propias del usuario.

### Opciones y posibilidades

- **Ver claves**: permite alternar entre la visualización de la clave de cifrado y la de firma, y mostrar u ocultar la clave privada temporalmente.
- **Generar claves**: crea un nuevo par de claves age y un par Ed25519 de firma.
- **Importar identidad age**: carga una identidad en el formato de `age-keygen` (`AGE-SECRET-KEY-1…`, los comentarios se ignoran) o el formato antiguo de la aplicación. Si junto a la identidad hay un archivo `.sign`, también carga las claves de firma.
- **Exportar identidad age**: guarda la identidad en el formato que lee el CLI de age. Las claves de firma Ed25519, si existen, se escriben en un archivo aparte con el mismo nombre y extensión `.sign`.
- **Abrir identidad cifrada / Guardar identidad cifrada**: gestiona el archivo de identidad protegido por contraseña maestra. La contraseña debe cumplir requisitos de fortaleza (longitud, mayúsculas, minúsculas, números y símbolos).
- **Guardar desatendido**: guarda la identidad cifrada sin solicitar confirmación adicional.
- **Cerrar identidad**: borra las claves de la memoria de la aplicación.
- **Construye QR público**: genera un código QR con la clave pública de cifrado (y opcionalmente la de firma) junto con nombre y correo, para facilitar el intercambio con otros usuarios.

La identidad se guarda automáticamente en el directorio de configuración de la aplicación. Si existe una identidad cifrada, se solicita la contraseña al iniciar.

---

## 4. Marco de la libreta de contactos

La libreta almacena los datos de las personas con las que se desea intercambiar archivos cifrados.

### Opciones y posibilidades

- **Añadir contacto**: introduce nombre, correo electrónico (opcional), clave pública de cifrado y clave pública de firma (opcional).
- **Editar / Eliminar**: modifica o borra contactos existentes.
- **Abrir libreta / Guardar libreta**: carga o guarda la lista de contactos en un archivo JSON.
- **Importar / Exportar libreta**: desde el menú Archivo o el menú Contactos.
- **Contacto desde QR**: importa un contacto a partir de una imagen de código QR (generada por esta u otra instancia de Age-GUI).
- **Generar QR**: crea un código QR del contacto seleccionado para compartir sus claves públicas.

Cada contacto puede incluir tanto la clave pública de cifrado (obligatoria para poder enviarle archivos) como la clave pública de firma (necesaria para verificar firmas que esa persona haya realizado).

---

## 5. Marco del destinatario de cifrado

Este marco selecciona a quién va dirigido el archivo que se va a cifrar.

### Opciones y posibilidades

- **Destinatario único**: se elige un contacto de la libreta o se pega su clave. Vale una clave age (`age1…`) o una clave pública SSH (`ssh-ed25519` / `ssh-rsa`).
- **Múltiples destinatarios**: activa la casilla correspondiente y selecciona varios contactos. El archivo resultante podrá ser descifrado por cualquiera de ellos.
- **Incluirme a mí**: añade automáticamente la clave pública de la identidad principal a la lista de destinatarios. De este modo el propio usuario también podrá descifrar el archivo más adelante.
- Visualización de la clave pública de cifrado y, si está disponible, de la clave pública de firma del destinatario seleccionado.

Si no se selecciona ningún destinatario válido, la operación de cifrado no se iniciará. El modo contraseña no usa destinatarios: al activarlo se vacía la selección.

---

## 6. Marco del documento a tratar

Este marco gestiona el archivo o la carpeta sobre los que se va a operar.

### Opciones y posibilidades

- **Seleccionar**: abre el diálogo de selección. Se pueden elegir varios archivos a la vez. Si el modo carpeta está activo, el diálogo pide una carpeta.
- Arrastrar y soltar archivos sobre la ventana.
- **Archivos recientes**: acceso rápido a los últimos archivos utilizados (menú Archivo).
- **Carpetas**: activa o desactiva el modo carpeta. El botón se muestra en verde cuando está activo. Véase la sección 7.
- **Cifrar con contraseña**: no usa la libreta. Equivale a `age -p`. Al activarla, si había un contacto en el combo pasa a modo manual; si había varios destinatarios, la selección queda en 0. La misma contraseña sirve después para descifrar.
- **Armor ASCII**: escribe el `.age` en texto, para correo o para pegarlo.
- Botones de acción principales:
  - **Cifrar**: cifra los archivos seleccionados para el/los destinatario(s) elegidos, o con contraseña si esa opción está activa. Genera archivos `.age`.
  - **Cifrar+firmar**: cifra y firma cada resultado, generando además un `.sig`.
  - **Descifrar**: descifra cada archivo `.age` con la identidad principal o, si el archivo es de contraseña, con la contraseña escrita en este marco.
  - **Solo firma**: firma el archivo seleccionado sin cifrarlo, generando un `.sig`.
  - **Verificar firma**: comprueba el `.sig` de cada archivo, con la clave de firma del destinatario o la propia.
  - **Buscar firmante**: intenta localizar en la libreta de contactos al poseedor de la clave pública de firma que coincide con el `.sig` del archivo.

Las mismas acciones están en el menú **Cifrado**.

Al terminar un cifrado, descifrado, cifrado con firma o firma, la barra de estado muestra **Abrir carpeta** para ir al directorio del último archivo generado.

---

## 7. Modo carpeta

1. Pulse **Carpetas**. Se abre el diálogo **Opciones para carga de carpetas** (Escape o **Cancelar** desactiva el modo).
2. Opcionalmente indique:
   - un **filtro de extensión** (por ejemplo `pdf` o `txt`; vacío = todos los archivos);
   - **Excluir archivos ocultos**;
   - **Excluir archivos ya cifrados (.age)**.
3. Pulse **Aceptar** (o Intro) y después **Seleccionar** para elegir la carpeta. Age-GUI la recorre de forma recursiva y se queda con los archivos que cumplen los filtros.
4. Si no hay coincidencias, la barra de estado lo indica.

**Dónde se escriben los resultados**

- **Cifrar** y **Cifrar+firmar**: en una carpeta hermana llamada `NombreCarpeta_age`, junto a la carpeta elegida, conservando la estructura de subcarpetas. Cada archivo cifrado lleva la extensión `.age`.
- **Descifrar**: en esta revisión el archivo en claro se escribe **junto al `.age` de origen** (con un nombre único si ese nombre ya existe), no dentro de `NombreCarpeta_age`.

Al elegir la carpeta, la barra de estado recuerda el nombre de la carpeta de salida `NombreCarpeta_age`. Ese destino se usa al cifrar.

---

## 8. Barra de estado, progreso y cancelación

La barra de estado, situada en la parte inferior de la ventana, muestra en todo momento:

- El último botón o acción ejecutada.
- Un mensaje descriptivo del resultado de la operación (éxito, error o estado actual).
- Una **barra de progreso** con porcentaje durante el cifrado y el descifrado.
- El botón **Cancelar** mientras hay una operación en curso. La cancelación es cooperativa: se detiene entre archivos y en los bucles de copia. El mensaje final es **Operación cancelada**.
- **Abrir carpeta** cuando la última acción produjo un archivo (cifrar, descifrar, cifrar y firmar o solo firma).

Si se procesan varios archivos, el porcentaje avanza archivo a archivo y el mensaje indica cuál se está tratando (`n/total` y el nombre).

Ejemplos de mensajes habituales:

- “Cifrando...” / “Descifrando...” (durante la operación).
- “OK: ruta/del/archivo/resultante” (operación finalizada con éxito).
- Mensajes de error descriptivos cuando falla alguna validación (falta de destinatario, clave incorrecta, archivo no encontrado, etc.).

---

## 9. Menús

La barra de menús es: **Age-GUI**, **Archivo**, **Identidad**, **Contactos**, **Ver**, **Cifrado** y **Ayuda**.

### Menú Age-GUI

- **Acerca de Age-GUI**: escribe en la barra de estado una descripción breve y el número de versión (en la 0.3.0 ya no está en Ayuda).
- **Preferencias** (se guardan y se recuperan al abrir la aplicación):
  - **Fuente de sonido**: *Tonos propios* (predeterminado, generados por la aplicación) o *Sonidos del sistema*.
  - **Sonidos**: el modo activo se muestra en cursiva. Opciones: *Desactivados*, *Solo errores*, *Éxito y errores* y *Todos*.
- **Idioma**: Español, Esperanto, English, o cargar un JSON propio.
- **Cerrar aplicación**.

### Menú Ayuda

- **Manual de uso**: abre este manual en el idioma activo de la interfaz (español → `MANUAL_DE_USO.md`, inglés → `USER_MANUAL.md`, esperanto → `MANUALO.md`).
- **Licencia (GPLv3)**: abre `LICENSE.md` (en `assets/` o junto al ejecutable).
- **Ver el código fuente**: abre en el navegador <https://github.com/onematic/Age-GUI>.

---

## Notas finales

- Las claves privadas nunca se muestran en claro de forma permanente y se manejan con las precauciones adecuadas en memoria (`secrecy`, `zeroize`).
- Se recomienda proteger la identidad principal con contraseña maestra.
- Conserve copias de seguridad seguras de sus claves privadas. Sin ellas no será posible descifrar los archivos dirigidos a usted ni generar nuevas firmas.
- La aplicación está disponible en español, inglés y esperanto (**Age-GUI → Idioma**).
- Age-GUI es software libre bajo la licencia GPL-3.0.

---

*Age-GUI — Herramienta de cifrado age con soporte de firma*  
*Versión 0.3.0*
