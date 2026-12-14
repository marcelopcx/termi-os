use crate::tipos::{
    Ecosistema, EstadoDev, EstadoGit, EstadoMusica, EstadoNotas, EstadoVpn, InfoSistema,
    VentanaTmux,
};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

pub fn buscar_binario(nombre: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let dirs = [
        format!("{home}/.local/bin"),
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        "/usr/bin".into(),
    ];
    for d in dirs {
        let p = PathBuf::from(d).join(nombre);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn tamano_binario(nombre: &str) -> Option<String> {
    let ruta = buscar_binario(nombre)?;
    let bytes = fs::metadata(ruta).ok()?.len();
    if bytes < 1024 * 1024 {
        Some(format!("{} KB", bytes / 1024))
    } else {
        Some(format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)))
    }
}

pub fn info_sistema(es_demo: bool) -> InfoSistema {
    if es_demo {
        return InfoSistema {
            host: "macbook-pro".into(),
            hora: "23:30".into(),
            en_tmux: true,
            ventanas_tmux: vec![
                "termi-music".into(),
                "termi-chat".into(),
                "termi-api".into(),
            ],
            disco_libre: "148 GB libres".into(),
        };
    }

    let host = Command::new("hostname")
        .arg("-s")
        .stdin(Stdio::null())
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "terminal".into());

    let hora = Command::new("date")
        .arg("+%H:%M")
        .stdin(Stdio::null())
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "--:--".into());

    let en_tmux = std::env::var("TMUX").map(|s| !s.is_empty()).unwrap_or(false);
    let ventanas_tmux = if en_tmux {
        Command::new("tmux")
            .args(["list-windows", "-F", "#{window_name}"])
            .stdin(Stdio::null())
            .output()
            .ok()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let disco_libre = Command::new("df")
        .args(["-h", "/"])
        .stdin(Stdio::null())
        .output()
        .ok()
        .and_then(|o| {
            let txt = String::from_utf8_lossy(&o.stdout);
            let linea = txt.lines().nth(1)?;
            let cols: Vec<&str> = linea.split_whitespace().collect();
            cols.get(3).map(|s| format!("{s} libres"))
        })
        .unwrap_or_default();

    InfoSistema {
        host,
        hora,
        en_tmux,
        ventanas_tmux,
        disco_libre,
    }
}

