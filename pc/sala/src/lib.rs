//! A sala: foto, disco girando, braço, capa, prateleira, abajur, chuva e letra na parede.
use base::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme { pub id: &'static str, pub title: &'static str, pub swatch: [u32; 2] }
pub const THEMES: &[Theme] = &[
    Theme { id: "auto", title: "Automático", swatch: [0xf3dfb8, 0x4a2c1a] },
    Theme { id: "capa", title: "Do álbum", swatch: [0xd8d4cc, 0x55555c] },
    Theme { id: "manha", title: "Manhã", swatch: [0xfff3da, 0xd9b98a] },
    Theme { id: "noite", title: "Noite", swatch: [0xffb060, 0x3a2015] },
    Theme { id: "chuva", title: "Chuva", swatch: [0x9fb6c4, 0x263640] },
    Theme { id: "entardecer", title: "Entardecer", swatch: [0xff9a4d, 0xb0486e] },
    Theme { id: "neon", title: "Neon", swatch: [0xff4fc0, 0x5a3fd6] },
    Theme { id: "floresta", title: "Floresta", swatch: [0xffc070, 0x3f7a52] },
];

/// Tudo que a sala precisa saber neste quadro.
pub struct View<'a> {
    pub now: &'a Playback,
    /// Já reduzida; `None` mostra a capa de reserva.
    pub cover: Option<Pixels>,
    /// Na ordem da prateleira, do mais recente (à direita) para o mais antigo.
    pub shelf: &'a [(Item, Option<Pixels>)],
    pub theme: &'a str,
    /// Vazio: sem letra na parede.
    pub verses: &'a [Verse],
}

/// O que a pessoa fez na sala neste quadro.
#[derive(Clone, Debug, PartialEq)]
pub enum Act { None, /// Clicou num disco da prateleira.
    Shelf(usize), /// Clicou num verso: ir para este instante.
    Seek(u64), /// Clicou no título, artista ou álbum da capa.
    Title, Artist, Album }

#[derive(Default)]
pub struct Room;
impl Room {
    /// Ocupa a `ui` inteira. Pede o próximo quadro sozinha, só quando algo se mexe.
    pub fn show(&mut self, _ui: &mut egui::Ui, _v: &View) -> Act { Act::None }
}
