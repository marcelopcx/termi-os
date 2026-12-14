mod app;
mod estado;
mod sistema;
mod tipos;
mod ui;

use crate::app::App;
use crate::sistema::{abrir_o_enfocar_tmux, enfocar_ventana_tmux};
use crate::tipos::AccionSalida;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    self, disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::{Terminal, TerminalOptions, Viewport};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut es_demo = false;
    let mut modo_choose = false;
    let mut forzar_reducido: Option<bool> = None;
    let mut out_file: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                println!(
                    "termi-os {} — Lanzador y centro de control para la suite termi-*\n\n\
                     Uso:\n  \
                     termi-os                 Abre el lanzador (recuerda tu último modo)\n  \
                     termi-os -c, --compact   Abre en modo reducido inline (rápido, sin borrar pantalla)\n  \
                     termi-os -f, --full      Abre en vista completa con detalles y chuleta de atajos\n  \
                     termi-os --out-file=RUTA Escribe el comando elegido en RUTA (para wrapper shell)\n  \
                     termi-os --choose        Renderiza en /dev/tty e imprime el comando en stdout\n  \
                     termi-os --demo          Vista interactiva con datos de ejemplo\n\n\
                     Dentro de termi-os pulsa [Tab] en cualquier momento para alternar entre\n\
                     el modo reducido (inline) y la vista completa.",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            "-v" | "--version" => {
                println!("termi-os {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--demo" => es_demo = true,
            "--choose" | "--elegir" => modo_choose = true,
            "-c" | "--compact" | "--reducido" => forzar_reducido = Some(true),
            "-f" | "--full" | "--completo" => forzar_reducido = Some(false),
            "--out-file" => {
                if let Some(p) = args.get(i + 1) {
                    out_file = Some(PathBuf::from(p));
                    i += 1;
                }
            }
            s if s.starts_with("--out-file=") => {
                out_file = Some(PathBuf::from(s.trim_start_matches("--out-file=")));
            }
            _ => {}
        }
        i += 1;
    }

    let mut app = App::nuevo(es_demo, forzar_reducido);

    while !app.salir {
        app.cambiar_vista = false;
        if app.reducido && !modo_choose {
            correr_inline(&mut app)?;
        } else if modo_choose {
            let tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
            correr_fullscreen(tty, &mut app)?;
        } else {
            correr_fullscreen(io::stdout(), &mut app)?;
        }
        if !app.cambiar_vista {
            break;
        }
    }

    match app.accion_salida {
        AccionSalida::Ninguna => {}
        AccionSalida::AbrirEnTmux { ventana, comando } => {
            abrir_o_enfocar_tmux(&ventana, &comando);
        }
        AccionSalida::EnfocarVentanaTmux(indice) => {
            enfocar_ventana_tmux(&indice);
        }
        AccionSalida::Ejecutar(comando) => {
            if let Some(ruta) = out_file {
                let _ = fs::write(ruta, format!("{comando}\n"));
            } else if modo_choose {
                println!("{comando}");
            } else {
                let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
                let _ = Command::new(shell).args(["-ic", &comando]).status();
            }
        }
    }

    Ok(())
}

fn correr_inline(app: &mut App) -> io::Result<()> {
    let (_, rows) = terminal::size().unwrap_or((100, 28));
    let deseada = (app.entradas.len().clamp(6, 10) as u16) + 6;
    let altura = deseada.min(rows.saturating_sub(2).max(10));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::with_options(
        backend,
        TerminalOptions {
            viewport: Viewport::Inline(altura),
        },
    )?;

    let res = ejecutar_bucle(&mut terminal, app, true);

    let _ = terminal.clear();
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), DisableMouseCapture)?;
    terminal.show_cursor()?;
    res
}

fn correr_fullscreen<W: Write>(mut writer: W, app: &mut App) -> io::Result<()> {
    enable_raw_mode()?;
    execute!(writer, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(writer);
    let mut terminal = Terminal::new(backend)?;

    let res = ejecutar_bucle(&mut terminal, app, false);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    res
}

fn ejecutar_bucle<W: Write>(
    terminal: &mut Terminal<CrosstermBackend<W>>,
    app: &mut App,
    es_inline: bool,
) -> io::Result<()> {
    while !app.salir && !app.cambiar_vista {
        app.tick_update();
        terminal.draw(|f| {
            if es_inline {
                ui::dibujar_reducido(f, app);
            } else {
                ui::dibujar(f, app);
            }
        })?;

        if event::poll(Duration::from_millis(33))? {
            match event::read()? {
                Event::Key(k) => app.manejar_tecla(k),
                Event::Mouse(m) => app.manejar_raton(m),
                _ => {}
            }
        }
    }
    Ok(())
}
