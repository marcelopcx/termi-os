use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tema {
    OsDark,
    CatppuccinMocha,
    TokyoNight,
    GruvboxDark,
    Nord,
}

impl Tema {
    pub fn siguiente(self) -> Self {
        match self {
            Self::OsDark => Self::CatppuccinMocha,
            Self::CatppuccinMocha => Self::TokyoNight,
            Self::TokyoNight => Self::GruvboxDark,
            Self::GruvboxDark => Self::Nord,
            Self::Nord => Self::OsDark,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::OsDark => "OS Dark",
            Self::CatppuccinMocha => "Catppuccin",
            Self::TokyoNight => "Tokyo Night",
            Self::GruvboxDark => "Gruvbox",
            Self::Nord => "Nord",
        }
    }

    pub fn paleta(self) -> Paleta {
        match self {
            Self::OsDark => Paleta {
                canvas: Color::Rgb(15, 19, 26),
                sidebar: Color::Rgb(19, 24, 33),
                panel: Color::Rgb(26, 33, 45),
                sel: Color::Rgb(37, 48, 66),
                borde: Color::Rgb(46, 58, 76),
                borde_activo: Color::Rgb(167, 139, 250),
                texto: Color::Rgb(233, 238, 246),
                tenue: Color::Rgb(136, 150, 171),
                acento: Color::Rgb(167, 139, 250),
                acento_oscuro: Color::Rgb(18, 20, 32),
                azul: Color::Rgb(96, 165, 250),
                exito: Color::Rgb(74, 222, 128),
                aviso: Color::Rgb(251, 191, 36),
                peligro: Color::Rgb(248, 113, 113),
                naranja: Color::Rgb(255, 138, 76),
                cian: Color::Rgb(56, 189, 248),
            },
            Self::CatppuccinMocha => Paleta {
                canvas: Color::Rgb(30, 30, 46),
                sidebar: Color::Rgb(24, 24, 37),
                panel: Color::Rgb(36, 36, 54),
                sel: Color::Rgb(49, 50, 68),
                borde: Color::Rgb(69, 71, 90),
                borde_activo: Color::Rgb(203, 166, 247),
                texto: Color::Rgb(205, 214, 244),
                tenue: Color::Rgb(147, 153, 178),
                acento: Color::Rgb(203, 166, 247),
                acento_oscuro: Color::Rgb(24, 24, 37),
                azul: Color::Rgb(137, 180, 250),
                exito: Color::Rgb(166, 227, 161),
                aviso: Color::Rgb(249, 226, 175),
                peligro: Color::Rgb(243, 139, 168),
                naranja: Color::Rgb(250, 179, 135),
                cian: Color::Rgb(137, 220, 235),
            },
            Self::TokyoNight => Paleta {
                canvas: Color::Rgb(26, 27, 38),
                sidebar: Color::Rgb(22, 22, 30),
                panel: Color::Rgb(36, 40, 59),
                sel: Color::Rgb(49, 56, 86),
                borde: Color::Rgb(65, 72, 104),
                borde_activo: Color::Rgb(187, 154, 247),
                texto: Color::Rgb(192, 202, 245),
                tenue: Color::Rgb(120, 128, 168),
                acento: Color::Rgb(187, 154, 247),
                acento_oscuro: Color::Rgb(22, 22, 30),
                azul: Color::Rgb(122, 162, 247),
                exito: Color::Rgb(158, 206, 106),
                aviso: Color::Rgb(224, 175, 104),
                peligro: Color::Rgb(247, 118, 142),
                naranja: Color::Rgb(255, 158, 100),
                cian: Color::Rgb(125, 207, 255),
            },
            Self::GruvboxDark => Paleta {
                canvas: Color::Rgb(29, 32, 33),
                sidebar: Color::Rgb(40, 40, 40),
                panel: Color::Rgb(50, 48, 47),
                sel: Color::Rgb(69, 64, 61),
                borde: Color::Rgb(80, 73, 69),
                borde_activo: Color::Rgb(211, 134, 155),
                texto: Color::Rgb(235, 219, 178),
                tenue: Color::Rgb(168, 153, 132),
                acento: Color::Rgb(211, 134, 155),
                acento_oscuro: Color::Rgb(29, 32, 33),
                azul: Color::Rgb(131, 165, 152),
                exito: Color::Rgb(184, 187, 38),
                aviso: Color::Rgb(250, 189, 47),
                peligro: Color::Rgb(251, 73, 52),
                naranja: Color::Rgb(254, 128, 25),
                cian: Color::Rgb(142, 192, 124),
            },
            Self::Nord => Paleta {
                canvas: Color::Rgb(46, 52, 64),
                sidebar: Color::Rgb(38, 44, 54),
                panel: Color::Rgb(59, 66, 82),
                sel: Color::Rgb(67, 76, 94),
                borde: Color::Rgb(76, 86, 106),
                borde_activo: Color::Rgb(180, 142, 173),
                texto: Color::Rgb(236, 239, 244),
                tenue: Color::Rgb(148, 160, 180),
                acento: Color::Rgb(180, 142, 173),
                acento_oscuro: Color::Rgb(38, 44, 54),
                azul: Color::Rgb(129, 161, 193),
                exito: Color::Rgb(163, 190, 140),
                aviso: Color::Rgb(235, 203, 139),
                peligro: Color::Rgb(191, 97, 106),
                naranja: Color::Rgb(208, 135, 112),
                cian: Color::Rgb(136, 192, 208),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Paleta {
    pub canvas: Color,
    pub sidebar: Color,
    pub panel: Color,
    pub sel: Color,
    pub borde: Color,
    pub borde_activo: Color,
    pub texto: Color,
    pub tenue: Color,
    pub acento: Color,
    pub acento_oscuro: Color,
    pub azul: Color,
    pub exito: Color,
    pub aviso: Color,
    pub peligro: Color,
    pub naranja: Color,
    pub cian: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorCategoria {
    Azul,
    Verde,
    Amarillo,
    Naranja,
    Cian,
    Morado,
    Rojo,
}

impl ColorCategoria {
    pub fn color(self, p: &Paleta) -> Color {
        match self {
            Self::Azul => p.azul,
            Self::Verde => p.exito,
            Self::Amarillo => p.aviso,
            Self::Naranja => p.naranja,
            Self::Cian => p.cian,
            Self::Morado => p.acento,
            Self::Rojo => p.peligro,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntrada {
    pub id: String,
    pub nombre: String,
    pub categoria: String,
    pub icono: String,
    pub color: ColorCategoria,
    pub binario: String,
    /// Comando que se ejecuta al lanzar (puede ser alias como `archivos`, `db`, `ws`, etc.)
    pub comando: String,
    pub alias_texto: String,
    pub descripcion: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub atajos: Vec<(String, String)>,
    #[serde(default)]
    pub personalizada: bool,
}

#[derive(Debug, Clone)]
pub struct VentanaTmux {
    pub indice: String,
    pub nombre: String,
    pub activa: bool,
    pub comando: String,
    pub ruta: String,
}

#[derive(Debug, Clone, Default)]
pub struct EstadoMusica {
    pub activa: bool,
    pub pausada: bool,
    pub titulo: String,
    pub socket: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct EstadoVpn {
    pub activas: Vec<String>,
    pub total: usize,
}

#[derive(Debug, Clone, Default)]
pub struct EstadoNotas {
    pub total_notas: usize,
    pub tareas_pendientes: usize,
}

#[derive(Debug, Clone, Default)]
pub struct EstadoDev {
    pub proyectos_api: usize,
    pub conexiones_db: usize,
    pub scripts_sql: usize,
}

#[derive(Debug, Clone)]
pub struct EstadoGit {
    pub rama: String,
    pub commit: String,
    pub cambios: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Ecosistema {
    pub musica: EstadoMusica,
    pub vpn: EstadoVpn,
    pub notas: EstadoNotas,
    pub dev: EstadoDev,
    pub git_por_id: HashMap<String, EstadoGit>,
    pub ventanas_detalle: Vec<VentanaTmux>,
    pub bateria: Option<String>,
    pub cargado: bool,
}

#[derive(Debug, Clone)]
pub enum EventoBg {
    EcosistemaListo(Ecosistema),
    MusicaActualizada(EstadoMusica),
    ProgresoBuild(String),
    CompilacionTerminada {
        id: String,
        ok: bool,
        mensaje: String,
        tamano: Option<String>,
    },
    LoteTerminado {
        resumen: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PestanaIzq {
    Suite,
    VentanasTmux,
}

#[derive(Debug, Clone)]
pub struct InfoSistema {
    pub host: String,
    pub hora: String,
    pub en_tmux: bool,
    pub ventanas_tmux: Vec<String>,
    pub disco_libre: String,
}

#[derive(Debug, Clone)]
pub enum AccionSalida {
    Ninguna,
    Ejecutar(String),
    AbrirEnTmux { ventana: String, comando: String },
    EnfocarVentanaTmux(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Normal,
    Buscar,
    ModalNueva,
    Ayuda,
}

pub fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("termi-os")
}
