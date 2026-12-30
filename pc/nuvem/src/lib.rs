//! Internet e disco: letra, capas, conta do Spotify, recentes e preferências. Nada aqui bloqueia a janela:
//! cada leitura devolve o que já tem e avisa por `Notify` quando chegar o resto.
use base::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Login { #[default] Off, /// Esperando a pessoa autorizar no navegador.
    Waiting, On, Failed(String) }

pub struct Cloud;
impl Cloud {
    pub fn start(_notify: Notify) -> Self { Self }
    /// Vazio e `Ready`: não existe letra sincronizada.
    pub fn lyrics(&self, _t: &Track) -> Load<Vec<Verse>> { Load::Loading }
    /// Capa reduzida para caber em `max` pixels. `None`: ainda não chegou, ou falhou.
    pub fn cover(&self, _art: &Art, _max: u32) -> Option<Pixels> { None }

    /// Chamar a cada troca de estado; guarda os últimos álbuns.
    pub fn note(&self, _p: &Playback) {}
    /// Do mais recente para o mais antigo, um por álbum.
    pub fn recents(&self) -> Vec<Item> { vec![] }

    /// Endereço que a pessoa cola no app dela no painel do Spotify.
    pub fn redirect(&self) -> &'static str { "http://127.0.0.1:8989/login" }
    pub fn login(&self) -> Login { Login::Off }
    /// Abre o navegador para autorizar. Client ID com 32 letras e números.
    pub fn connect(&self, _client_id: &str) {}
    pub fn disconnect(&self) {}
    pub fn queue(&self) -> Load<Vec<Item>> { Load::Loading }
    pub fn playlists(&self) -> Load<Vec<Item>> { Load::Loading }
    /// Músicas de uma playlist ou álbum.
    pub fn tracks(&self, _uri: &str) -> Load<Vec<Item>> { Load::Loading }
    pub fn search(&self, _q: &str) -> Load<Vec<Item>> { Load::Loading }
    /// Toca a faixa e segue pela lista dela. `context` vazio: só a faixa.
    pub fn play(&self, _uri: &str, _context: &str) {}
    /// Vai até a música `n` (0 é a próxima) da fila lida por último.
    pub fn play_from_queue(&self, _n: usize) {}
    pub fn enqueue(&self, _uri: &str) {}
    /// A fila mudou lá fora (trocou de música).
    pub fn refresh_queue(&self) {}

    /// Preferências, gravadas sozinhas.
    pub fn pref(&self, _key: &str) -> Option<String> { None }
    pub fn set_pref(&self, _key: &str, _value: &str) {}
}
