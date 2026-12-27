<p align="center">
  <img src="docs/icono.svg" alt="dotfiles" width="104">
</p>

<h1 align="center">dotfiles</h1>

<p align="center">
  Mi escritorio en CachyOS: niri + iNiR en estilo ASCII, en blanco y negro y con un solo color de acento.
</p>

<p align="center">
  <img alt="Versión" src="https://img.shields.io/badge/versi%C3%B3n-1.0.0-2f6f4e">
  <img alt="Sistema" src="https://img.shields.io/badge/CachyOS%20%C2%B7%20Arch-1793D1">
  <img alt="niri" src="https://img.shields.io/badge/niri-26.04-7F52FF">
  <img alt="iNiR" src="https://img.shields.io/badge/iNiR-3.3.1-555555">
  <img alt="Estado" src="https://img.shields.io/badge/estado-activo-success">
  <img alt="Licencia" src="https://img.shields.io/badge/licencia-GPL--3.0-yellow">
</p>

<p align="center">
  <img src="docs/capturas/escritorio.png" alt="Escritorio con reloj, portada, letra de la canción, medusa y monitor del equipo, todo en ASCII" width="100%">
</p>

Aquí está la configuración completa de mi escritorio: las ventanas, la barra, los widgets, la terminal y los temas de los programas. Todo comparte
una base gris oscuro (`#17171a`), blanco y negro, y **un solo color de acento** que sale del fondo de pantalla y cambia en todas partes a la vez.

**Versión 1.0.0** · CachyOS o Arch Linux · Pantalla de 1920×1080 · Se instala con respaldo y se puede deshacer.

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
| **Ficha y chuleta** | Los datos del equipo y todos los atajos, con buscador. |
| **Arranque y bloqueo** | Menú de inicio, pantalla de carga, inicio de sesión y bloqueo con el mismo estilo. |

## Cómo se ve

| | |
|---|---|
| Selector de fondos y color | <img src="docs/capturas/carrusel.png" alt="Carrusel de fondos con la paleta de acentos" width="640"> |
| Chuleta de atajos (`Win + F1`) | <img src="docs/capturas/atajos.png" alt="Lista de atajos de teclado" width="640"> |

## Requisitos

