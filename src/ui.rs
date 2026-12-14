use crate::app::App;
use crate::tipos::{Modo, Paleta, PestanaIzq};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

pub fn dibujar(f: &mut Frame, app: &mut App) {
    let p = app.config.tema.paleta();
    let area = f.area();
    f.render_widget(
        Block::default().style(Style::default().bg(p.canvas).fg(p.texto)),
        area,
    );

    if app.reducido {
        let alto = ((app.entradas.len().clamp(6, 10) as u16) + 6)
            .min(area.height.saturating_sub(2).max(10));
        let ancho = 104.min(area.width.saturating_sub(4).max(52));
        let r = centrar_rect(area, ancho, alto);
        dibujar_reducido_en(f, app, r);
        return;
    }

    let mostrar_tarjetas = area.height >= 24;
    let constraints = if mostrar_tarjetas {
        vec![
            Constraint::Length(1), // Top bar
            Constraint::Length(4), // Tarjetas en vivo del ecosistema
            Constraint::Min(10),   // Cuerpo principal
            Constraint::Length(1), // Bottom bar
        ]
    } else {
        vec![
            Constraint::Length(1),
            Constraint::Length(0),
            Constraint::Min(10),
            Constraint::Length(1),
        ]
    };

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    dibujar_top_bar(f, app, root[0], &p);
    if mostrar_tarjetas {
        dibujar_tarjetas_ecosistema(f, app, root[1], &p);
    } else {
        app.hit_card_musica = Rect::default();
        app.hit_card_vpn = Rect::default();
        app.hit_card_notas = Rect::default();
        app.hit_card_dev = Rect::default();
    }
    dibujar_cuerpo(f, app, root[2], &p);
    dibujar_barra_inferior(f, app, root[3], &p);

    match app.modo {
        Modo::ModalNueva => dibujar_modal_nueva(f, app, area, &p),
        Modo::Ayuda => dibujar_modal_ayuda(f, area, &p),
        _ => {}
    }
}

pub fn dibujar_reducido(f: &mut Frame, app: &mut App) {
    let area = f.area();
    dibujar_reducido_en(f, app, area);
}

