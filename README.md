# Termi-OS

Lanzador rápido y centro de control unificado para el ecosistema `termi-*`, hecho en Rust con `ratatui` para macOS y Linux.

Combina dos modos alternables al instante con **`Tab`**: un **modo reducido inline** que aparece justo debajo de tu prompt sin borrar la terminal para abrir cualquier herramienta en menos de un segundo, y un **Centro de Control** a pantalla completa con telemetría real del ecosistema (música en vivo vía IPC `mpv`, estado de VPN, tareas pendientes en notas, proyectos API/SQL, gestor de ventanas `tmux`, estado Git y recompilación directa de cada app).

| Modo rápido inline (`Option+A`) | Centro de Control y telemetría en vivo |
|---|---|
| ![Modo reducido inline sin borrar el historial de la terminal](docs/img/reducido.png) | ![Centro de Control con tarjetas en vivo y suite termi-*](docs/img/principal.png) |
| **Gestor de ventanas `tmux`** | **Tema Catppuccin + estado Git y build** |
| ![Gestor de ventanas activas de tmux](docs/img/tmux.png) | ![Detalle con estado Git local y compilación integrada en Catppuccin](docs/img/catppuccin.png) |

## Instalación

### 1. Requisitos

- **Obligatorio**: Rust (`cargo`).
- **Opcional**: `tmux` para abrir/enfocar ventanas dedicadas y usar el gestor de ventanas integrado.

### 2. Compilar e instalar

```bash
git clone https://github.com/marcelopcx/termi-os.git
cd termi-os
sh install.sh
```

Esto instala el binario en `~/.local/bin/termi-os` (~960 KB).

### 3. Integrar con `Option+A` en tu shell

Añade esta función en `~/.zshrc` para que `termi-os` (y `Option+A`) ejecute la app elegida directamente en tu terminal actual (conservando funciones como el `cd` automático de `termi-files`):

```zsh
function termi-os() {
  case "$1" in
    -h|--help|-v|--version|--demo|--choose|--elegir)
      ~/.local/bin/termi-os "$@"
      return
      ;;
  esac
  local tmp="$(mktemp -t termi-os-cmd.XXXXXX)" c
  ~/.local/bin/termi-os "$@" --out-file="$tmp"
  if [[ -f "$tmp" ]]; then
    c="$(cat "$tmp")"
    rm -f -- "$tmp"
  fi
  [[ -n "$c" ]] && eval "$c"
}
alias os='termi-os'
_termi_os_widget() { BUFFER=' termi-os'; zle accept-line }
zle -N _termi_os_widget
bindkey '^[a' _termi_os_widget
```

Si usas `tmux`, puedes enlazar `Option+A` también en `~/.tmux.conf`:

```tmux
bind -n M-a if -F '#{==:#{pane_current_command},zsh}' { send-keys C-u ' termi-os' Enter } { send-keys M-a }
```

### 4. Uso desde la terminal

```bash
termi-os              # Abre recordando tu último modo (reducido o centro de control)
termi-os -c           # Fuerza el modo reducido inline (14 líneas bajo el prompt)
termi-os -f           # Fuerza la vista completa del Centro de Control
termi-os --demo       # Vista interactiva con datos de ejemplo
```

## Qué incluye

- **Modo reducido inline (`-c`)**: renderiza en `Viewport::Inline` sin entrar en pantalla alterna, manteniendo visible tu terminal arriba. Escribe directamente para filtrar (`db`, `api`, `vpn`, `mail`…), navega con `↑`/`↓` o pulsa `1`–`8` para lanzar al instante.
- **Centro de Control (`Tab` / `-f`)**:
  - **4 tarjetas en vivo** recolectadas en segundo plano sin frenar el arranque: canción actual en `termi-music` (con pausa/reanudación en vivo por socket `mpv`), túneles activos en `termi-vpn`, conteo de notas y tareas `[ ]` en `~/Notes`, y resumen de proyectos API / conexiones BD / scripts `.sql`.
  - **Gestor real de ventanas `tmux` (`w`)**: lista todas las ventanas abiertas con su proceso y carpeta actual; salta a cualquiera con `Enter` o ciérrala con `x`.
  - **Salud Git y compilación integrada (`u`)**: muestra rama, commit y cambios sin commit de tus repos locales y compila/reinstala (`cargo build --release`) sin salir de `termi-os`.
  - **Chuleta de atajos y herramientas propias (`n` / `d`)**: guarda atajos y herramientas personalizadas en `~/.config/termi-os/config.json`.
- **Suite `termi-*` preconfigurada**: `termi-files`, `termi-chat`, `termi-mail`, `termi-music`, `termi-notes`, `termi-api`, `termi-db` y `termi-vpn`.
- **Teclado, ratón y 5 temas truecolor (`F2`)**: OS Dark, Catppuccin Mocha, Tokyo Night, Gruvbox Dark y Nord.

## Atajos

Todo funciona también con ratón (clic en tarjetas, pestañas, lista y botones). Pulsa **`?`** en el Centro de Control para abrir la ayuda rápida.

### Modo reducido (inline)

| Tecla | Acción |
|---|---|
| Escribir texto | Filtrar apps en vivo por nombre, alias, categoría o descripción |
| `Enter` / `1`–`8` | Abrir la app seleccionada (o directa por número con filtro vacío) |
| `↑` / `↓` (`Ctrl+P`/`N`) | Mover selección |
| `Ctrl+T` | Abrir o enfocar la app en su ventana dedicada de `tmux` |
| `Tab` | Cambiar al Centro de Control completo |
| `F2` / `Esc` | Cambiar tema / Limpiar filtro o salir |

### Centro de Control (vista completa)

| Tecla | Acción |
|---|---|
| `Enter` / `1`–`8` | Abrir app seleccionada (o saltar a ventana en pestaña `tmux`) |
| `Tab` | Volver al modo reducido inline |
| `w` | Alternar barra lateral entre **Suite `termi-*`** y **Ventanas `tmux`** |
| `t` / `x` | Abrir o enfocar app en `tmux` / Cerrar ventana `tmux` |
| `Espacio` | Pausar o reanudar `termi-music` en vivo (o abrirla) |
| `u` | Compilar (`--release`) y reinstalar el binario de la app seleccionada |
| `n` / `d` | Añadir herramienta personalizada / Quitar personalizada |
| `/` / `r` | Buscar en la suite / Refrescar telemetría en vivo |
| `F2` / `?` / `q` | Cambiar tema (5 temas) / Ayuda / Salir |

## Cómo funciona

![Arquitectura de Termi-OS](docs/diagramas/arquitectura.svg)

`termi-os` usa un bucle dual de `ratatui`: `Viewport::Inline` para el lanzador rápido y pantalla alterna para el Centro de Control, permitiendo alternar entre ambos con `Tab` sin perder contexto. Las sondas del ecosistema (IPC `mpv`, `termi-vpn status`, escaneo de `~/Notes`, `~/sql`, `git status`, `tmux list-windows` y compilaciones `cargo`) se ejecutan en hilos en segundo plano y envían actualizaciones por canal `mpsc`.

- **Configuración y herramientas propias**: `~/.config/termi-os/config.json`

## Licencia

GNU AGPL v3 — consulta [LICENSE](LICENSE) para más detalles.
