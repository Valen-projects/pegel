# Pegel

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md)

> **Pegel es gratuito.** La fuente oficial es **https://github.com/Valen-projects/pegel**.
> Si has pagado por Pegel: ahí puedes conseguirlo gratis.

Un reproductor de música de código abierto, compacto y rápido, con el espíritu de los reproductores de escritorio clásicos de finales de los 90: un reproductor con pantalla luminosa, título en movimiento y barras de espectro, además de lista de reproducción, ecualizador y biblioteca en ventanas independientes que puedes colocar libremente y acoplar entre sí. El diseño es propio, moderno y fácil de leer.

![Pegel con reproductor, ecualizador, lista de reproducción y biblioteca](bilder/pegel-es.png)

> **Versión 0.2.0**: la primera versión publicada. Desarrollada y probada en **Linux**. El **paquete para Windows aún no se ha probado**; los comentarios son bienvenidos.

## Descargar e instalar

Todos los paquetes están disponibles gratis en **[Releases](https://github.com/Valen-projects/pegel/releases/latest)**.

### Linux

- **AppImage**: un único archivo sin instalación. Hazlo ejecutable (`chmod +x Pegel_*.AppImage` o en el gestor de archivos, en «Propiedades») y ábrelo.
- **.deb** para Debian 12, Ubuntu 22.04, Linux Mint 21 y versiones posteriores.
- **.rpm** para Fedora, openSUSE y similares.

Para Opus, WMA y Jellyfin, Pegel necesita además el programa **FFmpeg** (paquete `ffmpeg`), que normalmente ya está instalado.

### Windows (sin probar)

`Pegel_…_x64-setup.exe` está pensado para Windows 10 y 11 (64 bits) y no necesita permisos de administrador. FFmpeg está incluido. **Hasta ahora esta versión solo se ha compilado; nunca se ha probado en un equipo con Windows.** Si no puedes hacer clic en algo porque Pegel está en medio, ciérralo con **Alt+F4** o con el Administrador de tareas.

Es probable que Windows avise de un editor desconocido, porque el programa no tiene una firma de pago. Por eso, descarga Pegel solo de la fuente oficial indicada arriba. Funcione o no, cuéntalo en las [Issues](https://github.com/Valen-projects/pegel/issues).

### Idioma

Pegel está disponible en **inglés, alemán, español y francés**. La primera vez se abre en inglés. Para cambiarlo: en la parte superior de la ventana de información o en el menú (botón de la paleta) → **Idioma (Language)**. Pegel recuerda tu elección, también después de las actualizaciones. La música sigue sonando mientras cambias.

### Actualizaciones

La **AppImage** puede actualizarse sola. Poco después de iniciarse, Pegel pregunta a GitHub si hay una versión nueva. Si la hay, aparece un aviso en la pantalla y la opción **Instalar la actualización …** en la parte superior del menú. Solo entonces Pegel la descarga, comprueba su firma digital y se reinicia. Puedes desactivar la búsqueda: menú → **Ajustes** → **Buscar actualizaciones al iniciar**. Los demás paquetes se actualizan instalando la versión nueva encima de la anterior.

### Informar de problemas

Escribe los errores y sugerencias en las [Issues](https://github.com/Valen-projects/pegel/issues): qué sistema, qué paquete, qué hiciste y qué ocurrió.

## Cargar música y lista de reproducción

Haz clic en el **icono de la carpeta** del reproductor y elige tu carpeta de música. Pegel busca en ella y en sus subcarpetas archivos **MP3, FLAC, OGG, M4A (AAC y ALAC), WAV, AIFF, Opus y WMA** y lee título, artista, álbum y duración. Si faltan estos datos, usa el nombre del archivo (por ejemplo, «Artista - Título.mp3»). Las carpetas ocultas se omiten.

**Pegel recuerda la lista** con todos los cambios y la vuelve a cargar en el siguiente inicio. Los archivos que ya no existen se descartan.

En la lista de reproducción:

- **+ Añadir:** añade archivos o carpetas al final. O sustituye la lista: abre una carpeta o un archivo de lista (M3U).
- **Arrastrar:** arrastra archivos y carpetas desde el gestor de archivos hasta la lista. Quedan justo donde los sueltas. Si los sueltas sobre el reproductor, se añaden al final y suenan enseguida.
- **Seleccionar:** un clic selecciona una canción, **Ctrl**+clic añade canciones sueltas, **Mayús**+clic selecciona un intervalo, **Ctrl+A** selecciona todo.
- **Reordenar:** arrastra las canciones seleccionadas a otra posición. Una línea muestra dónde quedarán.
- **− Quitar:** quita la selección (también con la tecla **Supr**), todo menos la selección, las canciones que no se pueden reproducir o la lista entera.
- **Lista:** guarda como archivo de lista (M3U), ordena por artista, título, álbum o carpeta, o invierte el orden.
- **Buscar:** escribe en el campo de búsqueda de arriba (o pulsa **Ctrl+F**). La lista solo muestra las canciones que coinciden. **Intro** reproduce la primera, **Esc** borra la búsqueda.

La música sigue sonando mientras editas. Si quitas la canción actual, suena hasta el final y después sigue la que ha ocupado su lugar.

## Reproducir

- **Doble clic** en una canción de la lista (o selecciónala y pulsa **Intro**) para reproducirla.
- **Reproducir** inicia la canción seleccionada o continúa tras una pausa. Si ya suena una canción, empieza desde el principio.
- **Pausa** detiene la música y la continúa con el segundo clic. **Stop** la detiene y vuelve al principio.
- **Siguiente** pasa a la canción siguiente. **Anterior** vuelve al principio de la canción o, durante los primeros 3 segundos, a la anterior.
- Con la **barra de progreso** saltas a un punto de la canción. El **volumen** se recuerda.
- Al terminar una canción, sigue automáticamente la siguiente. Los archivos que no se pueden reproducir se omiten y aparecen tachados en la lista.
- **Continuar donde lo dejaste:** Pegel recuerda la canción y el punto exacto. En el siguiente inicio, la canción está preparada ahí, en pausa: **Reproducir** continúa desde ese punto. (Nada empieza solo.) Para desactivarlo: menú → **Ajustes** → **Al iniciar, continuar donde lo dejé**.
- **Opus y WMA** se reproducen con el programa **FFmpeg**, que en Linux suele estar instalado (si no, instala el paquete `ffmpeg`) y en Windows viene incluido. Si falta, Pegel te avisa al reproducir.
- **Calidad de sonido:** los formatos sin pérdida como FLAC se leen sin pérdida, también con 24 bits y frecuencias de muestreo altas. Si un archivo tiene una frecuencia distinta a la del dispositivo de salida (lo típico: música a 44,1 kHz, sistema a 48 kHz), Pegel la convierte con un método de alta calidad (remuestreo FFT, como en los programas de estudio), limpio hasta los tonos más altos. Si las frecuencias coinciden, los datos pasan sin cambios.
- **Igualar volumen (ReplayGain):** muchos archivos de música llevan un dato que indica lo fuertes que suenan en comparación con otros (lo escriben, por ejemplo, los programas de copia o de etiquetas). Pegel lo usa para igualar el volumen, así no tienes que ajustarlo en cada canción. Menú → **Ajustes** → **Igualar volumen**:
  - **Automático** (predeterminado): los álbumes conservan su equilibrio; un interludio suave sigue siendo suave. En modo aleatorio, cada canción cuenta por separado.
  - **Todas las canciones igual de fuertes** o **Todos los álbumes igual de fuertes**.
  - **Desactivado**.
  El volumen solo sube hasta donde no hay distorsión. Las canciones sin este dato se quedan como están.
- **Portada:** si una canción tiene portada, Pegel la muestra a la izquierda de la pantalla del reproductor (más pequeña si el reproductor es estrecho; si es muy estrecho, no aparece), abajo a la izquierda en la biblioteca para la canción o el álbum seleccionado, y en los controles multimedia del sistema. Pegel usa primero la imagen incrustada en el archivo y, si no la hay, una imagen de la misma carpeta como `cover.jpg`, `folder.jpg` o `front.jpg` (también `.png`, en mayúsculas o minúsculas). Las copias reducidas se guardan en la carpeta de datos, en `covers/`, para que la próxima vez vaya más rápido.

### Aleatorio y repetición

- **Aleatorio** (botón de las flechas cruzadas o tecla **S**) mezcla la lista como una baraja: cada canción suena una vez antes de que algo se repita. **Anterior** lleva a la canción que de verdad sonó antes.
- **Repetir** (botón de la flecha circular o tecla **R**) cambia con cada pulsación: **no** → **toda la lista** → **solo esta canción** (aparece un pequeño **1** en el botón) → no.
- Ambos ajustes se recuerdan.

### Atajos de teclado

| Tecla | Efecto |
|---|---|
| Barra espaciadora | reproducir / pausa |
| ← → | 5 segundos atrás / adelante |
| ↑ ↓ | más alto / más bajo |
| Z (o Y) · X · C · V · B | anterior · reproducir · pausa · stop · siguiente |
| S | aleatorio sí/no |
| R | cambiar la repetición |
| Intro | en la lista: reproducir la canción seleccionada |
| Supr | en la lista: quitar las canciones seleccionadas |
| Ctrl+A · Ctrl+F | en la lista: seleccionar todo · buscar |

En la lista, ↑ ↓ seleccionan una canción. Los atajos no funcionan mientras escribes en un campo de texto.

### Teclas multimedia

Las teclas multimedia del teclado (**reproducir/pausa**, **siguiente**, **anterior**, **stop**) controlan Pegel, aunque haya otro programa delante. Para ello, Pegel se registra en el sistema como reproductor multimedia (en Linux mediante la interfaz estándar MPRIS); la canción actual aparece entonces también en los controles multimedia del escritorio. Las **teclas de volumen** se dejan a propósito para el ordenador: ahí regulas el volumen general y el de Pegel, aparte, en el reproductor.

**Pausar cuando suene otro programa:** si, por ejemplo, empieza un vídeo en el navegador, Pegel se pausa solo. Cuando pausas el vídeo, termina o cierras la pestaña, Pegel continúa a los 2 segundos aproximadamente, pero solo si se había pausado por sí mismo. Las interrupciones breves (por ejemplo, los navegadores indican «en pausa» un instante al cambiar de pestaña) no tienen efecto. Así solo suena una cosa a la vez y las teclas multimedia controlan siempre lo que está sonando. Para desactivarlo: menú (botón de la paleta) → **Ajustes** → **Pausar cuando suene otro programa**.

## Biblioteca

La biblioteca es toda tu colección, independiente de la lista de reproducción. Se abre con **BIB** en el reproductor.

- **Indicar las carpetas de música:** a la izquierda, en «Fuentes», haz clic en **Carpetas de música** y después en **+ Añadir carpeta de música**. Pegel lee la carpeta y sus subcarpetas en segundo plano. Abajo a la derecha se ve el progreso.
- **Rápida en el siguiente inicio:** Pegel recuerda la información leída. Al iniciar solo busca archivos nuevos, modificados o borrados. Si una carpeta no está disponible en ese momento (p. ej. un disco externo), sus canciones siguen en la biblioteca. **Volver a leer** revisa de nuevo todas las carpetas. **Quitar** saca una carpeta de la biblioteca; los archivos no se tocan.
- **Vistas:** **Todas**, **Artistas**, **Álbumes**, **Géneros** y **Recientes**. Un doble clic en un artista, álbum o género muestra sus canciones. **← Volver** o la tecla de retroceso te lleva atrás.
- **Ordenar:** haz clic en el título de una columna; otro clic invierte el orden.
- **Buscar:** el campo de búsqueda encuentra título, artista, álbum, género y año. Varias palabras acotan el resultado, p. ej. «björk 1997». **Ctrl+F** lleva al campo de búsqueda mientras usas la biblioteca.
- **Reproducir una canción:** un doble clic la añade al final de la lista y la reproduce enseguida. El resto de la lista se conserva.
- **▶ Reproducir** sustituye la lista por la selección, **+ Añadir** pone la selección al final de la lista. Si no hay nada seleccionado, se aplica a todo lo que se muestra. Se selecciona como en la lista (Ctrl, Mayús, Ctrl+A).

## Jellyfin

Si tu música está en un servidor [Jellyfin](https://jellyfin.org), Pegel puede reproducirla desde allí y descargar canciones sueltas.

- **Conectar:** en la biblioteca, a la izquierda, en «Jellyfin», haz clic en **Conexión**. Escribe la dirección del servidor (p. ej. `http://192.168.1.20:8096`), el usuario y la contraseña, y pulsa **Iniciar sesión**. Pegel solo guarda una clave de acceso, no tu contraseña. **Cerrar sesión** invalida la clave.
- **Explorar y escuchar:** **Todas**, **Artistas**, **Álbumes** y **Géneros** funcionan igual que con tus carpetas de música. También reproducir, añadir y el doble clic. Las canciones se transmiten en su calidad original, sin convertirlas. También puedes avanzar y retroceder.
- **Descargar:** selecciona canciones o un álbum (o abre un álbum) y haz clic abajo en **⤓ Descargar**. Las canciones descargadas llevan un ✓ y aparecen en **Descargadas**. También se reproducen sin conexión con el servidor; Pegel usa entonces el archivo automáticamente.
- **Carpeta de descargas:** de forma predeterminada es `Jellyfin` dentro de la carpeta de música de tu usuario; puedes cambiarla en **Conexión**. Las canciones se guardan como `Artista/Álbum/01 - Título.flac`. **✕ Borrar descarga** (en «Descargadas») elimina el archivo. En el servidor todo sigue igual.
- **Sin conexión:** la lista de canciones se conserva de la última vez. Las canciones no descargadas se omiten al reproducir.
- **Actualizar la lista:** ocurre en cada inicio. Para traer enseguida los álbumes nuevos del servidor, usa **Recargar canciones** en «Conexión».
- Para reproducir, Pegel necesita **FFmpeg** (como con Opus y WMA). El ajuste de volumen del servidor se aplica si «Igualar volumen» está activado.

## Espectro

Durante la reproducción, 20 barras luminosas bailan debajo del tiempo en el reproductor: a la izquierda los graves, a la derecha los agudos. Las líneas claras de arriba muestran un instante los últimos picos. Un **clic en el espectro** lo desactiva y lo vuelve a activar. Si está desactivado o el reproductor está plegado, Pegel ni siquiera lo calcula.

## Ecualizador

Diez controles de 31 Hz (graves profundos) a 16 kHz (agudos finos) y, a la izquierda, la **preamplificación**. Cada control sube o baja hasta 12 dB. El cambio se oye enseguida, también en mitad de una canción.

- **ON/OFF** activa y desactiva el ecualizador. Los ajustes se conservan.
- **Arrastra** un control, muévelo en pasos de 1 dB con la **rueda del ratón** o ponlo a 0 con un **doble clic**. Arriba a la derecha aparece un momento el valor.
- **Preajustes** abre un menú: en **Perfiles de sonido**, los incluidos (Rock, Pop, Jazz, Clásica, Electrónica, Hip hop, Más graves, Más agudos, Volumen bajo, Auriculares, Altavoces pequeños, Voz y pódcast), y en **Mis preajustes**, los que hayas guardado. Abajo del todo puedes **guardar** el ajuste actual con un nombre propio; **Eliminar mis preajustes** los borra.
- Si subes mucho los controles, baja un poco la preamplificación; de lo contrario, el sonido puede distorsionar. Los perfiles incluidos ya lo tienen en cuenta.

El espectro muestra el sonido después del ecualizador, es decir, lo que oyes.

## Skins (aspecto)

El botón de la **paleta de colores** del reproductor (junto a ↺) abre el menú. Las entradas con ▸ tienen submenús: **Ventanas**, **Skins de Pegel**, **Mis skins**, **Skins clásicos (.wsz)**, **Idioma** y **Ajustes**. Un clic en un skin lo cambia al momento; Pegel recuerda tu elección.

Se incluyen siete diseños propios de Pegel: **Grafito** (predeterminado), **Phosphor** (pantalla verde de terminal), **Casete** (equipo hi-fi cálido en crema y nogal), **Polar** (claro, con pantalla LCD), **Neon**, **Mar profundo** y **Alto contraste** (especialmente fácil de leer).

**Crear tus propios skins:**

1. En el menú, en **Mis skins**, haz clic en **Abrir la carpeta de skins …**. Pegel crea ahí la plantilla `ejemplo.css`, con todos los colores y breves explicaciones.
2. Copia la plantilla, p. ej. como `mi-skin.css`, escribe un nombre propio arriba, junto a «Name:», y cambia los colores. Puedes borrar las líneas que no necesites: para ellas se usa el diseño predeterminado.
3. En el menú, en **Mis skins**, haz clic en **Recargar** y elige tu skin. Después de cada cambio en el archivo basta con volver a pulsar **Recargar**.

Un skin solo cambia colores (y, si quieres, tipos de letra). Usa solo ideas propias, no gráficos ni diseños de otros programas.

### Skins clásicos (.wsz)

Pegel también puede mostrar skins clásicos en el conocido formato `.wsz`. **Pegel no incluye ninguno de estos skins.** Si tienes uno, añádelo así:

- en el menú, en **Skins clásicos (.wsz)**, haz clic en **Añadir skin clásico …** y elige el archivo `.wsz`, **o**
- arrastra el archivo `.wsz` desde el gestor de archivos hasta una ventana de Pegel.

Pegel comprueba el archivo, guarda una copia en la carpeta de skins (subcarpeta `klassisch`) y activa el skin enseguida. El reproductor, el ecualizador y la lista se dibujan entonces con las imágenes del skin. En el reproductor: botones, tiempo, título en movimiento, volumen, balance, barra de progreso, mono/estéreo, aleatorio/repetir y el espectro con los colores del skin. La lista y la biblioteca usan los colores de lista del skin.

- **Menú** en el reproductor clásico: el botón pequeño arriba a la izquierda, en la barra de título. En **Ventanas** están también la lista, el ecualizador, la biblioteca y la información.
- **Balance:** el control pequeño junto al volumen desplaza el sonido a la izquierda o a la derecha. En el centro encaja; un doble clic lo centra.
- **Tamaño:** en el menú, en **Tamaño**, hay **1×, 2×, 3×**. Los skins clásicos son muy pequeños (275 × 116 píxeles), por eso el valor predeterminado es 2×.
- **Ecualizador:** dibujado por completo con las imágenes del skin: controles (arrastrar, rueda del ratón, doble clic = 0 dB), **ON** lo activa y desactiva, la curva muestra el ajuste, **PRESETS** abre los preajustes. El botón **AUTO** no tiene función en Pegel.
- **Lista de reproducción:** en el marco del skin. Abajo a la izquierda, **+** (añadir) y **−** (quitar) abren los menús; abajo a la derecha, el menú de la lista (guardar, abrir, ordenar); al lado, los botones pequeños, el número de canciones, la duración total y el tiempo.
- **La biblioteca y la información** también reciben el marco y los colores del skin.

## Ventanas

El reproductor, el ecualizador, la lista y la biblioteca son ventanas independientes:

- **Mover:** arrastra la barra de título. Las ventanas se acoplan entre sí y al borde de la pantalla.
- **Mover juntas:** al mover el reproductor, se mueven con él todas las ventanas acopladas.
- **Mostrar/ocultar:** con los botones **EQ**, **PL** y **BIB** del reproductor o con **×** en la barra de título.
- **Plegar:** con la raya de arriba en la barra de título o con un doble clic en ella. La ventana se reduce a su barra de título. El reproductor solo se puede plegar, no ocultar.
- **A la barra de tareas:** el botón con la raya abajo del reproductor envía Pegel con todas sus ventanas a la barra de tareas. Un clic en Pegel en la barra de tareas lo recupera todo.
- **Cambiar el tamaño:** todas las ventanas, con el tirador de abajo a la derecha. En un reproductor más grande crecen también el espectro y el título; en el ecualizador, los controles son más largos. El reproductor y el ecualizador no pueden ser más pequeños que su tamaño básico. Las ventanas acopladas debajo o a la derecha se desplazan con ellos. Los bordes se ajustan a otras ventanas y al borde de la pantalla, así es fácil que la lista tenga justo el ancho del reproductor. Con **Mayús** pulsada no se ajustan.
- **Restablecer:** el botón ↺ del reproductor recupera la disposición predeterminada.
- **Información:** el botón **INFO** del reproductor muestra este manual. En el primer inicio se abre solo.
- **Cerrar:** el botón **⏻** arriba a la derecha del reproductor.

Las posiciones y la visibilidad se recuerdan.

## Previsto

- otra fuente de música: Navidrome
- aplicación para Android con una interfaz adaptada

## Para desarrolladores

Cómo compilar Pegel y cómo está hecho se explica en el [README en inglés](README.md).

## Licencia

Titular de los derechos: **Valen-Projects** (contacto a través de las [Issues](https://github.com/Valen-projects/pegel/issues)).

[GPL-3.0-or-later](LICENSE), sin condiciones adicionales.

- Puedes usar, modificar y compartir Pegel libremente. Si compartes versiones modificadas, también deben estar bajo la GPL y con el código fuente abierto.
- Solo el texto de la licencia es vinculante.

Pegel contiene componentes de otros proyectos libres; sus licencias están en [DRITTANBIETER-LIZENZEN.txt](DRITTANBIETER-LIZENZEN.txt).

Pegel es un proyecto independiente. No tiene relación con otros reproductores de música y no usa nombres, logotipos ni gráficos ajenos.