fn dibujar_reducido_en(f: &mut Frame, app: &mut App, area: Rect) {
    let p = app.config.tema.paleta();
    app.hits_apps.clear();
    app.hits_ventanas.clear();
    app.hit_abrir = Rect::default();
    app.hit_tmux = Rect::default();
    app.hit_compilar = Rect::default();
    app.hit_tab_suite = Rect::default();
    app.hit_tab_tmux = Rect::default();
    app.hit_card_musica = Rect::default();
    app.hit_card_vpn = Rect::default();
    app.hit_card_notas = Rect::default();
    app.hit_card_dev = Rect::default();

    let inst = app.total_instaladas();
    let tot = app.entradas.len();
    let mut tit_izq = vec![
        Span::styled(" ◈ ", Style::default().fg(p.acento).bg(p.sidebar)),
        Span::styled(
            "TERMI-OS",
            Style::default()
                .fg(p.texto)
                .bg(p.sidebar)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" · Rápido ", Style::default().fg(p.tenue).bg(p.sidebar)),
        Span::styled(
            format!(" ● {inst}/{tot} "),
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.exito)
                .add_modifier(Modifier::BOLD),
        ),
    ];
    if app.sistema.en_tmux {
        tit_izq.push(Span::styled(" ", Style::default().bg(p.sidebar)));
        tit_izq.push(Span::styled(
            " tmux ",
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.acento)
                .add_modifier(Modifier::BOLD),
        ));
    }
    tit_izq.push(Span::styled(" ", Style::default().bg(p.sidebar)));

    let btn_vista = " [Tab] Centro de control ";
    let bw = btn_vista.width() as u16;
    app.hit_vista = Rect::new(
        area.x + area.width.saturating_sub(bw + 2),
        area.y,
        bw,
        1,
    );

    let bloque = Block::default()
        .title_top(Line::from(tit_izq))
        .title_top(
            Line::from(vec![
                Span::styled(
                    btn_vista,
                    Style::default()
                        .fg(p.acento)
                        .bg(p.panel)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" ", Style::default().bg(p.sidebar)),
            ])
            .alignment(Alignment::Right),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.sidebar).fg(p.texto));

    let inner = bloque.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(bloque, area);

    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Buscador directo
            Constraint::Length(1), // Separador
            Constraint::Min(1),    // Lista compacta
            Constraint::Length(1), // Separador
            Constraint::Length(1), // Pie de atajos
        ])
        .split(inner);

    // 1. Buscador directo
    let busq_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(24), Constraint::Length(28)])
        .split(zonas[0]);

    let st_busq = Style::default().bg(p.panel).fg(p.texto);
    f.render_widget(Block::default().style(st_busq), zonas[0]);

    let mut busq_spans = vec![Span::styled(
        " ⌕ ",
        Style::default()
            .fg(p.acento)
            .bg(p.panel)
            .add_modifier(Modifier::BOLD),
    )];
    if app.busqueda.is_empty() {
        busq_spans.push(Span::styled("▍", Style::default().fg(p.acento).bg(p.panel)));
        busq_spans.push(Span::styled(
            "Escribe para filtrar, ↑↓ o 1-8 para lanzar directo...",
            Style::default().fg(p.tenue).bg(p.panel),
        ));
    } else {
        busq_spans.push(Span::styled(
            app.busqueda.clone(),
            Style::default()
                .fg(p.texto)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ));
        busq_spans.push(Span::styled("▍", Style::default().fg(p.acento).bg(p.panel)));
    }
    f.render_widget(
        Paragraph::new(Line::from(busq_spans)).style(st_busq),
        busq_cols[0],
    );

    let der_busq = if let Some((msg, _)) = &app.toast {
        Span::styled(
            format!("{msg} "),
            Style::default()
                .fg(p.acento)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        )
    } else if app.es_demo {
        Span::styled(
            format!("{} · Demo ", app.config.tema.nombre()),
            Style::default().fg(p.aviso).bg(p.panel),
        )
    } else {
        Span::styled(
            format!("{} · {} ", app.config.tema.nombre(), app.sistema.hora),
            Style::default().fg(p.tenue).bg(p.panel),
        )
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![der_busq]))
            .alignment(Alignment::Right)
            .style(st_busq),
        busq_cols[1],
    );

    // 2. Separador superior
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde).bg(p.sidebar),
        )),
        zonas[1],
    );

    // 3. Lista compacta (1 línea por app)
    let vis: Vec<(usize, crate::tipos::AppEntrada)> = app
        .filtradas()
        .into_iter()
        .map(|(i, e)| (i, e.clone()))
        .collect();
    let lista_area = zonas[2];
    app.area_lista = lista_area;

    if vis.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "  Ninguna app coincide — pulsa Esc para limpiar el filtro.",
                Style::default().fg(p.tenue).bg(p.sidebar),
            ))),
            lista_area,
        );
    } else {
        let max_rows = lista_area.height as usize;
        let off = if app.sel >= max_rows && max_rows > 0 {
            (app.sel + 1 - max_rows).min(vis.len().saturating_sub(max_rows))
        } else {
            0
        };
        let w = lista_area.width as usize;

        for (fila_i, (pos, (_, entrada))) in vis
            .iter()
            .enumerate()
            .skip(off)
            .take(max_rows)
            .enumerate()
        {
            let y = lista_area.y + fila_i as u16;
            let row_rect = Rect::new(lista_area.x, y, lista_area.width, 1);
            app.hits_apps.push((row_rect, pos));

            let sel = pos == app.sel;
            let bg = if sel { p.sel } else { p.sidebar };
            let cat_col = entrada.color.color(&p);
            let inst = app.esta_instalada(&entrada.id);
            let en_tmux = app.abierta_en_tmux(entrada);

            let num = if pos < 9 && app.busqueda.is_empty() {
                format!("[{}]", pos + 1)
            } else {
                " · ".into()
            };
            let nom = format!("{:<13}", recortar(&entrada.nombre, 13));
            let badge = format!(" {:^8} ", recortar(&entrada.categoria, 8));
            let estado_txt = if en_tmux {
                "● tmux"
            } else if inst {
                "● lista"
            } else {
                "○ falta"
            };
            let estado_col = if en_tmux {
                p.acento
            } else if inst {
                p.exito
            } else {
                p.peligro
            };

            let mut spans = vec![
                Span::styled(
                    if sel { "▌" } else { " " },
                    Style::default().fg(p.acento).bg(bg),
                ),
                Span::styled(
                    format!(" {num} "),
                    Style::default()
                        .fg(if sel { p.acento } else { p.tenue })
                        .bg(bg)
                        .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
                ),
                Span::styled(
                    format!("{} ", entrada.icono),
                    Style::default().fg(cat_col).bg(bg),
                ),
                Span::styled(
                    nom,
                    Style::default()
                        .fg(if sel { p.texto } else { p.tenue })
                        .bg(bg)
                        .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
                ),
                Span::styled(" ", Style::default().bg(bg)),
                Span::styled(
                    badge,
                    Style::default()
                        .fg(p.acento_oscuro)
                        .bg(cat_col)
                        .add_modifier(Modifier::BOLD),
                ),
            ];

            let mut usado = 1 + 5 + 2 + 13 + 1 + 10;
            let estado_w = estado_txt.width() + 2;

            if w >= usado + 21 + estado_w {
                let alias_s = format!("  {:<19}", recortar(&entrada.alias_texto, 19));
                usado += alias_s.width();
                spans.push(Span::styled(
                    alias_s,
                    Style::default()
                        .fg(if sel { p.texto } else { p.tenue })
                        .bg(bg),
                ));
            }

            if w >= usado + 18 + estado_w {
                let libre_desc = w.saturating_sub(usado + estado_w + 3);
                let desc = recortar(&entrada.descripcion, libre_desc);
                let desc_s = format!("  {desc}");
                usado += desc_s.width();
                spans.push(Span::styled(desc_s, Style::default().fg(p.tenue).bg(bg)));
            }

            let pad = w.saturating_sub(usado + estado_w);
            if pad > 0 {
                spans.push(Span::styled(" ".repeat(pad), Style::default().bg(bg)));
            }
            spans.push(Span::styled(
                format!(" {estado_txt} "),
                Style::default().fg(estado_col).bg(bg),
            ));

            f.render_widget(
                Paragraph::new(Line::from(spans)).style(Style::default().bg(bg)),
                row_rect,
            );
        }
    }

    // 4. Separador inferior
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[3].width as usize),
            Style::default().fg(p.borde).bg(p.sidebar),
        )),
        zonas[3],
    );

    // 5. Pie de atajos compacto
    let st = Style::default().bg(p.sidebar).fg(p.tenue);
    let items: &[(&str, &str)] = &[
        ("⏎", "Abrir"),
        ("1-8", "Directo"),
        ("^T", "tmux"),
        ("Tab", "Centro de control"),
        ("F2", "Tema"),
        ("Esc", "Salir"),
    ];
    let mut pie = vec![Span::styled(" ", st)];
    for (i, (k, d)) in items.iter().enumerate() {
        if i > 0 {
            pie.push(Span::styled(
                " · ",
                Style::default().fg(p.borde).bg(p.sidebar),
            ));
        }
        pie.push(Span::styled(
            *k,
            Style::default()
                .fg(p.acento)
                .bg(p.sidebar)
                .add_modifier(Modifier::BOLD),
        ));
        pie.push(Span::styled(format!(" {d}"), st));
    }
    f.render_widget(Paragraph::new(Line::from(pie)).style(st), zonas[4]);
}

