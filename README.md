<div align="center">

<img src="docs/banner.png" alt="Tein" width="100%">

<br>

**Reproductor de música para Android, Windows, Linux y FreeBSD, hecho en Rust.**
Tu biblioteca, un buscador por plataforma y descargas de música en una sola app. Admite enlaces de YouTube, SoundCloud, Audius, Spotify y Apple Music.

<br>

<a href="https://github.com/Maurezg7/Tein/releases/latest/download/Tein.apk"><img src="https://img.shields.io/badge/Android-APK-8b5cf6?style=for-the-badge&logo=android&logoColor=white" alt="Descargar para Android" height="40"></a>
<a href="https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/Tein-1.8.0-windows-x64.zip"><img src="https://img.shields.io/badge/Windows-ZIP-0078d7?style=for-the-badge&logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiI+PHBhdGggZmlsbD0iI2ZmZiIgZD0iTTAgMGg3LjZ2Ny42SDB6bTguNCAwSDE2djcuNkg4LjR6TTAgOC40aDcuNlYxNkgwem04LjQgMEgxNlYxNkg4LjR6Ii8+PC9zdmc+" alt="Descargar para Windows" height="40"></a>
<a href="#instalación-en-pc"><img src="https://img.shields.io/badge/Linux-deb%20·%20rpm%20·%20Arch%20·%20Void-f9a825?style=for-the-badge&logo=linux&logoColor=white" alt="Descargar para Linux" height="40"></a>
<a href="https://github.com/Maurezg7/Tein/releases/download/bsd-v1.8.0/tein-1.8.0-freebsd-x86_64.tar.xz"><img src="https://img.shields.io/badge/FreeBSD-tar.xz-ab2b28?style=for-the-badge&logo=freebsd&logoColor=white" alt="Descargar para FreeBSD" height="40"></a>

Versión 1.8.0 · <a href="#instalación-en-pc">Todos los paquetes de PC</a> · <a href="https://github.com/Maurezg7/Tein/releases">Releases</a> · <a href="https://maurezg7.github.io/Tein/site/#descargas">Sitio web</a>

<br><br>

