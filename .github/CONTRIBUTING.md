# Cómo contribuir a dotfiles

Es mi configuración personal, pero las correcciones y las ideas son bienvenidas.

## Ramas y flujo de trabajo

| Rama | Uso |
|---|---|
| `develop` | Rama de trabajo y **rama por defecto**. Aquí llegan los cambios. |
| `main` | Versiones publicadas. Recibe lo mismo que `develop` al publicar. |

1. Crea una rama desde `develop`: `git switch -c fix/mi-cambio`.
2. Haz cambios pequeños y coherentes.
3. Si cambiaste la configuración de tu equipo, tráela con `scripts/sincronizar.sh` y mira `git diff`.
4. Ejecuta `scripts/revisar.sh` y `scripts/instalar.sh --simular`.
5. Abre un Pull Request hacia `develop` usando la plantilla.
6. Al publicar una versión: anota las novedades en `CHANGELOG.md`, une `develop` a `main` y etiqueta `vX.Y.Z`.

## Convenciones

- **Commits** en español, en imperativo y con prefijo: `feat:`, `fix:`, `docs:`, `refactor:`, `chore:`.
- **Colores:** base gris oscuro, blanco y negro, y un solo acento a la vez, siempre leído de `theme.py`.
- **Rutas:** en los programas, a partir de la carpeta personal (`$HOME`, `~`), nunca fijas.
- **Fondos e imágenes:** solo si su licencia permite compartirlos.
- **Nada personal:** ni claves, ni sesiones, ni correos, ni ubicaciones.
