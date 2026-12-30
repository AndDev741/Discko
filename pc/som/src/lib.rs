//! De onde vem a música: Windows (SMTC) e Linux (MPRIS), mais o Spotifast nos dois.
use base::*;

/// Um app de música aberto agora.
#[derive(Clone, Debug, PartialEq)]
pub struct Source { pub id: String, pub name: String }

pub struct Players;
impl Players {
    /// Começa a ouvir em segundo plano. `DISCKO_FAKE=1`: player de mentira, não toca em nada do computador.
    pub fn start(_notify: Notify) -> Self { Self }
    pub fn now(&self) -> Playback { Playback::default() }
    /// Volta na hora; o estado novo aparece logo em `now`.
    pub fn send(&self, _c: Command) {}
    pub fn sources(&self) -> Vec<Source> { vec![] }
    /// `None`: automático (quem estiver tocando).
    pub fn choose(&self, _id: Option<String>) {}
}