pub fn recoger_ecosistema(es_demo: bool, ids: &[String]) -> Ecosistema {
    if es_demo {
        let mut git_por_id = HashMap::new();
        for (id, hash, dirty) in [
            ("termi-files", "ad2644c", 0usize),
            ("termi-chat", "9c41f0b", 0),
            ("termi-mail", "5e12a94", 0),
            ("termi-music", "7b03d12", 1),
            ("termi-notes", "45d191f", 0),
            ("termi-api", "0a39dec", 0),
            ("termi-db", "a523d89", 2),
            ("termi-vpn", "a4032e0", 0),
        ] {
            git_por_id.insert(
                id.to_string(),
                EstadoGit {
                    rama: "main".into(),
                    commit: hash.into(),
                    cambios: dirty,
                },
            );
        }
        return Ecosistema {
            musica: EstadoMusica {
                activa: true,
                pausada: false,
                titulo: "Daft Punk — Instant Crush".into(),
                socket: None,
            },
            vpn: EstadoVpn {
                activas: vec!["Tailscale (ts)".into()],
                total: 4,
            },
            notas: EstadoNotas {
                total_notas: 18,
                tareas_pendientes: 4,
            },
            dev: EstadoDev {
                proyectos_api: 2,
                conexiones_db: 3,
                scripts_sql: 7,
            },
            git_por_id,
            ventanas_detalle: vec![
                VentanaTmux {
                    indice: "1".into(),
                    nombre: "claude.exe".into(),
                    activa: false,
                    comando: "claude".into(),
                    ruta: "~/Documents/Developer/Personal".into(),
                },
                VentanaTmux {
                    indice: "2".into(),
                    nombre: "agy".into(),
                    activa: true,
                    comando: "agy".into(),
                    ruta: "~/Documents/Developer/Personal".into(),
                },
                VentanaTmux {
                    indice: "3".into(),
                    nombre: "termi-music".into(),
                    activa: false,
                    comando: "termi-music".into(),
                    ruta: "~".into(),
                },
                VentanaTmux {
                    indice: "4".into(),
                    nombre: "termi-chat".into(),
                    activa: false,
                    comando: "termi-chat".into(),
                    ruta: "~".into(),
                },
                VentanaTmux {
                    indice: "5".into(),
                    nombre: "termi-api".into(),
                    activa: false,
                    comando: "termi-api".into(),
                    ruta: "~/Documents/Developer/Endpoints".into(),
                },
                VentanaTmux {
                    indice: "6".into(),
                    nombre: "zsh".into(),
                    activa: false,
                    comando: "zsh".into(),
                    ruta: "~/Documents/Developer/Personal/termi-os".into(),
                },
            ],
            bateria: Some("87%".into()),
            cargado: true,
        };
    }

    let musica = estado_musica();
    let vpn = estado_vpn();
    let notas = estado_notas();
    let dev = estado_dev();
    let ventanas_detalle = ventanas_tmux_detalle();
    let bateria = bateria_mac();

    let mut git_por_id = HashMap::new();
    for id in ids {
        if let Some(g) = estado_git(id) {
            git_por_id.insert(id.clone(), g);
        }
    }

    Ecosistema {
        musica,
        vpn,
        notas,
        dev,
        git_por_id,
        ventanas_detalle,
        bateria,
        cargado: true,
    }
}

pub fn estado_musica() -> EstadoMusica {
    let tmp = std::env::temp_dir();
    let Ok(entries) = fs::read_dir(&tmp) else {
        return EstadoMusica::default();
    };
    let mut socks: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("termi-music-") && n.ends_with(".sock"))
                .unwrap_or(false)
        })
        .collect();
    socks.sort();
    for sock in socks.into_iter().rev() {
        if let Some(est) = consultar_mpv_socket(&sock) {
            return est;
        }
    }
    EstadoMusica::default()
}

fn consultar_mpv_socket(sock: &Path) -> Option<EstadoMusica> {
    let mut stream = UnixStream::connect(sock).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(120)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(120)));

    let titulo = mpv_get_prop(&mut stream, "media-title")
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_default();
    let pausada = mpv_get_prop(&mut stream, "pause")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    Some(EstadoMusica {
        activa: true,
        pausada,
        titulo: if titulo.is_empty() {
            "Sin pista activa".into()
        } else {
            titulo
        },
        socket: Some(sock.to_path_buf()),
    })
}

