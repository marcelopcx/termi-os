use crate::tipos::{config_dir, AppEntrada, ColorCategoria, Tema};
use serde::{Deserialize, Serialize};
use std::fs;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigApp {
    pub tema: Tema,
    #[serde(default = "default_true")]
    pub modo_reducido: bool,
    #[serde(default)]
    pub personalizadas: Vec<AppEntrada>,
}

impl Default for ConfigApp {
    fn default() -> Self {
        Self {
            tema: Tema::OsDark,
            modo_reducido: true,
            personalizadas: Vec::new(),
        }
    }
}

impl ConfigApp {
    pub fn cargar() -> Self {
        let ruta = config_dir().join("config.json");
        if let Ok(txt) = fs::read_to_string(&ruta) {
            if let Ok(cfg) = serde_json::from_str::<ConfigApp>(&txt) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn guardar(&self) {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let ruta = dir.join("config.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(ruta, json);
        }
    }
}

pub fn suite_termi() -> Vec<AppEntrada> {
    vec![
        AppEntrada {
            id: "termi-files".into(),
            nombre: "Termi-Files".into(),
            categoria: "ARCHIVOS".into(),
            icono: "▤".into(),
            color: ColorCategoria::Azul,
            binario: "termi-files".into(),
            comando: "archivos".into(),
            alias_texto: ".  /  archivos".into(),
            descripcion: "Gestor de archivos de 3 paneles y doble panel (F4) con vista previa de código, imágenes y video HD en terminal, estado Git y cd automático.".into(),
            repo: "github.com/marcelopcx/termi-files".into(),
            atajos: vec![
                ("Enter / →".into(), "Entrar en carpeta, editar o ver imagen/video HD".into()),
                ("g  |  q / Q".into(), "Dejar terminal aquí (cd) | Salir aquí / sin cd".into()),
                ("F4 / Tab".into(), "Activar doble panel / Cambiar panel activo".into()),
                ("Espacio / y x p".into(), "Selección múltiple / Copiar, cortar y pegar".into()),
                ("n / r / d".into(), "Nuevo archivo-carpeta / Renombrar / Papelera".into()),
                ("^Y / ^K".into(), "Copiar archivo real al portapapeles / Copiar ruta".into()),
                ("/  |  ^F  |  t".into(), "Filtrar / Búsqueda recursiva / Subshell aquí".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-chat".into(),
            nombre: "Termi-Chat".into(),
            categoria: "CHAT".into(),
            icono: "◉".into(),
            color: ColorCategoria::Verde,
            binario: "termi-chat".into(),
            comando: "ws".into(),
            alias_texto: "ws  /  termi-chat".into(),
            descripcion: "Cliente nativo de WhatsApp y Telegram para la terminal con audioburbujas, fotos y video HD inline, citas, selección múltiple y modo lectura manual.".into(),
            repo: "github.com/marcelopcx/termi-chat".into(),
            atajos: vec![
                ("Tab / ↑↓".into(), "Alternar barra lateral y chat / Seleccionar mensajes".into()),
                ("Enter".into(), "Abrir imagen o video HD / Responder mensaje citado".into()),
                ("r / R".into(), "Marcar chat actual / todos como leídos".into()),
                ("F3 / p".into(), "Gestor de cuentas (WhatsApp + Telegram) / Filtrar".into()),
                ("a / c".into(), "Ver archivados / Copiar mensaje o media".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-mail".into(),
            nombre: "Termi-Mail".into(),
            categoria: "CORREO".into(),
            icono: "◆".into(),
            color: ColorCategoria::Cian,
            binario: "termi-mail".into(),
            comando: "mail".into(),
            alias_texto: "mail  /  termi-mail".into(),
            descripcion: "Cliente de correo multi-cuenta IMAP/SMTP que respeta fielmente el HTML, tablas, imágenes inline, enlaces numerados y adjuntos.".into(),
            repo: "github.com/marcelopcx/termi-mail".into(),
            atajos: vec![
                ("Tab / ↑↓".into(), "Alternar cuentas, bandeja y lector de correo".into()),
                ("c / r / a / f".into(), "Redactar / Responder / Responder a todos / Reenviar".into()),
                ("s / d / u".into(), "Destacar ★ / Archivar-borrar / Marcar no leído".into()),
                ("g / o / /".into(), "Abrir enlaces / Adjuntos / Buscar correos".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-music".into(),
            nombre: "Termi-Music".into(),
            categoria: "MÚSICA".into(),
            icono: "♫".into(),
            color: ColorCategoria::Morado,
            binario: "termi-music".into(),
            comando: "termi-music".into(),
            alias_texto: "music  /  termi-music".into(),
            descripcion: "Reproductor de música y karaoke de texto grande para la terminal con YouTube Music, playlists, biblioteca offline e importación desde Apple Music.".into(),
            repo: "github.com/marcelopcx/termi-music".into(),
            atajos: vec![
                ("Espacio / ←→".into(), "Pausar-reproducir / Adelantar o retroceder".into()),
                ("n / p / + -".into(), "Siguiente / Anterior / Subir o bajar volumen".into()),
                ("k / /".into(), "Modo karaoke sincronizado / Buscar en YouTube Music".into()),
                ("d / l".into(), "Descargar offline / Cambiar entre listas y biblioteca".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-notes".into(),
            nombre: "Termi-Notes".into(),
            categoria: "NOTAS".into(),
            icono: "❖".into(),
            color: ColorCategoria::Amarillo,
            binario: "termi-notes".into(),
            comando: "notas".into(),
            alias_texto: "notas  /  termi-notes".into(),
            descripcion: "Gestor de notas Markdown en ~/Notes con cuadernos, #etiquetas, checklists interactivas al vuelo, nota diaria, editor integrado y Modo Zen.".into(),
            repo: "github.com/marcelopcx/termi-notes".into(),
            atajos: vec![
                ("n / N / t".into(), "Nueva nota / Nuevo cuaderno / Nota diaria (Diario/)".into()),
                ("i / e / ^S".into(), "Editor integrado / Abrir en $EDITOR / Guardar".into()),
                ("Espacio / Clic ☐".into(), "Marcar o desmarcar tareas en vivo".into()),
                ("p / m / r / d".into(), "Fijar ★ / Mover cuaderno / Renombrar / Papelera".into()),
                ("z / / / ^Y".into(), "Modo Zen / Buscar / Copiar nota al portapapeles".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-api".into(),
            nombre: "Termi-API".into(),
            categoria: "APIS".into(),
            icono: "◇".into(),
            color: ColorCategoria::Naranja,
            binario: "termi-api".into(),
            comando: "api".into(),
            alias_texto: "api  /  termi-api".into(),
            descripcion: "Cliente de APIs REST estilo Postman con separación por proyectos, OpenCollection (.yml), entornos {{variables}}, Body JSON e importación cURL/Postman.".into(),
            repo: "github.com/marcelopcx/termi-api".into(),
            atajos: vec![
                ("s / F5 / ^Enter".into(), "Enviar la petición HTTP actual".into()),
                ("P  |  [ / ]".into(), "Selector y creación de Proyectos / Alternar rápido".into()),
                ("e".into(), "Entornos y edición de {{variables}} en vivo".into()),
                ("m / u / 1-7".into(), "Método / Editar URL / Pestañas Petición y Respuesta".into()),
                ("i / ^B / ^K / I".into(), "Body JSON / Formatear / Copiar cURL / Importar cURL".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-db".into(),
            nombre: "Termi-DB".into(),
            categoria: "SQL".into(),
            icono: "▣".into(),
            color: ColorCategoria::Cian,
            binario: "termi-db".into(),
            comando: "db".into(),
            alias_texto: "db  /  termi-db".into(),
            descripcion: "Cliente SQL estilo DBeaver (SQLite, PostgreSQL y MySQL con TLS), explorador de tablas y scripts .sql, grid ordenable, exportación CSV/JSON y modo solo lectura.".into(),
            repo: "github.com/marcelopcx/termi-db".into(),
            atajos: vec![
                ("F5 / ^Enter".into(), "Ejecutar la consulta SQL actual".into()),
                ("S  |  ^S".into(), "Alternar Tablas / Scripts .sql | Guardar script .sql".into()),
                ("F3 / ^R".into(), "Gestor de conexiones / Alternar SOLO LECTURA-ESCRITURA".into()),
                ("1-4 / Enter".into(), "Datos, Estructura, DDL, Historial / Ver celda".into()),
                ("o / x / ^Y".into(), "Ordenar columna / Exportar CSV-JSON / Copiar fila JSON".into()),
            ],
            personalizada: false,
        },
        AppEntrada {
            id: "termi-vpn".into(),
            nombre: "Termi-VPN".into(),
            categoria: "VPN".into(),
            icono: "◈".into(),
            color: ColorCategoria::Verde,
            binario: "termi-vpn".into(),
            comando: "vpn".into(),
            alias_texto: "vpn  /  termi-vpn".into(),
            descripcion: "Gestor de conexiones VPN para Tailscale, WireGuard, OpenVPN / AWS Client VPN y túneles macOS sin interfaces gráficas, con IP pública y peers en vivo.".into(),
            repo: "github.com/marcelopcx/termi-vpn".into(),
            atajos: vec![
                ("Enter / Espacio".into(), "Conectar o desconectar la VPN seleccionada".into()),
                ("n / d / D".into(), "Añadir VPN / Quitar / Desconectar TODAS a la vez".into()),
                ("x / p / y".into(), "Exit Node Tailscale / IP pública / Copiar IP".into()),
                ("vpn ts|wg|aws".into(), "Atajo CLI directo para alternar desde cualquier shell".into()),
            ],
            personalizada: false,
        },
    ]
}
