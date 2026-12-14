use crate::estado::{suite_termi, ConfigApp};
use crate::sistema::{
    alternar_pausa_musica, buscar_binario, cerrar_ventana_tmux, desinstalar_app, info_sistema,
    instalar_o_actualizar_app, recoger_ecosistema, tamano_binario, ventanas_tmux_detalle,
};
use crate::tipos::{
    AccionSalida, AppEntrada, ColorCategoria, Ecosistema, EventoBg, InfoSistema, Modo, PestanaIzq,
    VentanaTmux,
};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub struct App {
    pub config: ConfigApp,
    pub es_demo: bool,
    pub reducido: bool,
    pub cambiar_vista: bool,
    pub salir: bool,
    pub accion_salida: AccionSalida,

    pub entradas: Vec<AppEntrada>,
    pub instaladas: HashMap<String, Option<String>>,
    pub sistema: InfoSistema,
    pub ecosistema: Ecosistema,
    pub telemetria_pedida: bool,

    pub pestana: PestanaIzq,
    pub sel: usize,
    pub sel_ventana: usize,
    pub busqueda: String,
    pub modo: Modo,

    // Compilación en vivo (tecla `u`)
    pub compilando_id: Option<String>,
    pub ultimo_build: Option<(String, bool, String)>, // (id, ok, msg)

    // Canal de eventos background
    tx_bg: Sender<EventoBg>,
    rx_bg: Receiver<EventoBg>,

    // Modal nueva app personalizada
    pub form_nombre: String,
    pub form_categoria: String,
    pub form_comando: String,
    pub form_desc: String,
    pub form_campo: usize,

    // Hitboxes ratón
    pub area_lista: Rect,
    pub hits_apps: Vec<(Rect, usize)>,
    pub hits_ventanas: Vec<(Rect, usize)>,
    pub hit_abrir: Rect,
    pub hit_tmux: Rect,
    pub hit_compilar: Rect,
    pub hit_vista: Rect,
    pub hit_tab_suite: Rect,
    pub hit_tab_tmux: Rect,
    pub hit_card_musica: Rect,
    pub hit_card_vpn: Rect,
    pub hit_card_notas: Rect,
    pub hit_card_dev: Rect,

    pub toast: Option<(String, Instant)>,
}

impl App {
    pub fn nuevo(es_demo: bool, forzar_reducido: Option<bool>) -> Self {
        let config = ConfigApp::cargar();
        let reducido = forzar_reducido.unwrap_or(config.modo_reducido);
        let mut entradas = suite_termi();
        if !es_demo {
            entradas.extend(config.personalizadas.clone());
        }

        let mut instaladas = HashMap::new();
        for e in &entradas {
            let tam = if es_demo {
                Some(tamano_demo(&e.id).to_string())
            } else {
                tamano_binario(&e.binario)
                    .or_else(|| buscar_binario(&e.binario).map(|_| "CLI".into()))
            };
            instaladas.insert(e.id.clone(), tam);
        }

        let sistema = info_sistema(es_demo);
        let (tx_bg, rx_bg) = mpsc::channel();

        let mut app = Self {
            config,
            es_demo,
            reducido,
            cambiar_vista: false,
            salir: false,
            accion_salida: AccionSalida::Ninguna,
            entradas,
            instaladas,
            sistema,
            ecosistema: Ecosistema::default(),
            telemetria_pedida: false,
            pestana: PestanaIzq::Suite,
            sel: 0,
            sel_ventana: 0,
            busqueda: String::new(),
            modo: Modo::Normal,
            compilando_id: None,
            ultimo_build: None,
            tx_bg,
            rx_bg,
            form_nombre: String::new(),
            form_categoria: "UTIL".into(),
            form_comando: String::new(),
            form_desc: String::new(),
            form_campo: 0,
            area_lista: Rect::default(),
            hits_apps: Vec::new(),
            hits_ventanas: Vec::new(),
            hit_abrir: Rect::default(),
            hit_tmux: Rect::default(),
            hit_compilar: Rect::default(),
            hit_vista: Rect::default(),
            hit_tab_suite: Rect::default(),
            hit_tab_tmux: Rect::default(),
            hit_card_musica: Rect::default(),
            hit_card_vpn: Rect::default(),
            hit_card_notas: Rect::default(),
            hit_card_dev: Rect::default(),
            toast: None,
        };

        // Si arranca en vista completa, lanza la telemetría en segundo plano de inmediato
        if !app.reducido {
            app.solicitar_telemetria();
        }
        app
    }

