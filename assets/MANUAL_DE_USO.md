# Manual de uso de Age-GUI

**Versión 0.2.0**

Age-GUI es una aplicación de escritorio multiplataforma que proporciona una interfaz gráfica sencilla para el cifrado y descifrado de archivos mediante la herramienta **age**, con soporte adicional para firmas digitales Ed25519.

---

## 1. Descripción general

Age-GUI permite:

- Generar y gestionar una identidad principal (claves de cifrado age + claves de firma Ed25519).
- Mantener una libreta de contactos con las claves públicas de otras personas.
- Cifrar archivos para uno o varios destinatarios.
- Descifrar archivos dirigidos a la identidad principal.
- Firmar archivos cifrados y verificar firmas.
- Trabajar con identidades protegidas por contraseña.
- Mostrar el progreso de las operaciones largas en la barra de estado.

La interfaz está organizada en marcos claramente diferenciados: identidad principal, libreta de contactos, destinatario de cifrado y documento a tratar. Una barra de estado fija en la parte inferior informa del resultado de cada acción y del progreso de las operaciones.

---

## 2. Nociones básicas de age y del tipo de firma empleado

### age

**age** (Actually Good Encryption) es un formato y herramienta de cifrado de archivos moderno, simple y seguro. Utiliza criptografía de clave pública basada en X25519. Cada usuario posee:

- Una **clave privada** (secreta) que solo él conoce.
- Una **clave pública** que puede compartir libremente.

Cualquiera que posea la clave pública puede cifrar un archivo para ese usuario. Solo quien posea la correspondiente clave privada puede descifrarlo.

En Age-GUI las claves de cifrado se presentan en el formato estándar de age (cadenas que comienzan por `age1...`).

### Firma digital Ed25519

Además del cifrado, Age-GUI incorpora soporte para **firmas digitales** mediante el algoritmo **Ed25519**. 

Una firma permite demostrar que un archivo concreto fue producido por el poseedor de una clave privada de firma determinada, sin revelar dicha clave. El receptor verifica la firma utilizando la clave pública de firma correspondiente.

**Importante:** la firma y el cifrado son independientes. Un archivo puede estar cifrado, firmado, ambas cosas o ninguna. La firma se almacena en un archivo auxiliar con extensión `.sig` junto al archivo firmado.

---

## 3. Marco de la identidad principal (emisor/receptor)

Este marco gestiona las claves propias del usuario.

### Opciones y posibilidades

- **Ver claves**: permite alternar entre la visualización de la clave de cifrado y la clave de firma (tanto pública como privada).
- **Cifrar identity.agekey (Recomendado)**: si está activado, la identidad se guarda cifrada con una contraseña. Al abrir la aplicación se solicitará dicha contraseña.
- **Generar claves**: crea un nuevo par de claves de cifrado age y un nuevo par de claves de firma Ed25519.
- **Importar identidad age**: carga un archivo de identidad de `age-keygen` (`AGE-SECRET-KEY-1…`, los comentarios se ignoran) o el formato antiguo de la aplicación. Si junto a la identidad hay un archivo `.sign`, también carga las claves de firma.
- **Exportar identidad age**: guarda la identidad en el formato que lee el CLI de age. Las claves de firma Ed25519, si existen, se escriben en un archivo aparte con el mismo nombre y extensión `.sign`.
- **Abrir identidad cifrada / Guardar identidad cifrada**: gestiona el archivo de identidad protegido por contraseña.
- **Cerrar identidad**: borra las claves de la memoria de la aplicación.

La identidad se guarda automáticamente en el directorio de configuración de la aplicación. Si existe una identidad cifrada, se solicita la contraseña al iniciar.

---

## 4. Marco de la libreta de contactos

La libreta almacena los datos de las personas con las que se desea intercambiar archivos cifrados.

### Opciones y posibilidades

- **Añadir contacto**: introduce nombre, correo electrónico (opcional), clave pública de cifrado y clave pública de firma (opcional).
- **Editar / Eliminar**: modifica o borra contactos existentes.
- **Abrir libreta / Guardar libreta**: carga o guarda la lista de contactos en un archivo JSON.
- **Importar / Exportar libreta**: desde el menú Archivo.

