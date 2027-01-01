#!/usr/bin/env bash
# Revisa el repositorio antes de publicarlo: sintaxis, JSON y datos personales.
set -uo pipefail
cd "$(dirname "$0")/.."
mal=0; falla() { echo "✗ $1"; mal=1; }

while IFS= read -r -d '' f; do
  case "$(head -c 60 "$f" | head -n 1)" in
    *python*) python3 -c 'import ast,sys; ast.parse(open(sys.argv[1]).read())' "$f" || falla "Python: $f" ;;
    *bash*) bash -n "$f" || falla "bash: $f" ;;
    *bin/sh*) sh -n "$f" || falla "sh: $f" ;;
  esac
done < <(git ls-files -z -- '*.py' '*.sh' .local/bin)

while IFS= read -r -d '' f; do
  python3 -m json.tool "$f" >/dev/null || falla "JSON: $f"
done < <(git ls-files -z -- '*.json')

# Nada de claves ni datos personales (los correos de autoría de los shaders de cava son de sus autores)
if git grep -nIE 'gh[pousr]_[A-Za-z0-9]{20}|github_pat_|AIza[A-Za-z0-9_-]{20}|BEGIN [A-Z ]*PRIVATE KEY|[A-Za-z0-9._-]+@(gmail|hotmail|outlook|yahoo)\.' -- . ':!.config/cava/shaders' ':!scripts/revisar.sh'; then falla "hay claves o correos"; fi
# Nada de nombres de asistentes (los corchetes evitan que este guion se encuentre a sí mismo)
if git grep -nIiE '[c]laude|[a]nthropic|[c]opilot|[c]hatgpt' -- . ':!scripts/sincronizar.sh' ':!scripts/revisar.sh' ':!.config/inir/config.json'; then falla "hay nombres de asistentes"; fi
if git ls-files | grep -E '(^|/)(fish_variables|\.env|.*\.(db|sqlite3?|log|pem|key))$'; then falla "hay archivos que no van en el repositorio"; fi

[ $mal -eq 0 ] && echo "✓ Todo en orden: $(git ls-files | wc -l) archivos revisados."
exit $mal
