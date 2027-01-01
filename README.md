<p align="center">
  <img src="docs/logo.png" alt="VODKABOY: luna y nubes en ASCII" width="620">
</p>

<h1 align="center">dotfiles</h1>

<p align="center">
  Mi escritorio en CachyOS: niri + iNiR en estilo ASCII, en blanco y negro y con un solo color de acento.
</p>

<p align="center">
  <img alt="Versión" src="https://img.shields.io/badge/versi%C3%B3n-1.2.0-2f6f4e">
  <img alt="Sistema" src="https://img.shields.io/badge/CachyOS%20%C2%B7%20Arch-1793D1">
  <img alt="niri" src="https://img.shields.io/badge/niri-26.04-7F52FF">
  <img alt="iNiR" src="https://img.shields.io/badge/iNiR-3.3.1-555555">
  <img alt="Estado" src="https://img.shields.io/badge/estado-activo-success">
  <img alt="Licencia" src="https://img.shields.io/badge/licencia-GPL--3.0-yellow">
</p>

<p align="center">
  <img src="docs/capturas/escritorio.gif" alt="Los widgets ASCII en movimiento: reloj, medusa, fuego, lámpara de lava, bonsái y consumo del equipo" width="100%">
</p>

<p align="center">
  <a href="docs/capturas/escritorio.mp4">Ver en video</a> · <a href="docs/capturas/escritorio.png">Ver la foto grande</a>
</p>

Aquí está la configuración completa de mi escritorio: las ventanas, la barra, los widgets, la terminal y los temas de los programas. Todo comparte
una base gris oscuro (`#17171a`), blanco y negro, y **un solo color de acento** que sale del fondo de pantalla y cambia en todas partes a la vez.

**Versión 1.2.0** · CachyOS o Arch Linux · PC o laptop · Se instala con respaldo y se puede deshacer.

## Índice