    pub fn solicitar_telemetria(&mut self) {
        self.telemetria_pedida = true;
        if self.es_demo {
            let ids: Vec<String> = self.entradas.iter().map(|e| e.id.clone()).collect();
            self.ecosistema = recoger_ecosistema(true, &ids);
            return;
        }
        let tx = self.tx_bg.clone();
        let ids: Vec<String> = self.entradas.iter().map(|e| e.id.clone()).collect();
        thread::spawn(move || {
            let eco = recoger_ecosistema(false, &ids);
            let _ = tx.send(EventoBg::EcosistemaListo(eco));
        });
    }

    pub fn alternar_vista(&mut self) {
        self.reducido = !self.reducido;
        self.config.modo_reducido = self.reducido;
        if !self.es_demo {
            self.config.guardar();
        }
        self.modo = Modo::Normal;
        if !self.reducido && !self.telemetria_pedida {
            self.solicitar_telemetria();
        }
        self.cambiar_vista = true;
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn tick_update(&mut self) {
        while let Ok(ev) = self.rx_bg.try_recv() {
            match ev {
                EventoBg::EcosistemaListo(eco) => {
                    if !self.es_demo {
                        self.sistema.ventanas_tmux = eco
                            .ventanas_detalle
                            .iter()
                            .map(|w| w.nombre.clone())
                            .collect();
                    }
                    self.ecosistema = eco;
                    if self.sel_ventana >= self.ecosistema.ventanas_detalle.len()
                        && !self.ecosistema.ventanas_detalle.is_empty()
                    {
                        self.sel_ventana = self.ecosistema.ventanas_detalle.len() - 1;
                    }
                }
                EventoBg::MusicaActualizada(mus) => {
                    self.ecosistema.musica = mus;
                }
                EventoBg::ProgresoBuild(msg) => {
                    self.toast(msg);
                }
                EventoBg::CompilacionTerminada {
                    id,
                    ok,
                    mensaje,
                    tamano,
                } => {
                    if self.compilando_id.as_deref() == Some(id.as_str()) {
                        self.compilando_id = None;
                    }
                    if ok {
                        if let Some(t) = tamano {
                            self.instaladas.insert(id.clone(), Some(t));
                        }
                    }
                    self.ultimo_build = Some((id, ok, mensaje.clone()));
                    self.toast(mensaje);
                }
                EventoBg::LoteTerminado { resumen } => {
                    self.compilando_id = None;
                    self.toast(resumen);
                    self.solicitar_telemetria();
                }
            }
        }
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            }
        }
    }

    pub fn filtradas(&self) -> Vec<(usize, &AppEntrada)> {
        let q = self.busqueda.trim().to_lowercase();
        self.entradas
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                q.is_empty()
                    || e.nombre.to_lowercase().contains(&q)
                    || e.categoria.to_lowercase().contains(&q)
                    || e.alias_texto.to_lowercase().contains(&q)
                    || e.descripcion.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn seleccionada(&self) -> Option<&AppEntrada> {
        let vis = self.filtradas();
        vis.get(self.sel).map(|(_, e)| *e)
    }

    pub fn ventana_seleccionada(&self) -> Option<&VentanaTmux> {
        self.ecosistema.ventanas_detalle.get(self.sel_ventana)
    }

    pub fn esta_instalada(&self, id: &str) -> bool {
        self.instaladas.get(id).and_then(|o| o.as_ref()).is_some()
    }

    pub fn abierta_en_tmux(&self, e: &AppEntrada) -> bool {
        self.sistema
            .ventanas_tmux
            .iter()
            .any(|w| w == &e.id || w == &e.binario)
    }

    pub fn total_instaladas(&self) -> usize {
        self.entradas
            .iter()
            .filter(|e| self.esta_instalada(&e.id))
            .count()
    }

    pub fn lanzar_actual(&mut self, en_tmux: bool) {
        let Some(app) = self.seleccionada().cloned() else {
            return;
        };
        self.lanzar_app(app, en_tmux);
    }

    pub fn lanzar_por_id(&mut self, id: &str) {
        if let Some(app) = self.entradas.iter().find(|e| e.id == id).cloned() {
            self.lanzar_app(app, false);
        }
    }

    fn lanzar_app(&mut self, app: AppEntrada, en_tmux: bool) {
        if self.es_demo {
            self.toast(if en_tmux {
                format!("Abriría {} en ventana tmux '{}'", app.nombre, app.id)
            } else {
                format!("Lanzaría `{}`", app.comando)
            });
            return;
        }
        if !self.esta_instalada(&app.id) && !app.repo.is_empty() {
            if self.reducido {
                self.accion_salida = AccionSalida::Ejecutar(format!("termi-os install {}", app.id));
                self.salir = true;
            } else {
                self.instalar_o_actualizar_actual();
            }
            return;
        }
        if en_tmux && self.sistema.en_tmux {
            self.accion_salida = AccionSalida::AbrirEnTmux {
                ventana: app.id,
                comando: app.comando,
            };
            self.salir = true;
        } else {
            self.accion_salida = AccionSalida::Ejecutar(app.comando);
            self.salir = true;
        }
    }

    pub fn enfocar_ventana_actual(&mut self) {
        let Some(v) = self.ventana_seleccionada().cloned() else {
            return;
        };
        if self.es_demo {
            self.toast(format!("Saltaría a ventana tmux #{}:{}", v.indice, v.nombre));
            return;
        }
        self.accion_salida = AccionSalida::EnfocarVentanaTmux(v.indice);
        self.salir = true;
    }

    pub fn cerrar_ventana_actual(&mut self) {
        let Some(v) = self.ventana_seleccionada().cloned() else {
            return;
        };
        if v.activa {
            self.toast("No puedes cerrar la ventana activa desde aquí");
            return;
        }
        if self.es_demo {
            self.ecosistema
                .ventanas_detalle
                .retain(|w| w.indice != v.indice);
            if self.sel_ventana >= self.ecosistema.ventanas_detalle.len()
                && !self.ecosistema.ventanas_detalle.is_empty()
            {
                self.sel_ventana = self.ecosistema.ventanas_detalle.len() - 1;
            }
            self.toast(format!("Ventana #{}:{} cerrada (demo)", v.indice, v.nombre));
            return;
        }
        if cerrar_ventana_tmux(&v.indice) {
            self.ecosistema.ventanas_detalle = ventanas_tmux_detalle();
            self.sistema.ventanas_tmux = self
                .ecosistema
                .ventanas_detalle
                .iter()
                .map(|w| w.nombre.clone())
                .collect();
            if self.sel_ventana >= self.ecosistema.ventanas_detalle.len()
                && !self.ecosistema.ventanas_detalle.is_empty()
            {
                self.sel_ventana = self.ecosistema.ventanas_detalle.len() - 1;
            }
            self.toast(format!("Ventana #{}:{} cerrada ✔", v.indice, v.nombre));
        } else {
            self.toast(format!("No se pudo cerrar #{}:{}", v.indice, v.nombre));
        }
    }

    pub fn alternar_musica(&mut self) {
        if !self.ecosistema.musica.activa {
            self.lanzar_por_id("termi-music");
            return;
        }
        if self.es_demo {
            self.ecosistema.musica.pausada = !self.ecosistema.musica.pausada;
            self.toast(if self.ecosistema.musica.pausada {
                "Música en pausa (demo)"
            } else {
                "Música reanudada (demo)"
            });
            return;
        }
        if let Some(sock) = self.ecosistema.musica.socket.clone() {
            let tx = self.tx_bg.clone();
            self.toast("Alternando pausa en termi-music...");
            thread::spawn(move || {
                let est = alternar_pausa_musica(&sock);
                let _ = tx.send(EventoBg::MusicaActualizada(est));
            });
        }
    }

    pub fn instalar_o_actualizar_actual(&mut self) {
        if self.compilando_id.is_some() {
            self.toast("Ya hay una instalación o compilación en curso...");
            return;
        }
        let Some(app) = self.seleccionada().cloned() else {
            return;
        };
        if app.repo.is_empty() {
            self.toast("Esta herramienta personalizada no tiene repo Git");
            return;
        }
        let instalada = self.esta_instalada(&app.id);
        if self.es_demo {
            let msg = format!(
                "{} {} ✔ (demo)",
                app.binario,
                if instalada { "actualizado" } else { "instalado" }
            );
            self.ultimo_build = Some((app.id.clone(), true, msg.clone()));
            self.toast(msg);
            return;
        }
        self.compilando_id = Some(app.id.clone());
        self.toast(format!(
            "{} {}...",
            if instalada { "Actualizando" } else { "Instalando" },
            app.binario
        ));
        let tx = self.tx_bg.clone();
        let id = app.id;
        let bin = app.binario;
        let repo = app.repo;
        thread::spawn(move || match instalar_o_actualizar_app(&id, &bin, &repo, true) {
            Ok((mensaje, tamano)) => {
                let _ = tx.send(EventoBg::CompilacionTerminada {
                    id,
                    ok: true,
                    mensaje,
                    tamano,
                });
            }
            Err(err) => {
                let _ = tx.send(EventoBg::CompilacionTerminada {
                    id,
                    ok: false,
                    mensaje: format!("Error en {bin}: {err}"),
                    tamano: None,
                });
            }
        });
    }

    pub fn instalar_faltantes(&mut self) {
        if self.compilando_id.is_some() {
            self.toast("Ya hay una instalación en curso...");
            return;
        }
        let faltantes: Vec<AppEntrada> = self
            .entradas
            .iter()
            .filter(|e| !e.repo.is_empty() && !self.esta_instalada(&e.id))
            .cloned()
            .collect();
        if faltantes.is_empty() {
            self.toast("Toda la familia termi-* ya está instalada ✔");
            return;
        }
        if self.es_demo {
            self.toast(format!("Instalaría {} apps faltantes (demo)", faltantes.len()));
            return;
        }
        self.compilando_id = Some("__lote__".into());
        let total = faltantes.len();
        self.toast(format!("Instalando {total} componentes de termi-*..."));
        let tx = self.tx_bg.clone();
        thread::spawn(move || {
            let mut ok_n = 0usize;
            for (idx, app) in faltantes.into_iter().enumerate() {
                let _ = tx.send(EventoBg::ProgresoBuild(format!(
                    "Instalando ({}/{total}): {}...",
                    idx + 1,
                    app.binario
                )));
                match instalar_o_actualizar_app(&app.id, &app.binario, &app.repo, true) {
                    Ok((mensaje, tamano)) => {
                        ok_n += 1;
                        let _ = tx.send(EventoBg::CompilacionTerminada {
                            id: app.id,
                            ok: true,
                            mensaje,
                            tamano,
                        });
                    }
                    Err(err) => {
                        let _ = tx.send(EventoBg::CompilacionTerminada {
                            id: app.id,
                            ok: false,
                            mensaje: format!("Error en {}: {err}", app.binario),
                            tamano: None,
                        });
                    }
                }
            }
            let _ = tx.send(EventoBg::LoteTerminado {
                resumen: format!("Instalación completada: {ok_n}/{total} listas ✔"),
            });
        });
    }

    pub fn desinstalar_actual(&mut self) {
        let Some(app) = self.seleccionada().cloned() else {
            return;
        };
        if !self.esta_instalada(&app.id) {
            self.toast(format!("{} no está instalado", app.binario));
            return;
        }
        if self.es_demo {
            self.toast(format!("Desinstalaría {} (demo)", app.binario));
            return;
        }
        match desinstalar_app(&app.binario) {
            Ok(msg) => {
                self.instaladas.insert(app.id.clone(), None);
                self.ultimo_build = Some((app.id, true, msg.clone()));
                self.toast(msg);
            }
            Err(err) => self.toast(err),
        }
    }

    pub fn manejar_tecla(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.salir = true;
            return;
        }
        if self.reducido {
            self.tecla_reducido(key);
            return;
        }
        match self.modo {
            Modo::Normal => self.tecla_normal(key),
            Modo::Buscar => self.tecla_buscar(key),
            Modo::ModalNueva => self.tecla_modal_nueva(key),
            Modo::Ayuda => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') | KeyCode::Char('q')
                ) {
                    self.modo = Modo::Normal;
                }
            }
        }
    }

    fn tecla_reducido(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Esc => {
                if !self.busqueda.is_empty() {
                    self.busqueda.clear();
                    self.sel = 0;
                } else {
                    self.salir = true;
                }
            }
            KeyCode::Tab => self.alternar_vista(),
            KeyCode::F(2) => {
                self.config.tema = self.config.tema.siguiente();
                if !self.es_demo {
                    self.config.guardar();
                }
                self.toast(format!("Tema: {}", self.config.tema.nombre()));
            }
            KeyCode::Enter => self.lanzar_actual(false),
            KeyCode::Char('t') if ctrl => {
                if self.sistema.en_tmux {
                    self.lanzar_actual(true);
                } else {
                    self.toast("No estás dentro de una sesión tmux");
                }
            }
            KeyCode::Down => {
                let len = self.filtradas().len();
                if len > 0 {
                    self.sel = (self.sel + 1).min(len - 1);
                }
            }
            KeyCode::Up => {
                self.sel = self.sel.saturating_sub(1);
            }
            KeyCode::Char('n') | KeyCode::Char('j') if ctrl => {
                let len = self.filtradas().len();
                if len > 0 {
                    self.sel = (self.sel + 1).min(len - 1);
                }
            }
            KeyCode::Char('p') | KeyCode::Char('k') if ctrl => {
                self.sel = self.sel.saturating_sub(1);
            }
            KeyCode::Char('u') if ctrl => {
                self.busqueda.clear();
                self.sel = 0;
            }
            KeyCode::Backspace => {
                self.busqueda.pop();
                self.sel = 0;
            }
            KeyCode::Char(c)
                if !ctrl && !alt && ('1'..='9').contains(&c) && self.busqueda.is_empty() =>
            {
                let idx = (c as usize) - ('1' as usize);
                if idx < self.filtradas().len() {
                    self.sel = idx;
                    self.lanzar_actual(false);
                }
            }
            KeyCode::Char(c) if !ctrl && !alt => {
                self.busqueda.push(c);
                self.sel = 0;
            }
            _ => {}
        }
    }

    fn tecla_normal(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.salir = true,
            KeyCode::Tab => self.alternar_vista(),
            KeyCode::Char('?') => self.modo = Modo::Ayuda,
            KeyCode::F(2) => {
                self.config.tema = self.config.tema.siguiente();
                if !self.es_demo {
                    self.config.guardar();
                }
                self.toast(format!("Tema: {}", self.config.tema.nombre()));
            }
            KeyCode::Char('w') => {
                self.pestana = match self.pestana {
                    PestanaIzq::Suite => PestanaIzq::VentanasTmux,
                    PestanaIzq::VentanasTmux => PestanaIzq::Suite,
                };
            }
            KeyCode::Char('r') => {
                self.sistema = info_sistema(self.es_demo);
                self.solicitar_telemetria();
                self.toast("Estado del ecosistema actualizado");
            }
            KeyCode::Char(' ') => {
                self.alternar_musica();
            }
            KeyCode::Char('i') | KeyCode::Char('u') => {
                if self.pestana == PestanaIzq::Suite {
                    self.instalar_o_actualizar_actual();
                }
            }
            KeyCode::Char('I') => {
                if self.pestana == PestanaIzq::Suite {
                    self.instalar_faltantes();
                }
            }
            KeyCode::Char('X') => {
                if self.pestana == PestanaIzq::Suite {
                    self.desinstalar_actual();
                }
            }
            KeyCode::Char('x') => {
                if self.pestana == PestanaIzq::VentanasTmux {
                    self.cerrar_ventana_actual();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => match self.pestana {
                PestanaIzq::Suite => {
                    let len = self.filtradas().len();
                    if len > 0 {
                        self.sel = (self.sel + 1).min(len - 1);
                    }
                }
                PestanaIzq::VentanasTmux => {
                    let len = self.ecosistema.ventanas_detalle.len();
                    if len > 0 {
                        self.sel_ventana = (self.sel_ventana + 1).min(len - 1);
                    }
                }
            },
            KeyCode::Up | KeyCode::Char('k') => match self.pestana {
                PestanaIzq::Suite => self.sel = self.sel.saturating_sub(1),
                PestanaIzq::VentanasTmux => self.sel_ventana = self.sel_ventana.saturating_sub(1),
            },
            KeyCode::Enter => match self.pestana {
                PestanaIzq::Suite => self.lanzar_actual(false),
                PestanaIzq::VentanasTmux => self.enfocar_ventana_actual(),
            },
            KeyCode::Char('t') => {
                if self.pestana == PestanaIzq::VentanasTmux {
                    self.enfocar_ventana_actual();
                } else if self.sistema.en_tmux {
                    self.lanzar_actual(true);
                } else {
                    self.toast("No estás dentro de una sesión tmux");
                }
            }
            KeyCode::Char('/') => {
                self.pestana = PestanaIzq::Suite;
                self.modo = Modo::Buscar;
            }
            KeyCode::Char('n') => {
                self.form_nombre.clear();
                self.form_categoria = "UTIL".into();
                self.form_comando.clear();
                self.form_desc.clear();
                self.form_campo = 0;
                self.modo = Modo::ModalNueva;
            }
            KeyCode::Char('d') => {
                if self.pestana != PestanaIzq::Suite {
                    return;
                }
                if let Some(app) = self.seleccionada().cloned() {
                    if !app.personalizada {
                        self.toast("Las apps base de la suite termi-* no se borran");
                        return;
                    }
                    self.config.personalizadas.retain(|x| x.id != app.id);
                    if !self.es_demo {
                        self.config.guardar();
                    }
                    self.entradas.retain(|x| x.id != app.id);
                    let len = self.filtradas().len();
                    if self.sel >= len && len > 0 {
                        self.sel = len - 1;
                    }
                    self.toast(format!("Quitada: {}", app.nombre));
                }
            }
            KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                let idx = (c as usize) - ('1' as usize);
                match self.pestana {
                    PestanaIzq::Suite => {
                        if idx < self.filtradas().len() {
                            self.sel = idx;
                            self.lanzar_actual(false);
                        }
                    }
                    PestanaIzq::VentanasTmux => {
                        if idx < self.ecosistema.ventanas_detalle.len() {
                            self.sel_ventana = idx;
                            self.enfocar_ventana_actual();
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn tecla_buscar(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.busqueda.clear();
                self.sel = 0;
                self.modo = Modo::Normal;
            }
            KeyCode::Enter => {
                self.modo = Modo::Normal;
                if !self.filtradas().is_empty() {
                    self.lanzar_actual(false);
                }
            }
            KeyCode::Down => {
                let len = self.filtradas().len();
                if len > 0 {
                    self.sel = (self.sel + 1).min(len - 1);
                }
            }
            KeyCode::Up => {
                self.sel = self.sel.saturating_sub(1);
            }
            KeyCode::Backspace => {
                self.busqueda.pop();
                self.sel = 0;
            }
            KeyCode::Char(c) => {
                self.busqueda.push(c);
                self.sel = 0;
            }
            _ => {}
        }
    }

    fn tecla_modal_nueva(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Tab | KeyCode::Down => {
                self.form_campo = (self.form_campo + 1) % 4;
            }
            KeyCode::Up => {
                self.form_campo = if self.form_campo == 0 {
                    3
                } else {
                    self.form_campo - 1
                };
            }
            KeyCode::Enter => {
                let nom = self.form_nombre.trim().to_string();
                let cmd = self.form_comando.trim().to_string();
                if !nom.is_empty() && !cmd.is_empty() {
                    let bin = cmd.split_whitespace().next().unwrap_or(&cmd).to_string();
                    let id = format!(
                        "custom_{}",
                        nom.to_lowercase()
                            .chars()
                            .filter(|c| c.is_alphanumeric())
                            .collect::<String>()
                    );
                    let nueva = AppEntrada {
                        id: id.clone(),
                        nombre: nom.clone(),
                        categoria: self.form_categoria.trim().to_uppercase(),
                        icono: "▸".into(),
                        color: ColorCategoria::Morado,
                        binario: bin.clone(),
                        comando: cmd.clone(),
                        alias_texto: cmd,
                        descripcion: if self.form_desc.trim().is_empty() {
                            "Herramienta personalizada añadida a Termi-OS".into()
                        } else {
                            self.form_desc.trim().to_string()
                        },
                        repo: String::new(),
                        atajos: Vec::new(),
                        personalizada: true,
                    };
                    let tam = tamano_binario(&bin)
                        .or_else(|| buscar_binario(&bin).map(|_| "CLI".into()));
                    self.instaladas.insert(id, tam);
                    self.config.personalizadas.push(nueva.clone());
                    if !self.es_demo {
                        self.config.guardar();
                    }
                    self.entradas.push(nueva);
                    self.sel = self.filtradas().len().saturating_sub(1);
                    self.toast(format!("'{nom}' añadida a Termi-OS ✔"));
                }
                self.modo = Modo::Normal;
            }
            KeyCode::Backspace => match self.form_campo {
                0 => {
                    self.form_nombre.pop();
                }
                1 => {
                    self.form_categoria.pop();
                }
                2 => {
                    self.form_comando.pop();
                }
                3 => {
                    self.form_desc.pop();
                }
                _ => {}
            },
            KeyCode::Char(c) => match self.form_campo {
                0 => self.form_nombre.push(c),
                1 => self.form_categoria.push(c),
                2 => self.form_comando.push(c),
                3 => self.form_desc.push(c),
                _ => {}
            },
            _ => {}
        }
    }

    pub fn manejar_raton(&mut self, ev: MouseEvent) {
        if self.modo != Modo::Normal {
            return;
        }
        let (x, y) = (ev.column, ev.row);
        match ev.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if contiene(self.hit_vista, x, y) {
                    self.alternar_vista();
                    return;
                }
                if !self.reducido {
                    if contiene(self.hit_tab_suite, x, y) {
                        self.pestana = PestanaIzq::Suite;
                        return;
                    }
                    if contiene(self.hit_tab_tmux, x, y) {
                        self.pestana = PestanaIzq::VentanasTmux;
                        return;
                    }
                    if contiene(self.hit_card_musica, x, y) {
                        self.alternar_musica();
                        return;
                    }
                    if contiene(self.hit_card_vpn, x, y) {
                        self.lanzar_por_id("termi-vpn");
                        return;
                    }
                    if contiene(self.hit_card_notas, x, y) {
                        self.lanzar_por_id("termi-notes");
                        return;
                    }
                    if contiene(self.hit_card_dev, x, y) {
                        self.lanzar_por_id("termi-api");
                        return;
                    }
                    if contiene(self.hit_abrir, x, y) {
                        match self.pestana {
                            PestanaIzq::Suite => self.lanzar_actual(false),
                            PestanaIzq::VentanasTmux => self.enfocar_ventana_actual(),
                        }
                        return;
                    }
                    if contiene(self.hit_tmux, x, y) && self.sistema.en_tmux {
                        self.lanzar_actual(true);
                        return;
                    }
                    if contiene(self.hit_compilar, x, y) && self.pestana == PestanaIzq::Suite {
                        self.instalar_o_actualizar_actual();
                        return;
                    }
                    if self.pestana == PestanaIzq::VentanasTmux {
                        for (r, idx) in self.hits_ventanas.clone() {
                            if contiene(r, x, y) {
                                if self.sel_ventana == idx {
                                    self.enfocar_ventana_actual();
                                } else {
                                    self.sel_ventana = idx;
                                }
                                return;
                            }
                        }
                    }
                }
                for (r, idx) in self.hits_apps.clone() {
                    if contiene(r, x, y) {
                        if self.sel == idx {
                            self.lanzar_actual(false);
                        } else {
                            self.sel = idx;
                        }
                        return;
                    }
                }
            }
            MouseEventKind::ScrollDown => match self.pestana {
                PestanaIzq::Suite => {
                    let len = self.filtradas().len();
                    if len > 0 {
                        self.sel = (self.sel + 1).min(len - 1);
                    }
                }
                PestanaIzq::VentanasTmux => {
                    let len = self.ecosistema.ventanas_detalle.len();
                    if len > 0 {
                        self.sel_ventana = (self.sel_ventana + 1).min(len - 1);
                    }
                }
            },
            MouseEventKind::ScrollUp => match self.pestana {
                PestanaIzq::Suite => self.sel = self.sel.saturating_sub(1),
                PestanaIzq::VentanasTmux => self.sel_ventana = self.sel_ventana.saturating_sub(1),
            },
            _ => {}
        }
    }
}

fn contiene(r: Rect, x: u16, y: u16) -> bool {
    r.width > 0 && r.height > 0 && x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

fn tamano_demo(id: &str) -> &'static str {
    match id {
        "termi-files" => "946 KB",
        "termi-chat" => "1.1 MB",
        "termi-mail" => "7.2 MB",
        "termi-music" => "1.3 MB",
        "termi-notes" => "865 KB",
        "termi-api" => "2.6 MB",
        "termi-db" => "4.8 MB",
        "termi-vpn" => "849 KB",
        _ => "1.0 MB",
    }
}
