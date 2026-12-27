# Guía para asistentes de IA

Instrucciones para instalar o mantener esta configuración en el equipo de una persona que quizá no conoce Linux. Háblale en español, sin tecnicismos, y
haz tú los pasos en vez de pedirle que los haga.

## Reglas

- **Pide permiso** antes de instalar programas, borrar algo, reiniciar o cerrar la sesión.
- **Los programas del sistema** (`pacman`) necesitan su contraseña. Si no puedes escribir en una terminal interactiva, usa `pkexec` en vez de `sudo`:
  abre una ventana para que la ponga. No la pidas nunca en el chat.
- **Solo repositorios oficiales**, nada de AUR sin preguntar.
- **No ejecutes** `ascii-desk/arranque/aplicar.sh` ni `ascii-desk/login/aplicar.sh`. Cambian el arranque y dependen de Limine, Plymouth y
  noctalia-greeter. Solo si lo pide, tras comprobar que usa esos tres programas y crear una instantánea.
- **No subas nada** a GitHub sin que lo pida. El repositorio es público: ejecuta antes `scripts/revisar.sh`.
- **Los commits** van en español, con prefijo (`feat:`, `fix:`, `docs:`) y solo con la autoría de la persona, sin líneas de coautoría.

## Instalar en un equipo nuevo

Ejecuta todo desde la raíz del repositorio. Cada guion se puede repetir.

| Paso | Comando | Se sigue si… |
|---|---|---|
| 1. Mirar | `scripts/preparar.sh --solo-mirar` | Hay `pacman`. Muestra lo que falta sin instalar nada. |
| 2. Programas | `scripts/preparar.sh` | Sale con 0. Con `pkexec`: `pkexec pacman -Syu --needed --noconfirm <lo que faltaba>` |
| 3. iNiR | Si el paso 2 sale con 3, instala iNiR: `git clone https://github.com/snowarch/inir.git ~/inir && cd ~/inir && ./setup install` | Existe `~/.config/quickshell/inir`. Es interactivo: deja que la persona lo vea. |
| 4. Simular | `scripts/instalar.sh --simular` | Cuéntale en una frase cuántos archivos suyos se reemplazan. |
| 5. Copiar | `scripts/instalar.sh` | Apunta la carpeta de respaldo que imprime y díselo. |
| 6. Activar | `scripts/activar.sh` | Sale con 0. Cada `✗` dice qué falló. |
| 7. Fondos | Al menos una imagen en `~/Imágenes/Wallpapers` | |
| 8. Entrar de nuevo | La persona cierra la sesión y elige niri | |

## Comprobar

```bash
niri validate
systemctl --user is-active inir ascii-desk espacios volumenes      # cuatro veces «active»
python3 ~/.local/share/ascii-desk/comprobar.py                     # mismo color de acento en todas partes
niri msg --json layers | jq -r '.[].namespace' | grep ascii        # widgets en pantalla
```

`comprobar.py` marca como fallo los programas que no estén instalados: no es un problema.

## Diferencias en una laptop

- **Pantalla:** `desk.py` lee el tamaño útil con `niri msg outputs` y reparte los widgets. Para probar otra medida: `ASCII_PANTALLA=1366x768`.
- **Escala:** se cambia en los ajustes de iNiR, o con un bloque `output "eDP-1" { scale 1.25; }` en `~/.config/niri/config.d/90-user-extra.kdl`.
- **Teclado:** `layout "es"` en `10-input-and-cursor.kdl`. Pregunta si es español de España o latinoamericano (`latam`).
- **Al entrar se abren** Spotify y Code. Si no los tiene, quita sus líneas `spawn-at-startup` de `90-user-extra.kdl`.

## Cómo está hecho

| Pieza | Archivo | Qué saber |
|---|---|---|
| Color de acento | `ascii-desk/theme.py` | Un solo color a la vez, sacado del fondo. Se guarda en `~/.cache/ascii-desk/theme.json` |
| Reparto del color | `ascii-desk/desk.py`, `programas.py`, `vscode.py` | Lo aplican a cada programa cuando cambia el fondo |
| Widgets | `ascii-desk/widget.py`, `media.py` | Se dibujan en paneles de kitty. Medidas en la tabla `P` de `desk.py` |
| Volumen | `.local/bin/volumenes`, `quickshell/volumen` | El servicio baja la música; el panel guarda en `ascii-desk/volumen.json` |
| Cambios dentro de iNiR | `.local/bin/inir-retoques` | Se pierden al actualizar iNiR: hay que repetirlo |
| Extensiones de Code | `ascii-desk/vscode-tema`, `vscode-mascota` | `vsix.py` las empaqueta y `activar.sh` las instala |

- Los cambios de niri se aplican al guardar. Los de iNiR piden `systemctl --user restart inir`; avisa antes, la barra desaparece unos segundos.
- Si iNiR falla al arrancar, no borres su carpeta: `journalctl --user -u inir -n 50` y `inir doctor`.

## Deshacer

```bash
scripts/restaurar.sh ~/.config/respaldo-dotfiles-FECHA
```