- [Qué hace](#qué-hace)
- [Cómo se ve](#cómo-se-ve)
- [Requisitos](#requisitos)
- [Instalación paso a paso](#instalación-paso-a-paso)
- [Primeros pasos](#primeros-pasos)
- [Atajos](#atajos)
- [Personalizar](#personalizar)
- [Volver atrás](#volver-atrás)
- [Estructura del repositorio](#estructura-del-repositorio)
- [Problemas frecuentes](#problemas-frecuentes)
- [Ramas](#ramas)
- [Contribuir, seguridad y licencia](#contribuir-seguridad-y-licencia)

## Qué hace

| Parte | Para qué sirve |
|---|---|
| **Widgets ASCII** | Reloj, portada del disco, letra de la canción con karaoke y fuego, medusa, lámpara de lava, bonsái y consumo del equipo. Se pausan al jugar a pantalla completa. |
| **Un solo acento** | El color del fondo pasa a la barra, la terminal, Code, Spotify, Discord, OBS y OnlyOffice. También se puede fijar a mano. |
| **Selector de fondos** | Carrusel con los fondos, el color de acento y su intensidad. |
| **Escritorios sin tope** | Del último se pasa al primero, y al final de las ventanas hay un hueco con solo el fondo. |
| **Panel de juegos** | Los juegos de Steam, Epic y Lutris en una sola ventana. |
| **Volumen por aplicación** | Un control para cada programa. La música baja sola cuando suena otra cosa y vuelve al terminar. |
| **Mascota en Code** | Un gato ASCII que escribe contigo y avisa de errores y cambios de Git, más una página de inicio. |
| **Ficha y chuleta** | Los datos del equipo y todos los atajos, con buscador. |
| **Arranque y bloqueo** | Menú de inicio, pantalla de carga, inicio de sesión y bloqueo con el mismo estilo. |

## Cómo se ve

| | |
|---|---|
| Selector de fondos y color | <img src="docs/capturas/carrusel.png" alt="Carrusel de fondos con la paleta de acentos" width="640"> |
| Volumen de cada aplicación (`Win + F2`) | <img src="docs/capturas/volumen.png" alt="Panel con el volumen de cada aplicación" width="640"> |
| Chuleta de atajos (`Win + F1`) | <img src="docs/capturas/atajos.png" alt="Lista de atajos de teclado" width="640"> |

## Requisitos

- Un equipo con **CachyOS** o **Arch Linux**, conectado a internet. Sirve igual una PC o una laptop.
- Saber abrir una terminal y pegar comandos (`Ctrl + Shift + V`). No hace falta saber Linux.
- Unos 30 minutos (la primera vez se compilan los widgets).

Los widgets se adaptan solos al tamaño de la pantalla. Están comprobados en 1920×1080.

## Instalación paso a paso

Copia cada bloque, pégalo en la terminal y pulsa Enter. **No pases al siguiente si ves un `✗`**: el propio mensaje dice qué hacer.

**1. Descarga este repositorio.**

```bash
sudo pacman -S --needed git
git clone https://github.com/vodkaboyy/dotfiles.git ~/dotfiles
cd ~/dotfiles
```

**2. Prepara el equipo.** Revisa qué programas faltan y los instala. Pide tu contraseña: al escribirla no se ve nada, es normal.

```bash
scripts/preparar.sh
```

Si dice que falta **iNiR** (la barra), instálala con estos comandos, reinicia, y en la pantalla de inicio de sesión elige **niri**. Cuando veas la barra,
abre una terminal con `Win + Enter` y repite el paso 2.

```bash
git clone https://github.com/snowarch/inir.git ~/inir
cd ~/inir && ./setup install
```

**3. Mira qué va a cambiar.** Este paso no toca nada:

```bash
cd ~/dotfiles
scripts/instalar.sh --simular
```

**4. Copia la configuración.** Lo que ya tenías se guarda en una carpeta de respaldo:

```bash
scripts/instalar.sh
```

**5. Enciéndela.** Compila y activa los widgets, prepara Code y comprueba que todo quedó bien:

```bash
scripts/activar.sh
```

**6. Copia tus fondos** a `Imágenes/Wallpapers`, por ejemplo con una memoria USB. Los míos no están aquí porque muchos son de otros autores.

**7. Cierra la sesión y vuelve a entrar.** Pulsa `Win + F1` para ver todos los atajos.

<details>
<summary><b>Instalar solo una parte</b></summary>

```bash
scripts/instalar.sh terminal             # solo la terminal
scripts/instalar.sh escritorio temas     # dos grupos
```

| Grupo | Qué copia |
|---|---|
| `escritorio` | niri, iNiR, los paneles propios, los widgets ASCII y los comandos |
| `terminal` | foot, fish, starship, btop, cava y fastfetch |
| `temas` | GTK, Qt, Spotify, OBS, MangoHud y Code |

</details>

<details>
<summary><b>Qué no se instala solo</b></summary>

- **Spotify, Discord, OBS, Steam y Code** son opcionales. Si los instalas después, repite `scripts/activar.sh`.
- **El menú de inicio y la pantalla de carga** (`ascii-desk/arranque` y `ascii-desk/login`). Están hechos para Limine, Plymouth y noctalia-greeter, y
  cambian el arranque del equipo: léelos antes y ten una instantánea del sistema a mano.
- **Las cuentas.** Hay que iniciar sesión en cada programa: aquí no hay contraseñas.

</details>

### Activar el estilo en cada programa

Los archivos ya vienen. Los colores se escriben solos, pero algunos programas piden encender el tema **una vez** (ábrelos antes al menos una vez):

| Programa | Cómo |
|---|---|
| Spotify (con Spicetify) | `spicetify config current_theme InirTUI color_scheme matugen extensions colores-vivos.js` y luego `spicetify backup apply` |
| Discord (Vesktop) | Ajustes → Temas → activa `ascii.theme.css` |
| ZapZap | Ajustes → Personalización → activa el CSS global |
| OBS | Ajustes → Apariencia → tema `Ascii` |
| OnlyOffice | Ajustes → Tema de la interfaz → el tema ascii |
| Brave | Ajustes → Al iniciar → abrir `~/.local/share/ascii-desk/inicio/index.html` |
| Code, terminal, GTK y Qt | No hay que hacer nada (Code se prepara con `scripts/activar.sh`) |

No se suben las cuentas, las sesiones ni los fondos de pantalla.

### Si es una laptop

| Qué | Cómo |
|---|---|
| Teclado | Está en español de España. Para el latinoamericano, cambia `layout "es"` por `layout "latam"` en `~/.config/niri/config.d/10-input-and-cursor.kdl` |
| Todo se ve muy pequeño o muy grande | `Win + I`, pantalla, y cambia la escala. Después: `systemctl --user restart ascii-desk` |
| Batería | Los widgets animados gastan algo. Para apagarlos: `systemctl --user stop ascii-desk` |

## Primeros pasos

1. **Convierte una foto a ASCII**, si quieres el mismo estilo:

   ```bash
   python3 ~/.local/share/ascii-desk/ascii-wall.py foto.jpg ~/Imágenes/Wallpapers/foto.png --mono
   ```

2. **Elige fondo y color** con `Ctrl + Alt + T`. En `auto`, el acento sale del fondo.
3. **Ajusta el sonido** de cada aplicación con `Win + F2`.
4. **Mira los atajos** con `Win + F1`.

## Atajos

`Win` es la tecla con el logotipo de Windows.

| Atajo | Qué hace |
|---|---|
| `Win + Espacio` | Buscar y abrir programas |
| `Win + Enter` | Terminal |
| `Win + E` · `Win + W` | Archivos · navegador |
| `Win + J` | Panel de juegos |
| `Win + F3` | Panel de widgets |
| `Win + Shift + Espacio` | Todas las aplicaciones |
| `Ctrl + Alt + Supr` · `Win + Shift + Q` | Apagar, reiniciar, suspender o salir (también el botón de la barra) |
| `Win + F2` | Volumen de cada aplicación |
| `Ctrl + Alt + G` · `Ctrl + Alt + H` | En Code: gráfico de Git · página de inicio |
| `Win + P` · `Win + M` | Ficha del equipo · monitor en grande |
| `Win + ←` `→` | Ventana de al lado |
| `Win + ↑` `↓` | Cambiar de escritorio |
| `Win + Ctrl + N` | Escritorio nuevo |
| `Win + X` · `F11` | Agrandar · pantalla completa |
| `Alt + F4` | Cerrar la ventana |
| `Ctrl + Alt + T` | Fondos y color de acento |
| `Ctrl + Alt + ←` `→` | Fondo anterior · siguiente |
| `Win + Shift + S` | Recortar la pantalla |
| `Win + L` | Bloquear |
| `Win + F1` | Todos los atajos |

Los míos están en [`90-user-extra.kdl`](.config/niri/config.d/90-user-extra.kdl) y el resto en [`70-binds.kdl`](.config/niri/config.d/70-binds.kdl).

## Personalizar

### Los widgets: sin tocar ningún archivo

Pulsa **`Win + F3`**. Se abre el panel de widgets:

| Quiero… | Cómo |
|---|---|
| Poner o quitar un widget | Su interruptor en el panel |
| Cambiar su estilo | Las miniaturas: reloj (bloques, agujas, digital, binario, palabras, aros), calendario (mes, semana, hoy, año) y más |
| Moverlo | Arrástralo con el panel abierto |
| Agrandarlo o achicarlo | Tira de su esquina, o usa la rueda |
| Cambiar su color | Muestras, cuadro libre, arcoíris o un código `#rrggbb`. «En todos» lo aplica a todos |
| Poner tu nombre | Widget «nombre», opción de texto |
| Añadir el dibujo del tema detrás | «dibujo del tema» (viene apagado) |

Todo se guarda solo en `~/.config/vkwidgets/config.json`. Las notas y tareas están en la misma carpeta.

### Los dibujos ASCII

Están en `~/Imágenes/Arte-ASCII` como texto normal: ábrelos con cualquier editor, cámbialos y ejecuta
`python3 ~/.local/share/ascii-desk/arte-tema.py` para que se apliquen a ZapZap, el bloqueo y los demás.

### Todo lo demás

| Quiero cambiar… | Dónde |
|---|---|
| El nombre de la ficha | `VODKABOY` en `~/.config/quickshell/ficha/shell.qml` |
| El fondo y el color de todo | `Ctrl + Alt + T` |
| Cuánto baja la música y en qué programas | `Win + F2` |
| La intensidad del acento | El carrusel, o `VAR` en `~/.local/share/ascii-desk/theme.py` |
| Los programas que se abren al entrar | `spawn-at-startup` en `~/.config/niri/config.d/90-user-extra.kdl` |
| Los atajos | El mismo archivo |
| La transparencia de las ventanas | `opacity` en ese mismo archivo |
| La barra | `Win + I`, o `~/.config/inir/config.json` |

Los cambios de niri se aplican solos al guardar. Los de la barra se ven al volver a entrar.

### Extras opcionales

Piden contraseña de administrador y crean una instantánea antes. Léelos antes de usarlos.

| Extra | Comando |
|---|---|
| Actualizar el sistema solo al encender | `pkexec sh ~/.local/share/ascii-desk/actualizar-instalar.sh` |
| El dibujo del tema en OnlyOffice | `pkexec sh ~/.local/share/ascii-desk/onlyoffice-arte.sh` |

## Volver atrás

La instalación termina diciendo dónde quedó tu configuración anterior. Para recuperarla:

```bash
scripts/restaurar.sh ~/.config/respaldo-dotfiles-FECHA
```

Devuelve los archivos que se reemplazaron y quita los que eran nuevos. Si activaste los widgets, desactívalos antes:

```bash
systemctl --user stop ascii-desk espacios volumenes
rm ~/.config/systemd/user/niri.service.wants/{ascii-desk,espacios,volumenes}.service
```

Lo que `inir-retoques` cambia dentro de iNiR no entra en ese respaldo.

## Estructura del repositorio

Las carpetas son las mismas que en la carpeta personal.

| Carpeta | Contenido |
|---|---|
| [`.config/niri`](.config/niri) | Ventanas, atajos, animaciones y arranque |
| [`.config/inir`](.config/inir) | Ajustes de la barra y los paneles |
| [`.config/quickshell`](.config/quickshell) | Panel de juegos, volumen, ficha y chuleta |
| [`.local/share/ascii-desk`](.local/share/ascii-desk) | Widgets, colores, bloqueo, inicio de sesión y arranque |
| [`.local/bin`](.local/bin) | Comandos propios |
| [`scripts`](scripts) | Preparar, instalar, activar, volver atrás y revisar |
| [`vkwidgets`](vkwidgets) | Los widgets, escritos en Rust |
| [`Imágenes/Arte-ASCII`](Imágenes/Arte-ASCII) | Los dibujos del tema |
| [`docs`](docs) | Logo, capturas y video |

## Problemas frecuentes

| Qué pasa | Qué hacer |
|---|---|
| No aparecen los widgets | `systemctl --user status ascii-desk` muestra el motivo. Suele faltar un paquete de [Requisitos](#requisitos). |
| Los widgets salen descolocados | Pasa al cambiar de pantalla o de escala: `systemctl --user restart ascii-desk`. |
| La música baja cuando no quiero | `Win + F2` y apaga «Bajar la música cuando suene otra aplicación». |
| Se ven cuadros en vez de iconos | Falta la letra: instala `ttf-jetbrains-mono-nerd` y `ttf-material-symbols-variable`. |
| El bloqueo o el carrusel volvieron a ser los de iNiR | Pasa después de actualizar iNiR. Ejecuta `~/.local/bin/inir-retoques` y vuelve a entrar. |
| niri avisa de un error al entrar | `niri validate` dice en qué archivo y línea está. |
| La letra de la canción no sale | No todas están en [lrclib.net](https://lrclib.net), que es de donde se leen. |

## Ramas

`develop` es la rama de trabajo y **rama por defecto**; `main` recibe lo mismo cuando se publica una versión. Antes de publicar se ejecuta
`scripts/revisar.sh`, que comprueba la sintaxis y que no se cuelen claves ni datos personales.

## Contribuir, seguridad y licencia

- Guía de contribución: [`CONTRIBUTING.md`](.github/CONTRIBUTING.md) (ramas, pruebas y convenciones).
- Código de conducta: [`CODE_OF_CONDUCT.md`](.github/CODE_OF_CONDUCT.md).
- Política de seguridad: [`SECURITY.md`](.github/SECURITY.md).
- Historial de versiones: [`CHANGELOG.md`](CHANGELOG.md).
- Licencia: [`LICENSE`](LICENSE) — GPL-3.0, la misma de iNiR, porque el repositorio incluye archivos suyos modificados.

**Créditos.** [niri](https://github.com/niri-wm/niri), [iNiR](https://github.com/snowarch/iNiR), [Quickshell](https://quickshell.org),
[Spicetify](https://spicetify.app) y [lrclib](https://lrclib.net). El visor de letras parte de la idea de lrcpop. Las ilustraciones y los archivos de
otras personas conservan su autoría y su licencia.