Cada contacto puede incluir tanto la clave pública de cifrado (obligatoria para poder enviarle archivos) como la clave pública de firma (necesaria para verificar firmas que esa persona haya realizado).

---

## 5. Marco del destinatario de cifrado

Este marco selecciona a quién va dirigido el archivo que se va a cifrar.

### Opciones y posibilidades

- **Destinatario único**: se elige un contacto de la libreta o se pega su clave. Vale una clave age (`age1…`) o una clave pública SSH (`ssh-ed25519` / `ssh-rsa`).
- **Múltiples destinatarios**: activa la casilla correspondiente y selecciona varios contactos. El archivo resultante podrá ser descifrado por cualquiera de ellos.
- **Incluirme a mí**: añade automáticamente la clave pública de la identidad principal a la lista de destinatarios. De este modo el propio usuario también podrá descifrar el archivo más adelante.
- Visualización de la clave pública de cifrado y, si está disponible, de la clave pública de firma del destinatario seleccionado.

Si no se selecciona ningún destinatario válido, la operación de cifrado no se iniciará.

---

## 6. Marco del documento a tratar

Este marco gestiona el archivo sobre el que se va a operar.

### Opciones y posibilidades

- **Arrastrar y soltar**: se pueden soltar uno o varios archivos sobre la zona indicada.
- **Seleccionar archivo**: abre un diálogo. Se puede elegir más de un archivo; cifrar, descifrar, firmar y verificar se aplican a todos, en serie.
- **Archivos recientes**: acceso rápido a los últimos archivos utilizados.
- **Cifrar con contraseña**: no usa la libreta. Equivale a `age -p`. Al activarla, si había un contacto en el combo pasa a modo manual; si había varios destinatarios, la selección queda en 0. La misma contraseña sirve después para descifrar.
- **Armor ASCII**: escribe el `.age` en texto, para correo o para pegarlo.
- Botones de acción principales:
  - **Cifrar**: cifra los archivos seleccionados para el/los destinatario(s) elegidos, o con contraseña si esa opción está activa. Genera archivos `.age`.
  - **Descifrar**: descifra cada archivo `.age` con la identidad principal o, si el archivo es de contraseña, con la contraseña escrita en este marco.
  - **Cifrar y firmar**: cifra y firma cada resultado, generando además un `.sig`.
  - **Verificar firma**: comprueba el `.sig` de cada archivo, con la clave de firma del destinatario o la propia.

Al terminar, la barra de estado muestra **Abrir carpeta** para ir al directorio del último archivo generado. Durante el cifrado y el descifrado también hay una barra de progreso.

---

## 7. Informes de la barra de estado

La barra de estado, situada en la parte inferior de la ventana, muestra en todo momento:

- El último botón o acción ejecutada.
- Un mensaje descriptivo del resultado de la operación (éxito, error o estado actual).
- Una **barra de progreso** con porcentaje cuando se está realizando un cifrado o descifrado de un archivo de tamaño considerable.

Ejemplos de mensajes habituales:

- “Cifrando...” / “Descifrando...” (durante la operación).
- “OK: ruta/del/archivo/resultante” (operación finalizada con éxito).
- Mensajes de error descriptivos cuando falla alguna validación (falta de destinatario, clave incorrecta, archivo no encontrado, etc.).

La barra de estado permite conocer en todo momento el estado de la aplicación y el resultado de las acciones realizadas sin necesidad de diálogos emergentes adicionales.

---

## Notas finales

- Las claves privadas nunca se muestran en claro de forma permanente y se manejan con las precauciones adecuadas en memoria.
- Se recomienda proteger la identidad principal con contraseña.
- Conserve copias de seguridad seguras de sus claves privadas. Sin ellas no será posible descifrar los archivos dirigidos a usted ni generar nuevas firmas.
- La aplicación está disponible en español, inglés y esperanto (menú Idioma).

---

*Age-GUI — Herramienta de cifrado age con soporte de firma*