fn dibujar_top_bar(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let st = Style::default().bg(p.panel).fg(p.texto);
    f.render_widget(Block::default().style(st), area);

    let inst = app.total_instaladas();
    let tot = app.entradas.len();

    let mut izq = vec![
        Span::styled(" ◈ ", Style::default().fg(p.acento).bg(p.panel)),
        Span::styled(
            "TERMI-OS",
            Style::default()
                .fg(p.texto)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  ", st),
        Span::styled(
            format!(" ● {inst}/{tot} apps "),
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.exito)
                .add_modifier(Modifier::BOLD),
        ),
    ];
    if app.sistema.en_tmux {
        let n_win = app.ecosistema.ventanas_detalle.len().max(app.sistema.ventanas_tmux.len());
        izq.push(Span::styled(" ", st));
        izq.push(Span::styled(
            if n_win > 0 {
                format!(" tmux:{n_win} ")
            } else {
                " tmux ".into()
            },
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.acento)
                .add_modifier(Modifier::BOLD),
        ));
    }
    if !app.ecosistema.vpn.activas.is_empty() {
        izq.push(Span::styled(" ", st));
        izq.push(Span::styled(
            " VPN ",
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.cian)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let centro = if let Some((msg, _)) = &app.toast {
        vec![Span::styled(
            format!(" {msg} "),
            Style::default()
                .fg(p.acento)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        )]
    } else {
        let bat = app
            .ecosistema
            .bateria
            .as_deref()
            .map(|b| format!("  ·  bat {b}"))
            .unwrap_or_default();
        vec![Span::styled(
            format!("{}  ·  {}{bat}", app.sistema.host, app.sistema.disco_libre),
            Style::default().fg(p.tenue).bg(p.panel),
        )]
    };

    let pill_rapido = " [Tab] Rápido ";
    let mut der = vec![
        Span::styled(
            pill_rapido,
            Style::default()
                .fg(p.acento)
                .bg(p.sel)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {} · {} ", app.config.tema.nombre(), app.sistema.hora),
            Style::default().fg(p.tenue).bg(p.panel),
        ),
    ];
    if app.es_demo {
        der.push(Span::styled(
            " Demo ",
            Style::default()
                .fg(p.aviso)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(44),
            Constraint::Min(10),
            Constraint::Length(42),
        ])
        .split(area);

    let der_len: usize = der.iter().map(|s| s.content.width()).sum();
    let pill_x = cols[2].x + cols[2].width.saturating_sub(der_len as u16);
    app.hit_vista = Rect::new(pill_x, cols[2].y, pill_rapido.width() as u16, 1);

    f.render_widget(Paragraph::new(Line::from(izq)).style(st), cols[0]);
    f.render_widget(
        Paragraph::new(Line::from(centro))
            .alignment(Alignment::Center)
            .style(st),
        cols[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(der))
            .alignment(Alignment::Right)
            .style(st),
        cols[2],
    );
}

fn dibujar_tarjetas_ecosistema(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
        ])
        .split(area);

    app.hit_card_musica = cols[0];
    app.hit_card_vpn = cols[1];
    app.hit_card_notas = cols[2];
    app.hit_card_dev = cols[3];

    let eco = &app.ecosistema;
    let w_in = |r: Rect| r.width.saturating_sub(4) as usize;

    // 1. MÚSICA
    let (mus_borde, mus_l1, mus_l2, mus_col) = if !eco.cargado {
        (p.borde, "Consultando...".to_string(), "termi-music", p.tenue)
    } else if eco.musica.activa {
        let pref = if eco.musica.pausada { "|| " } else { "▶ " };
        let l1 = format!(
            "{pref}{}",
            recortar(&eco.musica.titulo, w_in(cols[0]).saturating_sub(2))
        );
        let l2 = if eco.musica.pausada {
            "[Espacio] Reanudar · en pausa"
        } else {
            "[Espacio] Pausar · sonando"
        };
        (
            p.acento,
            l1,
            l2,
            if eco.musica.pausada { p.aviso } else { p.texto },
        )
    } else {
        (
            p.borde,
            "○ Sin reproducción".to_string(),
            "[Espacio] Abrir termi-music",
            p.tenue,
        )
    };
    dibujar_tarjeta(
        f,
        cols[0],
        " ♫ MÚSICA ",
        mus_borde,
        p.acento,
        &mus_l1,
        mus_col,
        mus_l2,
        p,
    );

    // 2. VPN
    let (vpn_borde, vpn_l1, vpn_l2, vpn_col) = if !eco.cargado {
        (p.borde, "Consultando...".into(), "termi-vpn".into(), p.tenue)
    } else if !eco.vpn.activas.is_empty() {
        let nombre = eco.vpn.activas.join(", ");
        (
            p.exito,
            format!("● {}", recortar(&nombre, w_in(cols[1]).saturating_sub(2))),
            format!("{} perfiles · Clic → termi-vpn", eco.vpn.total),
            p.exito,
        )
    } else {
        (
            p.borde,
            "○ Sin VPN activa".into(),
            format!("{} perfiles · Clic → termi-vpn", eco.vpn.total),
            p.tenue,
        )
    };
    dibujar_tarjeta(
        f,
        cols[1],
        " ◈ VPN ",
        vpn_borde,
        p.exito,
        &vpn_l1,
        vpn_col,
        &vpn_l2,
        p,
    );

    // 3. NOTAS
    let (not_l1, not_l2, not_col) = if !eco.cargado {
        ("Escaneando...".into(), "~/Notes".into(), p.tenue)
    } else {
        let l1 = format!("{} notas en ~/Notes", eco.notas.total_notas);
        let (l2, col) = if eco.notas.tareas_pendientes > 0 {
            (
                format!("{} tareas pendientes [ ]", eco.notas.tareas_pendientes),
                p.aviso,
            )
        } else {
            ("Sin tareas pendientes ✔".into(), p.exito)
        };
        (l1, l2, col)
    };
    dibujar_tarjeta(
        f,
        cols[2],
        " ❖ NOTAS ",
        p.borde,
        p.aviso,
        &not_l1,
        p.texto,
        &not_l2,
        &Paleta {
            tenue: not_col,
            ..p.clone()
        },
    );

    // 4. DEV (API + SQL)
    let (dev_l1, dev_l2) = if !eco.cargado {
        ("Escaneando...".into(), "API · SQL".into())
    } else {
        (
            format!(
                "{} proy. API · {} BD",
                eco.dev.proyectos_api, eco.dev.conexiones_db
            ),
            format!("{} scripts .sql en ~/sql", eco.dev.scripts_sql),
        )
    };
    dibujar_tarjeta(
        f,
        cols[3],
        " ◇ DEV · API / SQL ",
        p.borde,
        p.cian,
        &dev_l1,
        p.texto,
        &dev_l2,
        p,
    );
}

