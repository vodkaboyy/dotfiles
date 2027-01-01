# vkwidgets

Widgets de escritorio para niri, en Rust: un solo programa.

- `Win+F3` abre el panel: encender o apagar cada widget, tamaño, color, fondo. Con el panel abierto se arrastran.
- Ajustes: `~/.config/vkwidgets/config.json`. Opciones extra: `nombre.texto`, `clima.ciudad`, `temporizador.minutos`.
- Notas: `~/.config/vkwidgets/notas.txt` (clic en el widget para editarlas).
- Clima: wttr.in. Letras: lrclib.net.

## Widgets de terminal

En Win+F3, pestaña **de terminal**: cava (usa el `cava` instalado), fuego, tuberías, lluvia de letras,
acuario, estrellas, dona giratoria y juego de la vida. Vienen apagados y sin fondo.
Un clic reinicia las tuberías y el juego de la vida.

## El ojo y el panel

**Ojo** (pestaña *de terminal*): mira al ratón cuando pasa por encima, parpadea, y se elige pupila y color.
El panel (Win+F3) tiene por widget: nombre propio (y verlo encima), tamaño, velocidad, visibilidad,
color, fondo y ajustes propios. Con el panel abierto, un clic en un widget lo elige y la rueda cambia su tamaño.

## Estilos (Win+F3)

Pestañas: hora, música, equipo y adorno. Los widgets parecidos van juntos y se cambian con "estilo"
(reloj: bloques, agujas, digital, binario, palabras, aros; calendario: mes, semana, hoy, año; etc.).
Las tareas están en `~/.config/vkwidgets/tareas.txt`.

## Panel (Win+F3)
- Vista previa en grande y una miniatura por estilo; nada cambia hasta hacer clic.
- Color: muestras, cuadro libre, arcoíris, código `#rrggbb`, recientes y "en todos".
- En el escritorio: arrastrar para mover, tirar de la esquina para agrandar. "ver escritorio" pliega el panel.

## Apps (Win+Shift+Espacio)
`vkwidgets apps`: rejilla con todas las aplicaciones y buscador.

Mascotas: la ficha admite dibujos, fotos de la terminal, formas y fotos propias en ~/Imágenes/mascotas.
