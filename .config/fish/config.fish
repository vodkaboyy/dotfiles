if status is-interactive
    # Bienvenida: datos del equipo con una imagen al azar (~/.config/fastfetch/logos)
    function fish_greeting
        if string match -qr '^(foot|xterm-kitty)' -- "$TERM"; and test $COLUMNS -ge 80; and command -q fastfetch
            # foot dibuja las imágenes con "sixel"; kitty con su propio método
            set -l como
            string match -q 'foot*' -- "$TERM"; and set como --logo-type sixel
            fastfetch $como --logo (random choice ~/.config/fastfetch/logos/*.png)
            python3 ~/.local/share/ascii-desk/saludo.py
        end
    end

    # Use starship prompt
    if command -v starship &>/dev/null
        starship init fish | source
    end

    # Apply terminal color sequences (Material You from wallpaper)
    if test -f ~/.local/state/quickshell/user/generated/terminal/sequences.txt
        cat ~/.local/state/quickshell/user/generated/terminal/sequences.txt
    end

    # Aliases
    alias clear "printf '\033[2J\033[3J\033[1;1H'" # fix: kitty doesn't clear scrollback properly
    alias celar "printf '\033[2J\033[3J\033[1;1H'"
    alias claer "printf '\033[2J\033[3J\033[1;1H'"
    if command -v eza &>/dev/null
        alias ls 'eza --icons=auto'
    end
    alias q 'inir run'
end