#[allow(clippy::too_many_arguments)]
fn dibujar_tarjeta(
    f: &mut Frame,
    area: Rect,
    titulo: &str,
    borde: ratatui::style::Color,
    col_tit: ratatui::style::Color,
    linea1: &str,
    col1: ratatui::style::Color,
    linea2: &str,
    p: &Paleta,
) {
    let bloque = Block::default()
        .title(titulo)
        .title_style(Style::default().fg(col_tit).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(borde))
        .style(Style::default().bg(p.sidebar).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    let max_w = inner.width.saturating_sub(2) as usize;
    let l1 = format!(" {}", recortar(linea1, max_w));
    let l2 = format!(" {}", recortar(linea2, max_w));
    f.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                l1,
                Style::default().fg(col1).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(l2, Style::default().fg(p.tenue))),
        ]),
        inner,
    );
}

fn dibujar_cuerpo(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(44), Constraint::Min(48)])
        .split(area);

    dibujar_panel_izquierdo(f, app, cols[0], p);
    match app.pestana {
        PestanaIzq::Suite => dibujar_detalle_app(f, app, cols[1], p),
        PestanaIzq::VentanasTmux => dibujar_detalle_ventana(f, app, cols[1], p),
    }
}

fn dibujar_panel_izquierdo(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    app.area_lista = area;
    app.hits_apps.clear();
    app.hits_ventanas.clear();

    let partes = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Buscador
            Constraint::Length(1), // Pestañas Suite / tmux
            Constraint::Min(6),    // Lista
        ])
        .split(area);

    // Buscador superior
    let buscando = app.modo == Modo::Buscar;
    let b_busq = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if buscando { p.acento } else { p.borde }))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let txt_b = if buscando {
        format!(" ⌕ {}▍", app.busqueda)
    } else if app.busqueda.is_empty() {
        " ⌕ Buscar en tu suite... (/)".into()
    } else {
        format!(" ⌕ {}", app.busqueda)
    };
    f.render_widget(
        Paragraph::new(Span::styled(
            txt_b,
            Style::default().fg(if buscando || !app.busqueda.is_empty() {
                p.texto
            } else {
                p.tenue
            }),
        ))
        .block(b_busq),
        partes[0],
    );

    // Selector de pestaña: Suite vs Ventanas tmux
    let n_apps = app.filtradas().len();
    let n_win = app.ecosistema.ventanas_detalle.len();
    let lbl_suite = format!(" ◈ Suite ({n_apps}) ");
    let lbl_tmux = format!(" ⇄ tmux ({n_win}) ");
    let sw = lbl_suite.width() as u16;
    let tw = lbl_tmux.width() as u16;
    app.hit_tab_suite = Rect::new(partes[1].x, partes[1].y, sw, 1);
    app.hit_tab_tmux = Rect::new(partes[1].x + sw + 1, partes[1].y, tw, 1);

    let st_act = Style::default()
        .fg(p.acento_oscuro)
        .bg(p.acento)
        .add_modifier(Modifier::BOLD);
    let st_inact = Style::default().fg(p.tenue).bg(p.panel);

    let tab_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(8)])
        .split(partes[1]);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                lbl_suite,
                if app.pestana == PestanaIzq::Suite {
                    st_act
                } else {
                    st_inact
                },
            ),
            Span::styled(" ", Style::default().bg(p.canvas)),
            Span::styled(
                lbl_tmux,
                if app.pestana == PestanaIzq::VentanasTmux {
                    st_act
                } else {
                    st_inact
                },
            ),
        ])),
        tab_cols[0],
    );
    f.render_widget(
        Paragraph::new(Span::styled("[w] ", Style::default().fg(p.tenue)))
            .alignment(Alignment::Right),
        tab_cols[1],
    );

    match app.pestana {
        PestanaIzq::Suite => dibujar_lista_suite(f, app, partes[2], p),
        PestanaIzq::VentanasTmux => dibujar_lista_ventanas(f, app, partes[2], p),
    }
}

