mod app;
mod estado;
mod sistema;
mod tipos;
mod ui;

use crate::app::App;
use crate::estado::suite_termi;
use crate::sistema::{
    abrir_o_enfocar_tmux, buscar_binario, desinstalar_app, enfocar_ventana_tmux,
    instalar_o_actualizar_app, tamano_binario,
};
use crate::tipos::{AccionSalida, AppEntrada};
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

    if let Some(first) = args.first().map(|s| s.as_str()) {
        match first {
            "list" | "status" => {
                cli_listar();
                return Ok(());
            }
            "install" | "instalar" => {
                if !cli_instalar(&args[1..], false) {
                    std::process::exit(1);
                }
                return Ok(());
            }
            "update" | "actualizar" => {
                if !cli_instalar(&args[1..], true) {
                    std::process::exit(1);
                }
                return Ok(());
            }
            "remove" | "uninstall" | "quitar" => {
                if !cli_desinstalar(&args[1..]) {
                    std::process::exit(1);
                }
                return Ok(());
            }
            _ => {}
        }
    }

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
                    "termi-os {} — Gestor, lanzador y centro de control de la familia termi-*\n\n\
                     Interfaz:\n  \
                     termi-os                   Abre el lanzador (recuerda tu último modo)\n  \
                     termi-os -c, --compact     Abre en modo reducido inline (sin borrar pantalla)\n  \
                     termi-os -f, --full        Abre el Centro de Control completo\n  \
                     termi-os --demo            Vista interactiva con datos de ejemplo\n\n\
                     Gestión de componentes termi-*:\n  \
                     termi-os status            Muestra las 8 herramientas y cuáles están instaladas\n  \
                     termi-os install all       Instala toda la familia termi-* en ~/.local/bin\n  \
                     termi-os install <apps..>  Instala solo las elegidas (ej. files api db)\n  \
                     termi-os update [apps..]   Actualiza las instaladas o las indicadas\n  \
                     termi-os remove <apps..>   Desinstala los binarios indicados\n\n\
                     Integración shell:\n  \
                     termi-os --out-file=RUTA   Escribe el comando elegido en RUTA (para wrapper shell)\n  \
                     termi-os --choose          Renderiza en /dev/tty e imprime el comando en stdout",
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

fn resolver_app<'a>(suite: &'a [AppEntrada], nombre: &str) -> Option<&'a AppEntrada> {
    let q = nombre.trim().to_lowercase();
    let con_prefijo = if q.starts_with("termi-") {
        q.clone()
    } else {
        format!("termi-{q}")
    };
    suite.iter().find(|e| {
        e.id.eq_ignore_ascii_case(&q)
            || e.id.eq_ignore_ascii_case(&con_prefijo)
            || e.comando.eq_ignore_ascii_case(&q)
            || e.nombre.eq_ignore_ascii_case(&q)
    })
}

fn cli_listar() {
    let suite = suite_termi();
    let mut instaladas = 0usize;
    println!("Familia termi-* ({} componentes):\n", suite.len());
    for app in &suite {
        let est = match tamano_binario(&app.binario)
            .or_else(|| buscar_binario(&app.binario).map(|_| "CLI".into()))
        {
            Some(tam) => {
                instaladas += 1;
                format!("● instalada ({tam:>6})")
            }
            None => "○ no instalada       ".into(),
        };
        println!(
            "  {est}  {:<12}  [{:<8}]  https://{}",
            app.id, app.categoria, app.repo
        );
    }
    println!(
        "\nInstaladas: {instaladas}/{}. Usa `termi-os install all` o `termi-os install <nombre>`.",
        suite.len()
    );
}

fn cli_instalar(objetivos: &[String], solo_actualizar: bool) -> bool {
    let suite = suite_termi();
    let lista: Vec<&AppEntrada> = if objetivos.is_empty() {
        if solo_actualizar {
            let inst: Vec<&AppEntrada> = suite
                .iter()
                .filter(|e| buscar_binario(&e.binario).is_some())
                .collect();
            if inst.is_empty() {
                println!("No hay apps termi-* instaladas. Usa `termi-os install all` o `termi-os install <app>`.");
                return true;
            }
            inst
        } else {
            eprintln!("Indica qué instalar: `termi-os install all` o `termi-os install files api db`");
            return false;
        }
    } else if objetivos
        .iter()
        .any(|o| matches!(o.to_lowercase().as_str(), "all" | "todas" | "todo"))
    {
        suite.iter().collect()
    } else {
        let mut elegidas = Vec::new();
        for obj in objetivos {
            match resolver_app(&suite, obj) {
                Some(app) => elegidas.push(app),
                None => {
                    eprintln!(
                        "Componente desconocido: '{obj}'. Disponibles: files, chat, mail, music, notes, api, db, vpn (o 'all')."
                    );
                    return false;
                }
            }
        }
        elegidas
    };

    let total = lista.len();
    let mut fallos = 0usize;
    for (idx, app) in lista.iter().enumerate() {
        let verbo = if solo_actualizar {
            "Actualizando"
        } else {
            "Instalando"
        };
        println!("[{}/{total}] {verbo} {} ({})...", idx + 1, app.id, app.repo);
        match instalar_o_actualizar_app(&app.id, &app.binario, &app.repo, true) {
            Ok((msg, tam)) => {
                let extra = tam.map(|t| format!(" ({t})")).unwrap_or_default();
                println!("  ✔ {msg}{extra}");
            }
            Err(err) => {
                eprintln!("  ✗ Error en {}: {err}", app.id);
                fallos += 1;
            }
        }
    }

    if fallos == 0 {
        println!("\nListo ({total}/{total}). Binarios instalados en ~/.local/bin/");
        true
    } else {
        eprintln!("\nTerminado con {fallos} error(es) de {total}.");
        false
    }
}

fn cli_desinstalar(objetivos: &[String]) -> bool {
    if objetivos.is_empty() {
        eprintln!("Indica qué desinstalar: `termi-os remove <app>` (ej. `termi-os remove vpn`)");
        return false;
    }
    let suite = suite_termi();
    let mut ok = true;
    for obj in objetivos {
        match resolver_app(&suite, obj) {
            Some(app) => match desinstalar_app(&app.binario) {
                Ok(msg) => println!("✔ {msg}"),
                Err(err) => {
                    eprintln!("✗ {err}");
                    ok = false;
                }
            },
            None => {
                eprintln!("Componente desconocido: '{obj}'");
                ok = false;
            }
        }
    }
    ok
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
