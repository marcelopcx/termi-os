# Termi-OS

**Gestor de componentes, lanzador rápido y centro de control oficial de toda la familia `termi-*`**, hecho en Rust con `ratatui` para macOS y Linux.

Con instalar **solo `termi-os`** (por **Homebrew** o compilando desde fuente) puedes instalar el resto de herramientas de la familia `termi-*` —todas de una vez o únicamente las que necesites—, mantenerlas actualizadas, lanzarlas en menos de un segundo sin borrar tu terminal y supervisar todo el ecosistema desde un único panel.

| Modo rápido inline (`Option+A`) | Centro de Control y gestor de componentes |
|---|---|
| ![Modo reducido inline sin borrar el historial de la terminal](docs/img/reducido.png) | ![Centro de Control con tarjetas en vivo y suite termi-*](docs/img/principal.png) |
| **Gestor de ventanas `tmux`** | **Tema Catppuccin + estado Git y build** |
| ![Gestor de ventanas activas de tmux](docs/img/tmux.png) | ![Detalle con estado Git local y compilación integrada en Catppuccin](docs/img/catppuccin.png) |

## Instalación

### Opción 1 · Homebrew (recomendado en macOS y Linux)

```bash
brew install marcelopcx/termi/termi-os
```

O añadiendo el tap primero:

```bash
brew tap marcelopcx/termi
brew install termi-os
```

### Opción 2 · Desde el código fuente

Requiere Rust (`cargo`):

```bash
git clone https://github.com/marcelopcx/termi-os.git
cd termi-os
sh install.sh
```

Esto instala `termi-os` en `~/.local/bin/termi-os` (~980 KB).

## Instalar la familia `termi-*`

Una vez instalado `termi-os`, él mismo se encarga de descargar, compilar e instalar cualquier componente en `~/.local/bin` (requiere `git` y `cargo`; solo `termi-chat` requiere además `go` para su puente WhatsApp/Telegram):

```bash
termi-os status                     # Ver los 8 componentes y cuáles están instalados
termi-os install all                # Instalar TODA la familia termi-*
termi-os install files api db       # Instalar solo los componentes que necesites
termi-os update                     # Actualizar todos los componentes instalados
termi-os update music db            # Actualizar solo los indicados
termi-os remove vpn                 # Desinstalar un componente
```

También puedes instalar (`i`), instalar todos los faltantes (`I`), actualizar (`u`) o desinstalar (`X`) directamente desde la interfaz del **Centro de Control** (`Tab`).

## La familia `termi-*`

Todas las herramientas comparten estética truecolor en Rust (`ratatui`), 5 temas intercambiables (`F2`), soporte completo de teclado y ratón, y funcionan de forma independiente o coordinadas desde `termi-os`:

| Herramienta | Categoría | Qué hace |
|---|---|---|
| **[termi-files](https://github.com/marcelopcx/termi-files)** | Archivos | Explorador de 3 paneles y doble panel (`F4`) con vista previa de código, imágenes y video HD en terminal, estado Git y `cd` automático al salir. |
| **[termi-chat](https://github.com/marcelopcx/termi-chat)** | Chat | Cliente nativo de **WhatsApp y Telegram** para terminal con audioburbujas, fotos y video HD inline, respuestas citadas, selección múltiple y lectura manual. |
| **[termi-mail](https://github.com/marcelopcx/termi-mail)** | Correo | Gestor de correo multi-cuenta IMAP/SMTP que respeta fielmente el HTML, tablas, imágenes inline, enlaces numerados y adjuntos. |
| **[termi-music](https://github.com/marcelopcx/termi-music)** | Música | Reproductor de música y karaoke de texto grande multi-alfabeto (latín, japonés, coreano, chino, cirílico…) con YouTube Music, `mpv`, ecualizador, modo offline e importación de Apple Music / Spotify. |
| **[termi-notes](https://github.com/marcelopcx/termi-notes)** | Notas | Gestor de notas Markdown en `~/Notes` con cuadernos, `#etiquetas`, checklists interactivas en vivo, nota diaria, editor integrado y Modo Zen. |
| **[termi-api](https://github.com/marcelopcx/termi-api)** | APIs | Cliente REST estilo Postman con separación por proyectos, formato OpenCollection (`.yml`), entornos `{{variables}}`, editor JSON e importación/exportación cURL. |
| **[termi-db](https://github.com/marcelopcx/termi-db)** | SQL | Cliente SQL estilo DBeaver (SQLite embebido, PostgreSQL y MySQL con TLS), explorador de tablas y scripts `.sql`, grid ordenable, exportación CSV/JSON y modo seguro solo lectura. |
| **[termi-vpn](https://github.com/marcelopcx/termi-vpn)** | VPN | Gestor unificado de túneles **Tailscale**, **WireGuard**, **OpenVPN / AWS Client VPN** y VPNs macOS desde la terminal sin apps gráficas, con IP pública y peers en vivo. |

## Integrar con `Option+A` en tu shell

Añade esta función en `~/.zshrc` para invocar `termi-os` al instante con `Option+A` (o `os`) y ejecutar la herramienta elegida directamente en tu terminal actual:

```zsh
function termi-os() {
  case "$1" in
    -h|--help|-v|--version|--demo|--choose|--elegir|list|status|install|instalar|update|actualizar|remove|uninstall|quitar)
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

Si usas `tmux`, enlaza `Option+A` en `~/.tmux.conf`:

```tmux
bind -n M-a if -F '#{==:#{pane_current_command},zsh}' { send-keys C-u ' termi-os' Enter } { send-keys M-a }
```

## Dos modos: rápido inline y Centro de Control

- **Modo reducido inline (`termi-os -c`, por defecto)**: ocupa 14 líneas justo debajo de tu prompt sin borrar el historial de la terminal. Escribe para filtrar (`db`, `api`, `vpn`, `mail`…), navega con `↑`/`↓` o pulsa `1`–`8` para lanzar directo. Si el componente aún no está instalado, `Enter` lo instala automáticamente.
- **Centro de Control (`Tab` o `termi-os -f`)**:
  - **4 tarjetas en vivo** recolectadas en segundo plano sin frenar el arranque: pista actual en `termi-music` (con pausa/reanudación directa con `Espacio` vía IPC `mpv`), túneles activos en `termi-vpn`, notas y tareas pendientes `[ ]` en `~/Notes`, y proyectos API / BD / scripts `.sql`.
  - **Gestor de ventanas `tmux` (`w`)**: lista todas las ventanas abiertas con proceso y carpeta; salta con `Enter` o ciérrala con `x`.
  - **Gestor de paquetes y salud Git (`i` / `u` / `I` / `X`)**: instala, actualiza o desinstala cualquier herramienta de la suite sin salir de `termi-os`, mostrando rama y estado Git.
  - **Extensible (`n` / `d`)**: añade también tus propios scripts, conexiones SSH o TUIs en `~/.config/termi-os/config.json`.

## Atajos

Todo funciona también con ratón (clic en tarjetas, pestañas, lista y botones). Pulsa **`?`** en el Centro de Control para abrir la ayuda rápida.

### Modo reducido (inline)

| Tecla | Acción |
|---|---|
| Escribir texto | Filtrar apps en vivo por nombre, alias, categoría o descripción |
| `Enter` / `1`–`8` | Abrir la app seleccionada (o instalarla si falta) |
| `↑` / `↓` (`Ctrl+P`/`N`) | Mover selección |
| `Ctrl+T` | Abrir o enfocar la app en su ventana dedicada de `tmux` |
| `Tab` | Cambiar al Centro de Control completo |
| `F2` / `Esc` | Cambiar tema / Limpiar filtro o salir |

### Centro de Control (vista completa)

| Tecla | Acción |
|---|---|
| `Enter` / `1`–`8` | Abrir app seleccionada (o saltar a ventana en pestaña `tmux`) |
| `Tab` | Volver al modo reducido inline |
| `i` / `u` / `I` / `X` | Instalar o actualizar app / Instalar todas las faltantes / Desinstalar |
| `w` | Alternar barra lateral entre **Suite `termi-*`** y **Ventanas `tmux`** |
| `t` / `x` | Abrir o enfocar app en `tmux` / Cerrar ventana `tmux` |
| `Espacio` | Pausar o reanudar `termi-music` en vivo (o abrirla) |
| `n` / `d` | Añadir herramienta personalizada / Quitar personalizada |
| `/` / `r` | Buscar en la suite / Refrescar telemetría en vivo |
| `F2` / `?` / `q` | Cambiar tema (5 temas) / Ayuda / Salir |

## Cómo funciona

![Arquitectura de Termi-OS](docs/diagramas/arquitectura.svg)

`termi-os` combina un bucle dual de `ratatui` (`Viewport::Inline` para el lanzador rápido y pantalla alterna para el Centro de Control) con un gestor de paquetes liviano que clona y compila los componentes elegidos en `~/.local/share/termi-os/src/` e instala los binarios en `~/.local/bin/` (detectando automáticamente repositorios locales si estás desarrollando). Las sondas del ecosistema se ejecutan en hilos en segundo plano vía `mpsc`.

- **Configuración y herramientas propias**: `~/.config/termi-os/config.json`
- **Código fuente gestionado**: `~/.local/share/termi-os/src/`
- **Binarios instalados**: `~/.local/bin/`

## Licencia

GNU AGPL v3 — consulta [LICENSE](LICENSE) para más detalles.