fn dibujar_lista_suite(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let vis: Vec<(usize, crate::tipos::AppEntrada)> = app
        .filtradas()
        .into_iter()
        .map(|(i, e)| (i, e.clone()))
        .collect();

    let bloque = Block::default()
        .title(format!(" Suite termi-* ({}) ", vis.len()))
        .title_style(Style::default().fg(p.acento).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.borde_activo))
        .style(Style::default().bg(p.sidebar).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    if vis.is_empty() {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  Ninguna app coincide con la búsqueda.",
                    Style::default().fg(p.tenue),
                )),
            ]),
            inner,
        );
        return;
    }

    let max_cards = (inner.height as usize + 1) / 3;
    let off = if app.sel >= max_cards && max_cards > 0 {
        (app.sel + 1 - max_cards).min(vis.len().saturating_sub(max_cards))
    } else {
        0
    };

    let mut y = inner.y;
    let max_y = inner.y + inner.height;
    let w = inner.width as usize;

    for (pos, (_, entrada)) in vis.iter().enumerate().skip(off).take(max_cards) {
        if y + 2 > max_y {
            break;
        }
        let sel = pos == app.sel;
        let bg = if sel { p.sel } else { p.sidebar };
        let rect = Rect::new(inner.x, y, inner.width, 2);
        app.hits_apps.push((rect, pos));

        let num = if pos < 9 {
            format!("[{}]", pos + 1)
        } else {
            " · ".into()
        };
        let cat_col = entrada.color.color(p);
        let badge = format!(" {:^8} ", recortar(&entrada.categoria, 8));
        let inst = app.esta_instalada(&entrada.id);
        let en_tmux = app.abierta_en_tmux(entrada);
        let compilando = app.compilando_id.as_deref() == Some(entrada.id.as_str());

        let max_nom = w.saturating_sub(9 + badge.width());
        let nom = recortar(&entrada.nombre, max_nom);
        let pad1 = w.saturating_sub(8 + nom.width() + badge.width());

        let l1 = Line::from(vec![
            Span::styled(
                if sel { "▌" } else { " " },
                Style::default().fg(p.acento).bg(bg),
            ),
            Span::styled(
                format!(" {num} "),
                Style::default().fg(if sel { p.acento } else { p.tenue }).bg(bg),
            ),
            Span::styled(
                format!("{} ", entrada.icono),
                Style::default().fg(cat_col).bg(bg),
            ),
            Span::styled(
                nom,
                Style::default()
                    .fg(if sel { p.texto } else { p.tenue })
                    .bg(bg)
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(" ".repeat(pad1), Style::default().bg(bg)),
            Span::styled(
                badge,
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(cat_col)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);

        let git_tag = app
            .ecosistema
            .git_por_id
            .get(&entrada.id)
            .map(|g| {
                if g.cambios > 0 {
                    (format!("±{} ", g.cambios), p.aviso)
                } else {
                    ("✔ ".into(), p.tenue)
                }
            });

        let estado_txt = if compilando {
            "↻ build"
        } else if en_tmux {
            "● tmux"
        } else if inst {
            "● lista"
        } else {
            "○ falta"
        };
        let estado_col = if compilando {
            p.aviso
        } else if en_tmux {
            p.acento
        } else if inst {
            p.exito
        } else {
            p.peligro
        };
        let git_w = git_tag.as_ref().map(|(s, _)| s.width()).unwrap_or(0);
        let alias_s = format!(
            "     {}",
            recortar(&entrada.alias_texto, w.saturating_sub(14 + git_w))
        );
        let pad2 = w.saturating_sub(alias_s.width() + git_w + estado_txt.width() + 1);
        let mut l2_spans = vec![
            Span::styled(alias_s, Style::default().fg(p.tenue).bg(bg)),
            Span::styled(" ".repeat(pad2), Style::default().bg(bg)),
        ];
        if let Some((gt, gc)) = git_tag {
            l2_spans.push(Span::styled(gt, Style::default().fg(gc).bg(bg)));
        }
        l2_spans.push(Span::styled(
            format!("{estado_txt} "),
            Style::default().fg(estado_col).bg(bg),
        ));

        f.render_widget(Paragraph::new(vec![l1, Line::from(l2_spans)]), rect);
        y += 2;
        if y < max_y {
            f.render_widget(
                Paragraph::new(Span::styled(
                    "─".repeat(w),
                    Style::default().fg(p.borde).bg(p.sidebar),
                )),
                Rect::new(inner.x, y, inner.width, 1),
            );
            y += 1;
        }
    }
}

fn dibujar_lista_ventanas(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let ventanas = app.ecosistema.ventanas_detalle.clone();
    let bloque = Block::default()
        .title(format!(" Ventanas tmux activas ({}) ", ventanas.len()))
        .title_style(Style::default().fg(p.acento).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.borde_activo))
        .style(Style::default().bg(p.sidebar).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    if ventanas.is_empty() {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    if app.sistema.en_tmux {
                        "  Sin ventanas detectadas (pulsa r)."
                    } else {
                        "  No estás dentro de una sesión tmux."
                    },
                    Style::default().fg(p.tenue),
                )),
            ]),
            inner,
        );
        return;
    }

    let max_cards = (inner.height as usize + 1) / 3;
    let off = if app.sel_ventana >= max_cards && max_cards > 0 {
        (app.sel_ventana + 1 - max_cards).min(ventanas.len().saturating_sub(max_cards))
    } else {
        0
    };
    let mut y = inner.y;
    let max_y = inner.y + inner.height;
    let w = inner.width as usize;

    for (pos, v) in ventanas.iter().enumerate().skip(off).take(max_cards) {
        if y + 2 > max_y {
            break;
        }
        let sel = pos == app.sel_ventana;
        let bg = if sel { p.sel } else { p.sidebar };
        let rect = Rect::new(inner.x, y, inner.width, 2);
        app.hits_ventanas.push((rect, pos));

        let badge = if v.activa { " ACTIVA " } else { "  BG   " };
        let b_col = if v.activa { p.exito } else { p.borde };
        let b_fg = if v.activa { p.acento_oscuro } else { p.texto };
        let idx_s = format!(" #{} ", v.indice);
        let max_nom = w.saturating_sub(2 + idx_s.width() + badge.width() + 2);
        let nom = recortar(&v.nombre, max_nom);
        let pad1 = w.saturating_sub(1 + idx_s.width() + nom.width() + badge.width());

        let l1 = Line::from(vec![
            Span::styled(
                if sel { "▌" } else { " " },
                Style::default().fg(p.acento).bg(bg),
            ),
            Span::styled(
                idx_s,
                Style::default()
                    .fg(if sel { p.acento } else { p.tenue })
                    .bg(bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                nom,
                Style::default()
                    .fg(if sel { p.texto } else { p.tenue })
                    .bg(bg)
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(" ".repeat(pad1), Style::default().bg(bg)),
            Span::styled(
                badge,
                Style::default()
                    .fg(b_fg)
                    .bg(b_col)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);

        let cmd_s = format!("     {} · {}", v.comando, v.ruta);
        let l2 = Line::from(Span::styled(
            recortar(&cmd_s, w.saturating_sub(1)),
            Style::default().fg(p.tenue).bg(bg),
        ));

        f.render_widget(Paragraph::new(vec![l1, l2]).style(Style::default().bg(bg)), rect);
        y += 2;
        if y < max_y {
            f.render_widget(
                Paragraph::new(Span::styled(
                    "─".repeat(w),
                    Style::default().fg(p.borde).bg(p.sidebar),
                )),
                Rect::new(inner.x, y, inner.width, 1),
            );
            y += 1;
        }
    }
}

fn dibujar_detalle_app(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let bloque = Block::default()
        .title(" Centro de control y atajos ")
        .title_style(Style::default().fg(p.tenue).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.borde))
        .style(Style::default().bg(p.canvas).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    let Some(e) = app.seleccionada().cloned() else {
        return;
    };

    let git = app.ecosistema.git_por_id.get(&e.id).cloned();
    let compilando = app.compilando_id.as_deref() == Some(e.id.as_str());
    let tiene_build_msg = app
        .ultimo_build
        .as_ref()
        .map(|(id, _, _)| id == &e.id)
        .unwrap_or(false);

    let meta_h = if compilando || tiene_build_msg { 5 } else { 4 };
    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),      // Cabecera + botones
            Constraint::Length(1),      // Separador
            Constraint::Length(3),      // Descripción
            Constraint::Length(meta_h), // Metadatos (comando, binario, git, build)
            Constraint::Length(1),      // Separador
            Constraint::Min(4),         // Atajos
        ])
        .split(inner);

    // Cabecera
    let cat_col = e.color.color(p);
    let en_tmux = app.abierta_en_tmux(&e);
    let cab_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(24), Constraint::Length(36)])
        .split(zonas[0]);

    f.render_widget(
        Block::default().style(Style::default().bg(p.panel)),
        zonas[0],
    );
    f.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(" ", Style::default().bg(p.panel)),
                Span::styled(
                    format!(" {} {} ", e.icono, e.categoria),
                    Style::default()
                        .fg(p.acento_oscuro)
                        .bg(cat_col)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", Style::default().bg(p.panel)),
                Span::styled(
                    e.nombre.clone(),
                    Style::default()
                        .fg(p.texto)
                        .bg(p.panel)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!(" Alias: {}", e.alias_texto),
                    Style::default().fg(p.tenue).bg(p.panel),
                ),
                if en_tmux {
                    Span::styled(
                        "  ·  ● en tmux",
                        Style::default()
                            .fg(p.acento)
                            .bg(p.panel)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::raw("")
                },
            ]),
        ]),
        cab_cols[0],
    );

    let inst = app.esta_instalada(&e.id);
    let tiene_repo = !e.repo.is_empty();
    let abrir_lbl = if inst || !tiene_repo {
        " ▶ Abrir [⏎] "
    } else {
        " ↓ Instalar [⏎] "
    };
    let tmux_lbl = if en_tmux {
        " ⇄ Ir a tmux [t] "
    } else {
        " + Ventana tmux [t] "
    };
    let comp_lbl = if compilando {
        " ↻ Compilando... "
    } else if inst {
        " ↻ Actualizar [u] "
    } else {
        " ↓ Instalar [i] "
    };

    let aw = abrir_lbl.width() as u16;
    let tw = tmux_lbl.width() as u16;
    let cw = comp_lbl.width() as u16;
    app.hit_abrir = Rect::new(
        cab_cols[1].x + cab_cols[1].width.saturating_sub(aw + 1),
        cab_cols[1].y,
        aw,
        1,
    );
    app.hit_tmux = Rect::new(
        cab_cols[1].x + cab_cols[1].width.saturating_sub(tw + 1),
        cab_cols[1].y + 1,
        tw,
        1,
    );
    app.hit_compilar = if tiene_repo {
        Rect::new(
            cab_cols[1].x + cab_cols[1].width.saturating_sub(cw + 1),
            cab_cols[1].y + 2,
            cw,
            1,
        )
    } else {
        Rect::default()
    };

    let mut btns = vec![Line::from(Span::styled(
        format!("{abrir_lbl} "),
        Style::default()
            .fg(p.acento_oscuro)
            .bg(if inst || !tiene_repo { p.exito } else { p.cian })
            .add_modifier(Modifier::BOLD),
    ))];
    if app.sistema.en_tmux && inst {
        btns.push(Line::from(Span::styled(
            format!("{tmux_lbl} "),
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.acento)
                .add_modifier(Modifier::BOLD),
        )));
    } else {
        btns.push(Line::from(""));
    }
    if tiene_repo {
        btns.push(Line::from(Span::styled(
            format!("{comp_lbl} "),
            Style::default()
                .fg(if compilando || !inst { p.acento_oscuro } else { p.texto })
                .bg(if compilando {
                    p.aviso
                } else if !inst {
                    p.cian
                } else {
                    p.sel
                })
                .add_modifier(Modifier::BOLD),
        )));
    }
    f.render_widget(
        Paragraph::new(btns).alignment(Alignment::Right),
        cab_cols[1],
    );

    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[1],
    );

    // Descripción
    let desc_area = Rect::new(
        zonas[2].x + 2,
        zonas[2].y,
        zonas[2].width.saturating_sub(4),
        zonas[2].height,
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            e.descripcion.clone(),
            Style::default().fg(p.texto),
        ))
        .wrap(Wrap { trim: true }),
        desc_area,
    );

    // Metadatos reales
    let estado_bin = match app.instaladas.get(&e.id).and_then(|o| o.as_ref()) {
        Some(tam) => format!("● Instalado ({tam}) · {}", e.binario),
        None => format!("○ No encontrado en PATH ({})", e.binario),
    };
    let col_bin = if app.esta_instalada(&e.id) {
        p.exito
    } else {
        p.peligro
    };
    let mut meta = vec![
        fila_meta("Comando", &e.comando, p.acento, p),
        fila_meta("Binario", &estado_bin, col_bin, p),
    ];
    if let Some(g) = &git {
        let (txt_g, col_g) = if g.cambios > 0 {
            (
                format!(
                    "{} · {} · ● {} cambio(s) sin commit",
                    g.rama, g.commit, g.cambios
                ),
                p.aviso,
            )
        } else {
            (format!("{} · {} · ✔ limpio", g.rama, g.commit), p.exito)
        };
        meta.push(fila_meta("Repo local", &txt_g, col_g, p));
    } else if !e.repo.is_empty() {
        meta.push(fila_meta("Repositorio", &e.repo, p.azul, p));
    }
    if compilando {
        meta.push(fila_meta(
            "Compilación",
            "↻ Ejecutando cargo build --release e instalando...",
            p.aviso,
            p,
        ));
    } else if let Some((id, ok, msg)) = &app.ultimo_build {
        if id == &e.id {
            meta.push(fila_meta(
                "Último build",
                msg,
                if *ok { p.exito } else { p.peligro },
                p,
            ));
        }
    }
    f.render_widget(Paragraph::new(meta), zonas[3]);

    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[4].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[4],
    );

    // Atajos clave
    let mut atajos_lines = vec![Line::from(Span::styled(
        "  ATAJOS PRINCIPALES",
        Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
    ))];
    if e.atajos.is_empty() {
        atajos_lines.push(Line::from(Span::styled(
            "  Pulsa [Enter] para abrir o [t] para abrir en una ventana de tmux.",
            Style::default().fg(p.tenue),
        )));
    } else {
        for (k, d) in &e.atajos {
            atajos_lines.push(Line::from(vec![
                Span::styled(
                    format!("  {k:<18}"),
                    Style::default().fg(cat_col).add_modifier(Modifier::BOLD),
                ),
                Span::styled(d.clone(), Style::default().fg(p.texto)),
            ]));
        }
    }
    f.render_widget(Paragraph::new(atajos_lines), zonas[5]);
}