- **CachyOS o Arch Linux**, con una sesión de [niri](https://github.com/niri-wm/niri).
- **[iNiR](https://github.com/snowarch/iNiR)**, que pone la barra y los paneles. Está probado con la versión 3.3.1.
- **Pantalla de 1920×1080.** Los widgets tienen posiciones fijas: con otra resolución hay que ajustarlas (ver [Personalizar](#personalizar)).
- Los programas que usan los widgets y la terminal:

```bash
sudo pacman -S --needed git niri xwayland-satellite quickshell kitty fish starship btop cava fastfetch \
  jq playerctl python-numpy python-pillow ttf-jetbrains-mono-nerd ttf-material-symbols-variable
```

Code, Spotify, OBS y los demás son opcionales: si no están, su tema simplemente no se usa. La lista completa de lo que tengo instalado está en
[`paquetes.txt`](paquetes.txt), solo como referencia.

## Instalación paso a paso

**1. Instala iNiR** y comprueba que la barra aparece al entrar en niri. Sigue [su guía](https://inir.space/docs/install/).

**2. Descarga este repositorio.**

```bash
git clone https://github.com/vodkaboyy/dotfiles.git
cd dotfiles
```

**3. Mira qué cambiaría.** Este paso no toca nada:

```bash
scripts/instalar.sh --simular
```

**4. Instala.** Todo, o solo los grupos que quieras:

```bash
scripts/instalar.sh                      # todo
scripts/instalar.sh terminal             # solo la terminal
scripts/instalar.sh escritorio temas     # dos grupos
```

| Grupo | Qué copia |
|---|---|
| `escritorio` | niri, iNiR, los paneles propios, los widgets ASCII y los comandos |
| `terminal` | kitty, fish, starship, btop, cava y fastfetch |
| `temas` | GTK, Qt, Spotify, OBS, MangoHud y Code |

Lo que ya tenías se guarda en `~/.config/respaldo-dotfiles-FECHA`, y las rutas `/home/vodkaboy` se cambian solas por las de tu carpeta personal.

**5. Activa los widgets.** Solo si instalaste el grupo `escritorio`:

```bash
~/.local/bin/inir-retoques                                     # bloqueo, carrusel y barra propios dentro de iNiR
systemctl --user daemon-reload
systemctl --user add-wants niri.service ascii-desk.service espacios.service
```

**6. Cierra la sesión y vuelve a entrar.**

> El menú de inicio y la pantalla de carga (`ascii-desk/arranque` y `ascii-desk/login`) **no se instalan solos**. Están hechos para Limine, Plymouth
> y noctalia-greeter, y cambian el arranque del equipo: léelos antes y ten una instantánea del sistema a mano.

## Primeros pasos

1. **Pon tus fondos** en `~/Imágenes/Wallpapers`. Los míos no están incluidos.
2. **Convierte una foto a ASCII**, si quieres el mismo estilo:

   ```bash
   python3 ~/.local/share/ascii-desk/ascii-wall.py foto.jpg ~/Imágenes/Wallpapers/foto.png --mono
   ```

3. **Elige fondo y color** con `Ctrl + Alt + T`. En `auto`, el acento sale del fondo.
4. **Mira los atajos** con `Win + F1`.

## Atajos

`Win` es la tecla con el logotipo de Windows.

| Atajo | Qué hace |
|---|---|
| `Win + Espacio` | Buscar y abrir programas |
| `Win + Enter` | Terminal |
| `Win + E` · `Win + W` | Archivos · navegador |
| `Win + J` | Panel de juegos |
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

| Quiero cambiar… | Dónde |
|---|---|
| El nombre grande del escritorio | `VODKABOY` en `~/.local/share/ascii-desk/widget.py` |
| El nombre de la ficha | `VODKABOY` en `~/.config/quickshell/ficha/shell.qml` |
| La posición y el tamaño de los widgets | La tabla `P` de `~/.local/share/ascii-desk/desk.py` (x, y, ancho, alto, letra) |
| La intensidad del acento | El carrusel, o `VAR` en `~/.local/share/ascii-desk/theme.py` |
| Los programas que se abren al entrar | `spawn-at-startup` en `~/.config/niri/config.d/90-user-extra.kdl` |
| La transparencia de las ventanas | `opacity` en ese mismo archivo |

Después de cambiar un widget, reinícialos con `systemctl --user restart ascii-desk`. Los cambios de niri se aplican solos al guardar.

## Volver atrás

La instalación termina diciendo dónde quedó tu configuración anterior. Para recuperarla:

```bash
scripts/restaurar.sh ~/.config/respaldo-dotfiles-FECHA
```

Devuelve los archivos que se reemplazaron y quita los que eran nuevos. Si activaste los widgets, desactívalos antes:

```bash
systemctl --user stop ascii-desk espacios
rm ~/.config/systemd/user/niri.service.wants/{ascii-desk,espacios}.service
```

Lo que `inir-retoques` cambia dentro de iNiR no entra en ese respaldo.

## Estructura del repositorio

Las carpetas son las mismas que en la carpeta personal.

| Carpeta | Contenido |
|---|---|
| [`.config/niri`](.config/niri) | Ventanas, atajos, animaciones y arranque |
| [`.config/inir`](.config/inir) | Ajustes de la barra y los paneles |
| [`.config/quickshell`](.config/quickshell) | Panel de juegos, ficha y chuleta |
| [`.local/share/ascii-desk`](.local/share/ascii-desk) | Widgets, colores, bloqueo, inicio de sesión y arranque |
| [`.local/bin`](.local/bin) | Comandos propios |
| [`scripts`](scripts) | Instalar, volver atrás y revisar el repositorio |
| [`docs`](docs) | Icono y capturas |

## Problemas frecuentes

| Qué pasa | Qué hacer |
|---|---|
| No aparecen los widgets | `systemctl --user status ascii-desk` muestra el motivo. Suele faltar un paquete de [Requisitos](#requisitos). |
| Los widgets salen descolocados | La pantalla no es de 1920×1080: ajusta la tabla `P` de `desk.py`. |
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