fn mpv_get_prop(stream: &mut UnixStream, prop: &str) -> Option<Value> {
    let req = format!("{{\"command\":[\"get_property\",\"{prop}\"],\"request_id\":77}}\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut linea = String::new();
    for _ in 0..8 {
        linea.clear();
        if reader.read_line(&mut linea).ok()? == 0 {
            break;
        }
        if let Ok(v) = serde_json::from_str::<Value>(&linea) {
            if v.get("request_id").and_then(|r| r.as_i64()) == Some(77) {
                return v.get("data").cloned();
            }
        }
    }
    None
}

pub fn alternar_pausa_musica(sock: &Path) -> EstadoMusica {
    if let Ok(mut stream) = UnixStream::connect(sock) {
        let _ = stream.set_write_timeout(Some(Duration::from_millis(120)));
        let _ = stream.write_all(b"{\"command\":[\"cycle\",\"pause\"]}\n");
    }
    std::thread::sleep(Duration::from_millis(40));
    consultar_mpv_socket(sock).unwrap_or_else(estado_musica)
}

fn estado_vpn() -> EstadoVpn {
    let Some(bin) = buscar_binario("termi-vpn") else {
        return EstadoVpn::default();
    };
    let Ok(out) = Command::new(bin)
        .arg("status")
        .stdin(Stdio::null())
        .output()
    else {
        return EstadoVpn::default();
    };
    let txt = String::from_utf8_lossy(&out.stdout);
    let mut activas = Vec::new();
    let mut total = 0;
    for linea in txt.lines() {
        let l = linea.trim();
        if l.starts_with('●') || l.starts_with('○') {
            total += 1;
            if l.starts_with('●') {
                let resto = l.trim_start_matches('●').trim();
                let nombre = resto
                    .split("  ")
                    .next()
                    .unwrap_or(resto)
                    .trim()
                    .to_string();
                if !nombre.is_empty() {
                    activas.push(nombre);
                }
            }
        }
    }
    EstadoVpn { activas, total }
}

fn estado_notas() -> EstadoNotas {
    let home = std::env::var("HOME").unwrap_or_default();
    let dir = PathBuf::from(home).join("Notes");
    let mut est = EstadoNotas::default();
    contar_notas_rec(&dir, &mut est, 0);
    est
}

fn contar_notas_rec(dir: &Path, est: &mut EstadoNotas, depth: usize) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        let nom = ent.file_name().to_string_lossy().to_string();
        if nom.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            contar_notas_rec(&p, est, depth + 1);
        } else if p.extension().and_then(|e| e.to_str()) == Some("md") {
            est.total_notas += 1;
            if let Ok(txt) = fs::read_to_string(&p) {
                for l in txt.lines() {
                    let t = l.trim_start();
                    if t.starts_with("- [ ]") || t.starts_with("* [ ]") {
                        est.tareas_pendientes += 1;
                    }
                }
            }
        }
    }
}

fn estado_dev() -> EstadoDev {
    let home = std::env::var("HOME").unwrap_or_default();

    // Proyectos API
    let mut proyectos_api = 0;
    let candidatos_api = [
        PathBuf::from("/Users/Shared/Developer/Endpoints"),
        PathBuf::from(&home).join("Documents/Developer/Endpoints"),
        PathBuf::from(&home).join("apis"),
    ];
    for c in candidatos_api {
        if let Ok(rd) = fs::read_dir(&c) {
            proyectos_api = rd
                .flatten()
                .filter(|e| {
                    let nom = e.file_name().to_string_lossy().to_string();
                    !nom.starts_with('.') && e.path().is_dir()
                })
                .count();
            break;
        }
    }

    // Conexiones DB
    let mut conexiones_db = 0;
    let db_cfg = PathBuf::from(&home).join(".config/termi-db/config.json");
    if let Ok(txt) = fs::read_to_string(db_cfg) {
        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
            if let Some(arr) = v.get("conexiones").and_then(|a| a.as_array()) {
                conexiones_db = arr.len();
            }
        }
    }

    // Scripts SQL
    let mut scripts_sql = 0;
    let sql_dir = PathBuf::from(&home).join("sql");
    contar_sql_rec(&sql_dir, &mut scripts_sql, 0);

    EstadoDev {
        proyectos_api,
        conexiones_db,
        scripts_sql,
    }
}

fn contar_sql_rec(dir: &Path, total: &mut usize, depth: usize) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        let nom = ent.file_name().to_string_lossy().to_string();
        if nom.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            contar_sql_rec(&p, total, depth + 1);
        } else if p.extension().and_then(|e| e.to_str()) == Some("sql") {
            *total += 1;
        }
    }
}