fn dibujar_detalle_ventana(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    app.hit_tmux = Rect::default();
    app.hit_compilar = Rect::default();

    let bloque = Block::default()
        .title(" Gestor de ventanas tmux ")
        .title_style(Style::default().fg(p.tenue).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.borde))
        .style(Style::default().bg(p.canvas).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    let Some(v) = app.ventana_seleccionada().cloned() else {
        app.hit_abrir = Rect::default();
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  No hay ventanas tmux seleccionadas.",
                    Style::default().fg(p.tenue),
                )),
            ]),
            inner,
        );
        return;
    };

    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(5),
            Constraint::Length(1),
            Constraint::Min(4),
        ])
        .split(inner);

    let cab_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(24), Constraint::Length(28)])
        .split(zonas[0]);
    f.render_widget(
        Block::default().style(Style::default().bg(p.panel)),
        zonas[0],
    );
    f.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(" ", Style::default().bg(p.panel)),
                Span::styled(
                    format!(" #{} ", v.indice),
                    Style::default()
                        .fg(p.acento_oscuro)
                        .bg(p.acento)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", Style::default().bg(p.panel)),
                Span::styled(
                    v.nombre.clone(),
                    Style::default()
                        .fg(p.texto)
                        .bg(p.panel)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(Span::styled(
                if v.activa {
                    " ● Ventana activa actual"
                } else {
                    " ○ En segundo plano dentro de tu sesión tmux"
                },
                Style::default()
                    .fg(if v.activa { p.exito } else { p.tenue })
                    .bg(p.panel),
            )),
        ]),
        cab_cols[0],
    );

    let saltar_lbl = " ⇄ Ir a ventana [⏎] ";
    let sw = saltar_lbl.width() as u16;
    app.hit_abrir = Rect::new(
        cab_cols[1].x + cab_cols[1].width.saturating_sub(sw + 1),
        cab_cols[1].y,
        sw,
        1,
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!("{saltar_lbl} "),
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.exito)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Right),
        cab_cols[1],
    );

    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[1],
    );

    let meta = vec![
        fila_meta("Índice", &format!("#{}", v.indice), p.acento, p),
        fila_meta("Proceso", &v.comando, p.cian, p),
        fila_meta("Carpeta", &v.ruta, p.texto, p),
        fila_meta(
            "Estado",
            if v.activa { "● Activa" } else { "○ Abierta en segundo plano" },
            if v.activa { p.exito } else { p.tenue },
            p,
        ),
    ];
    f.render_widget(Paragraph::new(meta), zonas[2]);

    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[3].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[3],
    );

    let acciones = vec![
        Line::from(Span::styled(
            "  ACCIONES DE VENTANA",
            Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(
                format!("  {:<18}", "Enter / 1-9"),
                Style::default().fg(p.exito).add_modifier(Modifier::BOLD),
            ),
            Span::styled("Saltar de inmediato a esta ventana de tmux", Style::default().fg(p.texto)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("  {:<18}", "x"),
                Style::default().fg(p.peligro).add_modifier(Modifier::BOLD),
            ),
            Span::styled("Cerrar esta ventana (si no es la activa)", Style::default().fg(p.texto)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("  {:<18}", "w / r"),
                Style::default().fg(p.acento).add_modifier(Modifier::BOLD),
            ),
            Span::styled("Volver a Suite termi-* / Refrescar ventanas", Style::default().fg(p.texto)),
        ]),
    ];
    f.render_widget(Paragraph::new(acciones), zonas[4]);
}