![Rust](https://img.shields.io/badge/Rust-2024-000000?style=flat-square&logo=rust&logoColor=white)
![Android](https://img.shields.io/badge/Android-8.0%20a%2015-3DDC84?style=flat-square&logo=android&logoColor=white)
![Slint](https://img.shields.io/badge/UI-Slint-2379F4?style=flat-square)
![APK](https://img.shields.io/badge/APK_universal-22.33%20MB-8b5cf6?style=flat-square)
![Licencia](https://img.shields.io/badge/licencia-MIT-a78bfa?style=flat-square)

</div>

---

## Capturas

<div align="center">
  <img src="site/img/temas/32.webp" width="19%" alt="Biblioteca con el tema Retro Synthwave">
  <img src="site/img/temas/64.webp" width="19%" alt="Biblioteca con el tema Reino Flotante">
  <img src="site/img/temas/12.webp" width="19%" alt="Biblioteca con el tema Frutiger Aero">
  <img src="site/img/temas/68.webp" width="19%" alt="Biblioteca con el tema Gruta de Cristal">
  <img src="site/img/temas/69.webp" width="19%" alt="Biblioteca con el tema Art Déco">
  <br><sub>Cada tema cambia la app entera: su obra de arte de fondo, la tipografía de los títulos y los colores.</sub>
  <br><br>
  <img src="site/img/skins/base-2.91.webp" width="19%" alt="Skin base de Winamp 2.91">
  <img src="site/img/skins/MacOSXAqua1-5.webp" width="19%" alt="Skin Mac OS X Aqua">
  <img src="site/img/skins/XMMS-Turquoise.webp" width="19%" alt="Skin XMMS Turquoise">
  <img src="site/img/skins/TopazAmp1-2.webp" width="19%" alt="Skin TopazAmp">
  <img src="site/img/skins/Green-Dimension-V2.webp" width="19%" alt="Skin Green Dimension">
  <br><sub>Skins <code>.wsz</code> importadas, dibujadas con sus propios bitmaps. Son de sus autores, del <a href="https://skins.webamp.org/">Winamp Skin Museum</a>; Tein no incluye ninguna.</sub>
  <br><br>
  <img src="site/img/pc-synthwave.webp" width="49%" alt="Tein en la PC con el tema Retro Synthwave">
  <img src="site/img/pc-galeria.webp" width="49%" alt="Galería de temas en la PC">
  <br><sub>En PC y notebooks: barra lateral, barra de reproducción y panel de Reproduciendo, Letras y Cola.</sub>
</div>

## Funciones

<table>
<tr>
<td width="50%" valign="top">

### Reproductor
- Interfaz adaptable: celulares chicos y grandes, tablets en vertical y horizontal
- Fondo del reproductor con la portada desenfocada, o con la obra del tema cuando la canción no tiene portada
- Play / pausa, anterior / siguiente y barra de progreso
- Aleatorio y repetir (todo / una); volumen con las teclas del teléfono y control en pantalla en PC y tablet
- Temporizador de apagado: 15, 30 o 60 minutos
- Mini reproductor: deslizá a los lados para cambiar de canción
- Accesos a cola y ecualizador desde el reproductor
- Cola editable: reproducir a continuación, agregar, quitar
- Segundo plano con controles en la notificación y la pantalla de bloqueo. En Android 10 o superior, expandí el control multimedia y arrastrá la barra para saltar a otro segundo (la presentación depende del teléfono).
- Controles de auriculares y pausa al desconectarlos
- Si otra app reproduce audio o video, Tein se pausa, espera y retoma sola desde el mismo segundo cuando la otra termina
- **Ecualizador** de 10 bandas + preamp con gráfico en vivo, 10 presets (incluyendo Winamp Full), velocidad de reproducción, balance L/R y crossfade
- **Visualizador real** conectado al audio (espectro FFT con picos que caen y osciloscopio al tocarlo), display LCD con `kbps`/`kHz`, `STEREO/MONO`, marquesina, tiempo restante y modo compacto Windowshade
- **Letras sincronizadas** (`.lrc` o embebidas), orden y vista por carpetas, importar/exportar listas `.m3u` y **widget en pantalla de inicio** (Android)
- **88 temas, cada uno con una obra de arte**: una de las 54 escenas vectoriales de fondo, pintada con la paleta del tema, y la tipografía de sus títulos, aplicadas a toda la interfaz (paneles de vidrio sobre el arte, campos de texto claros u oscuros según el tema). Se eligen en la **galería Temas**, agrupada por familias como un explorador de skins, con vista previa en vivo de cada tema y el botón **Sorpréndeme**. En PC y notebooks la interfaz tiene barra lateral, barra inferior de reproducción y panel de Reproduciendo / Letras / Cola.
- **Skins `.wsz` de Winamp de verdad**: Tein dibuja la ventana principal clásica con los bitmaps de la skin (botones, números del tiempo, marquesina con su propia fuente, `kbps`/`kHz`, mono/estéreo, posición, volumen, balance, aleatorio/repetir, EQ/PL y barra de título) y toma su paleta, LCD y colores del visualizador para el resto de la app. Se importan y eligen en **Temas → Mis skins**, con la miniatura de cada una.
  - Esenciales: Violeta, Océano, Esmeralda, Atardecer, Rosa, Negro puro y Nube (clara)
  - Winamp: Winamp Clásico, Winamp Bento, Amp Matrix, Amp Neón, Amp Lava y Amp Hielo (bordes rectos y colores fosforescentes), y los inspirados en skins del [Winamp Skin Museum](https://skins.webamp.org/): Amp Circuito, Amp Búnker, Amp 8-bit, Amp Terminal, Amp Infierno, Amp Glow, Amp Denim, Amp Biomecánico, Amp Refresco, Amp Aventura y Amp Acero
  - Frutiger: Frutiger Aero, Frutiger Eco, Frutiger Aurora, Aero Oscuro y Frutiger Metro (degradados, botones con brillo de vidrio y un tema claro)
  - Retro: Sega 16-bit, Windows XP, XP Luna, Retro 70s, Retro Synthwave, Vice Neón y Vaporwave
  - Fantasía y terror: Dark Fantasy, Light Fantasy, Xenomorfo, Nostromo, Terror, Terror Niebla, Binario, Horror Cósmico, Abismo Antiguo, Infierno Marciano y Vampiro
  - Héroes: Héroe Arácnido, Caballero Nocturno, Hombre de Acero, Armadura de Hierro, Titán Esmeralda, Capitán Escudo, Velocista y Amazona
  - Juegos: Fontanero 8-bit, Laberinto Arcade, Robot Azul, Erizo Veloz, Anillo Espacial, Subsuelo Pixel, Consola Azul 2000, Consola Verde, Cartucho 64, Marsupial Tropical, Supervivencia Gótica, Mundo de Bloques (tierra y pasto, inspirado en Minecraft) y Gruta de Cristal (cavernas y gemas, inspirado en Terraria)
  - Animación: Familia Amarilla, Reino Flotante (islas de aventura), Casete del Parque y Barrio de Papel (collage)
  - Elegantes, con títulos en una serif de alto contraste: Art Déco, Esmeralda Déco y Medianoche (abanico dorado), Mármol Carrara (claro) y Mármol Negro, Terciopelo (telón de teatro), Seda Perla (claro) y Oro Rosa, Champán y Rosé (copas con burbujas), Jardín Zen (claro) y Tinta China (cerezo y montañas de tinta)
  - Estaciones: Primavera, Verano, Otoño e Invierno
  - Las obras son escenas originales: ningún tema usa personajes ni logos de las franquicias.

</td>
<td width="50%" valign="top">

### Biblioteca
- MP3, M4A/AAC, FLAC, OGG y WAV
- Vistas por canciones, artistas, álbumes y listas
- Buscador instantáneo en tu música
- Favoritas y listas de reproducción propias
- Menú **⋮** en la biblioteca, la cola y el reproductor: editá título, artista y álbum sin perder la portada, o elegí **Eliminar archivo…** y confirmá. **Quitar de la cola** no borra el archivo.
- **Selección múltiple:** mantené apretada una canción de la Biblioteca, marcá varias y borralas juntas con una sola confirmación, o añadilas a la cola.
- Editá con libertad: nombre y artista de un álbum entero, nombre de un artista o de una lista, y la **foto de portada** de canciones, álbumes, artistas y listas con una imagen de tu galería
- Portadas en todas las listas y cuadrícula de álbumes, artistas y listas
- **Completar datos y portada**: busca título, artista, álbum, año y portada y los guarda en el archivo (una canción o un artista/álbum/lista entero)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Descargas
- En **Descargar**, buscá por nombre en YouTube y bajá con un toque. **Historial** lista lo que ya bajaste.
- Elegí **Apple Music** para buscar la canción por nombre en el catálogo gratuito de iTunes (título, artista y portada); el audio se baja de la coincidencia en YouTube.
- Elegí **Spotify** para buscar por nombre en su catálogo público, sin cuenta (título, artista y portada); el audio también se baja de la coincidencia en YouTube. Usa la misma consulta que el reproductor web de Spotify, que no es una API oficial: si deja de responder, pegá el enlace de la canción.
- Elegí **SoundCloud** o **Audius** para buscar por nombre, o pegá un enlace público. SoundCloud solo descarga MP3 que el autor distribuye en su feed RSS; para pistas de solo escucha, usá el botón de enlace para abrir SoundCloud. Las listas muestran las pistas visibles en su página pública.
- Audius muestra pistas con descarga pública habilitada, sin acceso restringido. Se guarda el formato original si es compatible. No se convierten streams en archivos descargables.
- Pegá links de videos o playlists de YouTube. Aunque el enlace sea largo, el botón **Buscar** queda visible y se envía el texto completo.
- Links de Spotify y Apple Music: canción, álbum o playlist
- **Bajar todo** en resultados de una colección. YouTube y Spotify admiten listas de más de 100 temas; la disponibilidad depende de la plataforma.
- Cada playlist se guarda en su carpeta `Música/Tein/<playlist>` y se crea como lista en la app
- M4A de YouTube, MP3 de SoundCloud y formatos compatibles de Audius, con título, artista y portada si la fuente la ofrece
- Antes de la primera descarga Tein pregunta dónde guardar: memoria interna, **tarjeta SD** u otra carpeta. Se cambia cuando quieras en **Ajustes → Cambiar carpeta**
- Por defecto se guardan en `Música/Tein` y aparecen solas en la biblioteca
- Si el proveedor está saturado, Tein frena las consultas a ese host. Permite hasta 512 descargas por tanda y transfiere una por vez; tu biblioteca local no necesita Internet.
- Si YouTube corta una descarga (403), sigue con otro cliente desde donde quedó

</td>
<td width="50%" valign="top">

### Liviana
- Núcleo nativo en Rust, sin Electron ni WebView
- Las 54 escenas de fondo se dibujan con vectores, sin imágenes. Las 9 tipografías incluidas (VT323 y 8 de títulos en versiones reducidas) suman 314 KB
- **Peso de descarga:** el APK firmado de **1.7.0 pesa 22,33 MB** (22.328.913 bytes; 21,29 MiB). Conserva ARM de 32 y 64 bits. Las bibliotecas van comprimidas y Android extrae solo la arquitectura que usa al instalar; el espacio instalado es distinto.
- Sin cuentas, sin anuncios, sin rastreo
- Todo se guarda en el teléfono

</td>
</tr>
</table>

> Spotify y Apple Music: Tein lee metadatos públicos y busca una coincidencia en YouTube. No extrae audio con DRM ni garantiza que la grabación coincida. Descargá únicamente contenido que tengas permiso de guardar.

### Completar datos y portadas

Tocá **⋮** en una canción, artista, álbum o lista y elegí la opción para completar los datos y la portada. Tein usa el nombre del archivo o las etiquetas que ya tenga, limpia cosas como "(Official Video)" y busca en:

| Fuente | Qué aporta | Clave |
|---|---|---|
| [iTunes Search](https://performance-partners.apple.com/search-api) | Título, artista, álbum, año y portada 600×600 | No |
| [Deezer](https://developers.deezer.com/api) | Álbum y portada grande | No |
| [MusicBrainz](https://musicbrainz.org) + [Cover Art Archive](https://coverartarchive.org) | Datos del lanzamiento original y portada | No |
| [AcoustID](https://acoustid.org) | Reconoce la canción **por el sonido** (huella Chromaprint) | Sí |

El reconocimiento por sonido se usa cuando el nombre no alcanza (por ejemplo `audio_123.mp3`). Se activa compilando con una clave gratuita de AcoustID: `ACOUSTID_KEY=tu_clave ./build-apk.sh`.

En Android 11 o superior, si Android impide editar o borrar un archivo de otra app, Tein abre **Acceso a todos los archivos**. Si decidís habilitarlo, volvé a Tein y repetí la operación.

[Revisión de seguridad de la versión 1.4: correcciones, permisos y dependencias](docs/revision-1.4.md).

## Instalación en PC

La [edición de escritorio 1.8.0](https://github.com/Maurezg7/Tein/releases/tag/desktop-v1.8.0) es para **PC Intel/AMD de 64 bits**. Usá el paquete de tu sistema; no necesitás Rust.

| Sistema | Descarga | Desde la carpeta de descarga |
|---|---|---|
| Windows 10/11 x64 | [ZIP portátil](https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/Tein-1.8.0-windows-x64.zip) | Extraé el ZIP y abrí **Tein.exe**. No requiere administrador; no tiene firma Authenticode. |
| Debian 12 o posterior | [.deb](https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/tein_1.8.0-1_amd64.deb) | `sudo apt install ./tein_1.8.0-1_amd64.deb` |
| Fedora | [.rpm](https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/tein-1.8.0-1.x86_64.rpm) | `sudo dnf install ./tein-1.8.0-1.x86_64.rpm` |
| Arch Linux | [.pkg.tar.zst](https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/tein-1.8.0-1-x86_64.pkg.tar.zst) | `sudo pacman -U ./tein-1.8.0-1-x86_64.pkg.tar.zst` |
| Void Linux **glibc** | [.xbps](https://github.com/Maurezg7/Tein/releases/download/desktop-v1.8.0/tein-1.8.0_1.x86_64.xbps) | `xbps-rindex -a ./tein-1.8.0_1.x86_64.xbps` y luego `sudo xbps-install --repository="$PWD" tein` |

**Primer uso:** Tein escanea la carpeta Música de tu cuenta (en Linux respeta `XDG_MUSIC_DIR`) y la carpeta elegida en **Ajustes → Cambiar carpeta**. Incluye el reproductor, las listas, el buscador, las descargas, el ecualizador y las skins de Android. En Linux aparece en el menú de aplicaciones y también se abre con `tein`. Los controles de notificación y de pantalla bloqueada de Android no se trasladan al escritorio.

Los paquetes de Linux necesitan una sesión gráfica y una salida de audio ALSA (puede ser PipeWire o PulseAudio con compatibilidad ALSA). Instalan Zenity para los selectores de archivos. Si el controlador gráfico no ofrece OpenGL, probá `SLINT_BACKEND=winit-software tein`. No son para ARM ni para Void musl. Para verificar la descarga, compará su SHA-256 con **SHA256SUMS** en la release.

## Instalación en FreeBSD

Hay un [binario para FreeBSD 14 x86-64](https://github.com/Maurezg7/Tein/releases/tag/bsd-v1.8.0). Se compila y se abre en una máquina virtual FreeBSD 14.3 con pantalla virtual; no se probó el sonido ni en hardware real.

```sh
pkg install alsa-lib alsa-plugins fontconfig libxkbcommon mesa-libs libX11 libxcb libXcursor libXrandr libXi libXrender
tar -xf tein-1.8.0-freebsd-x86_64.tar.xz
./tein-1.8.0-freebsd-x86_64/tein
```

OpenBSD y NetBSD no tienen binario; hay que compilar desde el código con `cargo build --release --bin tein-desktop` y no están probados.

## Instalación en Android

1. Descargá **[Tein.apk](https://github.com/Maurezg7/Tein/releases/latest/download/Tein.apk)** desde el celular.
2. Abrilo y aceptá *Instalar apps desconocidas* si Android lo pide.
3. Dale permiso de música y notificaciones al abrir Tein.

## Compatibilidad

Tein funciona en **Android 8.0 (Oreo) hasta Android 15**, en celulares de **32 y 64 bits**. El APK trae las dos versiones (`armeabi-v7a` y `arm64-v8a`) y Android instala la que corresponde.

El **Samsung Galaxy A13** es un dispositivo objetivo, no un teléfono probado físicamente. Algunos equipos tienen sistema de 32 bits aunque el procesador sea de 64; por eso el APK incluye ambas arquitecturas.

| Android | Versión | Estado |
|---|---|---|
| 8.0 – 8.1 | Oreo (API 26–27) | ✅ Probado en emulador (Android 8.0) |
| 9 – 11 | Pie, 10, 11 | ✅ Probado en emulador (Android 11, versión de 32 bits) |
| 12 – 13 | API 31–33 | ✅ Probado en emulador (Android 12) |
| 14 – 15 | API 34–35 | ✅ Probado en emulador (Android 15) |
| 7.x o anterior | — | ❌ No soportado |

Para otros celulares o tablets, comprobá la versión de Android y la arquitectura del sistema. Las pruebas de emulador no certifican cada modelo ni la escritura en una tarjeta SD física.

No funciona en celulares x86 de 32 bits ni con Android 7 o anterior.


Si usás la ubicación predeterminada, Tein intenta guardar en `Música/Tein`. Si Android no deja escribir ahí, usa su carpeta propia. También podés elegir otra ubicación en **Ajustes → Cambiar carpeta**.

## Compilar

Requisitos: Rust, Android SDK (platform 34 y build-tools 34), **Android NDK r30** (`30.0.16248370`), Java 17 y `cargo-ndk`.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
export ANDROID_HOME=~/android-sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370

./build-apk.sh                      # arm64-v8a + armeabi-v7a (celulares)
./build-apk.sh arm64-v8a x86_64     # 64 bits + emulador
```

El APK queda en `target/apk/tein.apk`. Para instalarlo: `adb install -r target/apk/tein.apk`.
También se puede compilar con Gradle: `cd android && ./gradlew assembleRelease`.

<details>
<summary>Notas de compilación</summary>

- Con NDK anteriores a r30 la app compila pero se cierra al abrir (`cannot locate symbol __hash_memory`).
- Slint usa Skia en Android y no hay binarios precompilados de Skia para `armeabi-v7a`. El script compila Skia desde el código para esa arquitectura (tarda unos minutos la primera vez y necesita `ninja` y `python3`) y usa el `libclang` del NDK para generar los bindings.
- Sin un almacén de release se usa una firma de desarrollo, que no permite actualizar la app oficial. Para publicar, usá el almacén existente con `TEIN_KEYSTORE`, `TEIN_KEYSTORE_PASSWORD` y, si corresponde, `TEIN_KEY_ALIAS` y `TEIN_KEY_PASSWORD`. No guardes la clave ni sus contraseñas en git. Para publicar todas las descargas juntas, mirá [Publicar una versión](#publicar-una-versión).

</details>

## Desarrollo en PC

```bash
cargo run --bin tein-desktop
cargo test --lib                       # tests offline
TEIN_SHOTS=/tmp/capturas cargo test --lib shots -- --ignored --nocapture   # capturas sin dispositivo (opciones en src/shots.rs)
python3 tools/art-paths.py             # regenera las formas de las obras (ui/art-paths.slint)
TEIN_TEST_AUDIO=/ruta/a/ejemplo.m4a cargo test --lib -- --include-ignored --test-threads=1
```

Para generar paquetes y probar una instalación aislada, consultá la [guía de empaquetado](packaging/desktop/README.md).

## Publicar una versión

1. Subí `version` y `version_code` en `Cargo.toml` y agregá la sección `## <versión>` a [NOVEDADES.md](NOVEDADES.md).
2. Hacé push a `main` y ejecutá **Actions → Publicar versión → Run workflow**, o hacé push de la etiqueta `v<versión>`.

El workflow compila el APK firmado (ARM de 32 y 64 bits), el ZIP de Windows, los paquetes `.deb`, `.rpm`, Arch y Void, y el binario de FreeBSD. Comprueba que Tein abra y encuentre música en Linux y en FreeBSD, y solo si todo pasa publica las releases `v<versión>` (la última, con el APK), `desktop-v<versión>` y `bsd-v<versión>`, con sus SHA-256 y las novedades. Necesita estos secretos en **Settings → Secrets and variables → Actions**:

| Secreto | Qué contiene |
|---|---|
| `TEIN_KEYSTORE_BASE64` | El almacén de firma de las versiones publicadas, en base64: `base64 -w0 tein-release.jks` |
| `TEIN_KEYSTORE_PASSWORD` | La contraseña del almacén |
| `TEIN_KEY_ALIAS` | Opcional: el alias de la clave, si no es `tein` |
| `TEIN_KEY_PASSWORD` | Opcional: la contraseña de la clave, si no es la del almacén |
| `ACOUSTID_KEY` | Opcional: activa el reconocimiento por sonido |

Si el APK nuevo no tiene la firma del publicado, el workflow se detiene sin publicar nada, porque Android no lo instalaría encima de la versión anterior. Si la clave se perdió, ejecutalo marcando la opción de publicar con otra firma: quien tenga la app instalada va a tener que desinstalarla antes, y pierde las listas y los ajustes guardados en ella.

## Hecho con

| | |
|---|---|
| Interfaz | [Slint](https://slint.dev) |
| Audio | [Rodio](https://github.com/RustAudio/rodio) |
| Etiquetas y portadas | [Lofty](https://github.com/Serial-ATA/lofty-rs) |
| Huella de audio | [rusty-chromaprint](https://github.com/darksv/rusty-chromaprint) |
| Red | [ureq](https://github.com/algesten/ureq) + rustls |
| Android | NativeActivity + servicio de reproducción en Java |

## Licencia

[MIT](LICENSE)

Las fuentes tienen licencia SIL Open Font License: [VT323](ui/fonts/VT323-OFL.txt) (displays LCD), y para los títulos de los temas [Bangers](ui/fonts/Bangers-OFL.txt), [Cinzel](ui/fonts/Cinzel-OFL.txt), [Nunito](ui/fonts/Nunito-OFL.txt) y versiones reducidas de Orbitron ([Tein Orbit](ui/fonts/TeinOrbit-OFL.txt)), Press Start 2P ([Tein Pixel](ui/fonts/TeinPixel-OFL.txt)), Lilita One ([Tein Cartoon](ui/fonts/TeinCartoon-OFL.txt)), Righteous ([Tein Groove](ui/fonts/TeinGroove-OFL.txt)) y Playfair Display ([Tein Gala](ui/fonts/TeinGala-OFL.txt)), que llevan otro nombre porque la licencia reserva el original.

<div align="center">
<br>
<img src="docs/logo.svg" width="64" alt="">
</div>