fn estado_git(id: &str) -> Option<EstadoGit> {
    let ruta = directorio_dev_local(id)
        .or_else(|| {
            let m = directorio_gestionado(id);
            if m.join("Cargo.toml").exists() {
                Some(m)
            } else {
                None
            }
        })?;

    let status_out = Command::new("git")
        .args(["-C", &ruta.to_string_lossy(), "status", "--porcelain", "-b"])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !status_out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&status_out.stdout);
    let mut lineas = txt.lines();
    let primera = lineas.next().unwrap_or("");
    let rama = primera
        .trim_start_matches("## ")
        .split("...")
        .next()
        .unwrap_or("main")
        .trim()
        .to_string();
    let cambios = lineas.filter(|l| !l.trim().is_empty()).count();

    let commit = Command::new("git")
        .args(["-C", &ruta.to_string_lossy(), "rev-parse", "--short", "HEAD"])
        .stdin(Stdio::null())
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "sin commit".into());

    Some(EstadoGit {
        rama,
        commit,
        cambios,
    })
}

pub fn ventanas_tmux_detalle() -> Vec<VentanaTmux> {
    if std::env::var("TMUX").map(|s| s.is_empty()).unwrap_or(true) {
        return Vec::new();
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let Ok(out) = Command::new("tmux")
        .args([
            "list-windows",
            "-F",
            "#{window_index}|#{window_name}|#{window_active}|#{pane_current_command}|#{pane_current_path}",
        ])
        .stdin(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(5, '|').collect();
            if p.len() < 5 {
                return None;
            }
            let ruta = if !home.is_empty() && p[4].starts_with(&home) {
                p[4].replacen(&home, "~", 1)
            } else {
                p[4].to_string()
            };
            Some(VentanaTmux {
                indice: p[0].to_string(),
                nombre: p[1].to_string(),
                activa: p[2] == "1",
                comando: p[3].to_string(),
                ruta,
            })
        })
        .collect()
}

fn bateria_mac() -> Option<String> {
    let out = Command::new("pmset")
        .args(["-g", "batt"])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    for l in txt.lines() {
        if let Some(pos) = l.find('%') {
            let antes = &l[..pos];
            let digits: String = antes
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if !digits.is_empty() {
                let cargando = l.contains("charging;") && !l.contains("discharging");
                return Some(if cargando {
                    format!("{digits}%+")
                } else {
                    format!("{digits}%")
                });
            }
        }
    }
    None
}

fn directorio_dev_local(id: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let candidatos = [
        PathBuf::from(format!("/Users/Shared/Developer/Personal/{id}")),
        PathBuf::from(&home).join(format!("Documents/Developer/Personal/{id}")),
    ];
    candidatos
        .into_iter()
        .find(|p| p.join("Cargo.toml").exists())
}

fn directorio_gestionado(id: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join(".local/share/termi-os/src")
        .join(id)
}

pub fn instalar_o_actualizar_app(
    id: &str,
    binario: &str,
    repo: &str,
    actualizar_git: bool,
) -> Result<(String, Option<String>), String> {
    if repo.is_empty() {
        return Err("Esta herramienta no tiene repositorio Git configurado".into());
    }

    let (ruta_repo, es_gestionado) = if let Some(dev) = directorio_dev_local(id) {
        (dev, false)
    } else {
        (directorio_gestionado(id), true)
    };

    if !ruta_repo.join("Cargo.toml").exists() {
        if let Some(parent) = ruta_repo.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let url = if repo.starts_with("http://") || repo.starts_with("https://") {
            repo.to_string()
        } else {
            format!("https://{repo}.git")
        };
        let out = Command::new("git")
            .args([
                "clone",
                "--depth",
                "1",
                &url,
                &ruta_repo.to_string_lossy(),
            ])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Falta `git`: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let msg = err.lines().last().unwrap_or("falló git clone").trim();
            return Err(format!("git clone falló: {msg}"));
        }
    } else if es_gestionado && actualizar_git {
        let _ = Command::new("git")
            .args(["-C", &ruta_repo.to_string_lossy(), "pull", "--ff-only"])
            .stdin(Stdio::null())
            .output();
    }

    // Si la app tiene puente Go (como termi-chat), compilarlo e instalarlo también
    let bridge_dir = ruta_repo.join("bridge");
    if bridge_dir.join("go.mod").exists() {
        let out_go = Command::new("go")
            .args(["build", "-o", "../termi-chat-bridge", "."])
            .env("CGO_ENABLED", "1")
            .current_dir(&bridge_dir)
            .stdin(Stdio::null())
            .output()
            .map_err(|_| {
                "Falta `go` (necesario para compilar el puente WhatsApp/Telegram de termi-chat)"
                    .to_string()
            })?;
        if !out_go.status.success() {
            let err = String::from_utf8_lossy(&out_go.stderr);
            let msg = err.lines().last().unwrap_or("falló go build").trim();
            return Err(format!("Error compilando puente Go: {msg}"));
        }
        let bridge_src = ruta_repo.join("termi-chat-bridge");
        if bridge_src.exists() {
            let home = std::env::var("HOME").unwrap_or_default();
            let dest_dir = PathBuf::from(&home).join(".local/bin");
            let _ = fs::create_dir_all(&dest_dir);
            let bridge_dst = dest_dir.join("termi-chat-bridge");
            if bridge_dst.exists() {
                let _ = fs::remove_file(&bridge_dst);
            }
            fs::copy(&bridge_src, &bridge_dst)
                .map_err(|e| format!("Error instalando termi-chat-bridge: {e}"))?;
        }
    }

    compilar_e_instalar_app(&ruta_repo, binario)
}