fn fila_meta(lbl: &str, val: &str, col: ratatui::style::Color, p: &Paleta) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {lbl:<14}"),
            Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
        ),
        Span::styled(val.to_string(), Style::default().fg(col)),
    ])
}

fn dibujar_barra_inferior(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let st = Style::default().bg(p.sidebar).fg(p.tenue);
    let items: &[(&str, &str)] = match app.modo {
        Modo::Buscar => &[("⏎", "Abrir"), ("↑↓", "Elegir"), ("Esc", "Limpiar")],
        Modo::ModalNueva => &[("Tab", "Campo"), ("⏎", "Guardar"), ("Esc", "Cancelar")],
        _ if app.pestana == PestanaIzq::VentanasTmux => &[
            ("⏎/1-9", "Saltar"),
            ("x", "Cerrar"),
            ("w", "Suite"),
            ("r", "Refrescar"),
            ("Tab", "Rápido"),
            ("F2", "Tema"),
            ("?", "Ayuda"),
            ("q", "Salir"),
        ],
        _ => &[
            ("⏎/1-8", "Abrir"),
            ("t", "tmux"),
            ("w", "Ventanas"),
            ("i/u", "Inst./Act."),
            ("I", "Todas"),
            ("Esp.", "Música"),
            ("n/d", "App"),
            ("r", "Refrescar"),
            ("Tab", "Rápido"),
            ("?", "Ayuda"),
        ],
    };

    let mut spans = vec![Span::styled(" ", st)];
    for (i, (k, d)) in items.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(
                " · ",
                Style::default().fg(p.borde).bg(p.sidebar),
            ));
        }
        spans.push(Span::styled(
            *k,
            Style::default()
                .fg(p.acento)
                .bg(p.sidebar)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(format!(" {d}"), st));
    }
    f.render_widget(Paragraph::new(Line::from(spans)).style(st), area);
}