pub fn desinstalar_app(binario: &str) -> Result<String, String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let dest_dir = PathBuf::from(home).join(".local/bin");
    let ruta = dest_dir.join(binario);
    if !ruta.exists() {
        return Err(format!("{binario} no está instalado en ~/.local/bin"));
    }
    fs::remove_file(&ruta).map_err(|e| format!("No se pudo eliminar {binario}: {e}"))?;
    if binario == "termi-chat" {
        let bridge = dest_dir.join("termi-chat-bridge");
        if bridge.exists() {
            let _ = fs::remove_file(&bridge);
        }
    }
    Ok(format!("{binario} desinstalado ✔"))
}

pub fn compilar_e_instalar_app(ruta_repo: &Path, binario: &str) -> Result<(String, Option<String>), String> {
    let out = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(ruta_repo)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo lanzar cargo (¿tienes Rust instalado?): {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let primera = err
            .lines()
            .find(|l| l.contains("error"))
            .unwrap_or("falló cargo build --release");
        return Err(primera.trim().to_string());
    }

    let origen = ruta_repo.join("target/release").join(binario);
    if !origen.exists() {
        return Err(format!("No se generó target/release/{binario}"));
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let dest_dir = PathBuf::from(home).join(".local/bin");
    let _ = fs::create_dir_all(&dest_dir);
    let destino = dest_dir.join(binario);
    if destino.exists() {
        let _ = fs::remove_file(&destino);
    }
    fs::copy(&origen, &destino).map_err(|e| format!("Error al instalar en ~/.local/bin: {e}"))?;

    let tam = tamano_binario(binario);
    Ok((format!("{binario} instalado ✔"), tam))
}

pub fn abrir_o_enfocar_tmux(ventana: &str, comando: &str) {
    let existe = Command::new("tmux")
        .args(["list-windows", "-F", "#{window_name}"])
        .stdin(Stdio::null())
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.trim() == ventana)
        })
        .unwrap_or(false);

    if existe {
        let _ = Command::new("tmux")
            .args(["select-window", "-t", ventana])
            .status();
    } else {
        let _ = Command::new("tmux")
            .args(["new-window", "-n", ventana, "zsh", "-ic", comando])
            .status();
    }
}

pub fn enfocar_ventana_tmux(indice: &str) {
    let _ = Command::new("tmux")
        .args(["select-window", "-t", &format!(":{indice}")])
        .status();
}

pub fn cerrar_ventana_tmux(indice: &str) -> bool {
    Command::new("tmux")
        .args(["kill-window", "-t", &format!(":{indice}")])
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