fn dibujar_modal_nueva(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 68.min(area.width.saturating_sub(4)), 14);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Añadir herramienta a Termi-OS ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(8),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let cur = |i: usize| if app.form_campo == i { "▍" } else { "" };
    let col = |i: usize| if app.form_campo == i { p.acento } else { p.texto };
    let lineas = vec![
        Line::from(Span::styled("  Nombre:", Style::default().fg(p.tenue))),
        Line::from(Span::styled(
            format!("  {}{}", app.form_nombre, cur(0)),
            Style::default().fg(col(0)).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  Categoría corta (ej. DEV, RED, MONITOR):",
            Style::default().fg(p.tenue),
        )),
        Line::from(Span::styled(
            format!("  {}{}", app.form_categoria, cur(1)),
            Style::default().fg(col(1)).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  Comando o alias a ejecutar:",
            Style::default().fg(p.tenue),
        )),
        Line::from(Span::styled(
            format!("  {}{}", app.form_comando, cur(2)),
            Style::default().fg(col(2)).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  Descripción breve:",
            Style::default().fg(p.tenue),
        )),
        Line::from(Span::styled(
            format!("  {}{}", app.form_desc, cur(3)),
            Style::default().fg(col(3)).add_modifier(Modifier::BOLD),
        )),
    ];
    f.render_widget(Paragraph::new(lineas), zonas[0]);
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[1],
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "  [Tab] Siguiente campo  ·  [⏎] Guardar  ·  [Esc] Cancelar",
            Style::default().fg(p.tenue),
        )),
        zonas[2],
    );
}

fn dibujar_modal_ayuda(f: &mut Frame, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 78.min(area.width.saturating_sub(4)), 16);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Atajos de Termi-OS ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(9),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let atajos = [
        ("Enter / 1-8", "Abrir app seleccionada (o instalarla si falta)"),
        ("Tab", "Alternar entre Modo reducido (inline) y Centro de control"),
        ("i / u / I / X", "Instalar-actualizar app / Instalar todas / Desinstalar"),
        ("w / x", "Cambiar entre Suite y Ventanas tmux / Cerrar ventana tmux"),
        ("t / ^T", "Abrir o enfocar la app en su ventana dedicada de tmux"),
        ("Espacio", "Pausar o reanudar termi-music en vivo (o abrirla)"),
        ("r / /", "Refrescar telemetría en vivo / Buscar en la suite"),
        ("n / d", "Añadir una herramienta propia / Quitar personalizada"),
        ("F2 / ? / Esc", "Cambiar tema (5 temas) / Ayuda / Salir"),
    ];
    let mut lineas = Vec::new();
    for (k, d) in atajos {
        lineas.push(Line::from(vec![
            Span::styled(
                format!("  {k:<16}"),
                Style::default().fg(p.acento).add_modifier(Modifier::BOLD),
            ),
            Span::styled(d, Style::default().fg(p.texto)),
        ]));
    }
    f.render_widget(Paragraph::new(lineas), zonas[0]);
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[1],
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "  Pulsa Esc o Enter para cerrar",
            Style::default().fg(p.tenue),
        )),
        zonas[2],
    );
}

fn centrar_rect(area: Rect, w: u16, h: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w.min(area.width), h.min(area.height))
}

fn recortar(s: &str, max_w: usize) -> String {
    if max_w == 0 {
        return String::new();
    }
    if s.width() <= max_w {
        return s.to_string();
    }
    let mut out = String::new();
    let mut w = 0;
    let lim = max_w.saturating_sub(1);
    for ch in s.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if w + cw > lim {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push('…');
    out
}
