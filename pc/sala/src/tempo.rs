//! Tudo que anda com o relógio: disco, braço, respiração da luz.
use crate::braco::{Arm, END, REST, START};
use std::{collections::VecDeque, f32::consts::TAU};

/// Relógio de quadros: tempo real, mas sem o tremido da hora em que cada quadro começa.
#[derive(Default)]
pub struct Clock { real: f64, shown: f64, beat: f64, odd: u8 }
impl Clock {
    /// Segundos a andar neste quadro. Depois de uma pausa sem quadros, recomeça devagar.
    pub fn beat(&self) -> f64 { self.beat }
    pub fn tick(&mut self, now: f64) -> f32 {
        let dt = now - self.real; self.real = now;
        if !(0. ..0.2).contains(&dt) { self.shown = now; self.beat = 0.; return 1. / 120. }
        self.odd = if (dt - self.beat).abs() > self.beat * 0.35 { self.odd + 1 } else { 0 }; // a cadência mudou de verdade, ou foi um quadro solto?
        if self.beat == 0. || self.odd > 1 { self.beat = dt; self.odd = 0 } else if self.odd == 0 { self.beat += (dt - self.beat) * 0.1 }
        let late = now - (self.shown + self.beat); let step = (self.beat + if late.abs() > 0.05 { late } else { late * 0.08 }).max(0.);
        self.shown += step; step as f32
    }
}

/// Com só o disco girando, monitor rápido (120, 144, 240 Hz) não precisa de todos os quadros: um a cada dois ou mais já
/// passa de 60 por segundo, e o consumo cai na mesma medida.
#[derive(Default)]
pub struct Pace { period: f64, full: u32, last: f64, due: f64 }
impl Pace {
    /// Quanto esperar até o próximo quadro; `None`: já. `all`: algo além do disco se mexe.
    pub fn wait(&mut self, now: f64, beat: f64, all: bool) -> Option<f64> {
        let steady = now - self.last < 0.1; self.last = now;
        let n = if self.period > 0. { (1. / self.period / 58.).floor() } else { 0. };
        if !all && self.full >= 30 && n >= 2. {
            self.due = if steady && self.due > now - self.period { self.due + n * self.period } else { now + n * self.period };
            return Some((self.due - now).max(0.001)) // a hora marcada não acumula o atraso do relógio do sistema
        }
        // no ritmo do monitor: aproveita para medi-lo
        if self.due > 0. || !steady { (self.full, self.due) = (0, 0.) }
        self.full += 1; if self.full >= 30 { self.period = beat }
        None
    }
}

pub const TURN: f32 = 2.4; // segundos por volta
/// O prato: acelera, gira e freia.
#[derive(Default)]
pub struct Platter { pub rate: f32, pub angle: f32 }
impl Platter {
    pub fn step(&mut self, dt: f32, on: bool) {
        let goal = if on { 1. } else { 0. };
        if self.rate != goal {
            self.rate += (goal - self.rate) * (1. - (-dt / if on { 0.38 } else { 0.55 }).exp());
            if (goal - self.rate).abs() < 0.012 { self.rate = goal }
        }
        self.angle = (self.angle + self.rate * dt / TURN * TAU) % TAU;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Move { Lift, Rest, Land, Lower }
/// Onde o braço está e o que falta fazer.
#[derive(Default)]
pub struct Swing { pub angle: f32, pub height: f32, moves: VecDeque<(Move, f32)>, went: f32, from: Option<(f32, f32)>, to: f32 }
/// Raio da agulha para esta posição da faixa.
pub fn groove(playing: bool, pos: f64, len: f64) -> f32 {
    if !playing { REST } else if len <= 0. { START } else { START - (START - END) * (pos / len).clamp(0., 1.) as f32 }
}
impl Swing {
    pub fn at(angle: f32) -> Self { Self { angle, ..Default::default() } }
    pub fn busy(&self) -> bool { !self.moves.is_empty() }
    /// Levanta, passa pelo descanso se trocou de música, pousa no ponto certo.
    pub fn go(&mut self, via_rest: bool) {
        self.moves.clear(); self.from = None; self.moves.push_back((Move::Lift, 0.32));
        if via_rest { self.moves.push_back((Move::Rest, 0.8)) }
        self.moves.extend([(Move::Land, 1.25), (Move::Lower, 0.42)]);
    }
    /// `aim(s)`: ângulo do sulco daqui a `s` segundos.
    pub fn step(&mut self, dt: f32, arm: &Arm, aim: impl Fn(f64) -> f32) {
        let Some(&(m, secs)) = self.moves.front() else { self.angle = aim(0.); return };
        let (a, h) = *self.from.get_or_insert_with(|| {
            self.went = 0.; self.to = match m { Move::Rest => arm.angle(REST), Move::Land => aim(1.7), _ => 0. }; (self.angle, self.height)
        });
        self.went += dt; let p = (self.went / secs).min(1.); let e = if p < 0.5 { 4. * p * p * p } else { 1. - (2. - 2. * p).powi(3) / 2. };
        match m { Move::Lift => self.height = h + (1. - h) * e, Move::Lower => self.height = h * (1. - e), _ => self.angle = a + (self.to - a) * e }
        if p >= 1. { self.moves.pop_front(); self.from = None }
    }
}

pub fn smooth(t: f32) -> f32 { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) }
/// Curva de chegada suave: bezier (0.25, 0.8, 0.3, 1).
pub fn settle(x: f32) -> f32 {
    let x = x.clamp(0., 1.); let f = |a: f32, b: f32, t: f32| 3. * a * t * (1. - t) * (1. - t) + 3. * b * t * t * (1. - t) + t * t * t;
    let (mut lo, mut hi) = (0., 1.); for _ in 0..14 { let m = (lo + hi) / 2.; if f(0.25, 0.3, m) < x { lo = m } else { hi = m } }
    f(0.8, 1., (lo + hi) / 2.)
}
/// Brilho do abajur, em segundos de sala viva.
pub fn breath(t: f32) -> f32 {
    let p = t.rem_euclid(7.) / 7.; let leg = |a: f32, b: f32, x: f32, y: f32| x + (y - x) * smooth((p - a) / (b - a));
    if p < 0.38 { leg(0., 0.38, 0.55, 1.) } else if p < 0.62 { leg(0.38, 0.62, 1., 0.8) } else { leg(0.62, 1., 0.8, 0.55) }
}
/// Vai de 0 a 1 em `secs` e volta.
pub fn sway(t: f32, secs: f32) -> f32 { let p = (t / secs).rem_euclid(2.); smooth(if p > 1. { 2. - p } else { p }) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::LARGA;
    #[test]
    fn disco_da_uma_volta_a_cada_2s4_em_qualquer_cadencia() {
        for hz in [30., 60., 144.] {
            let mut p = Platter { rate: 1., angle: 0. }; let mut turned = 0.;
            for _ in 0..(hz * 24.) as usize { let a = p.angle; p.step(1. / hz, true); turned += (p.angle - a).rem_euclid(TAU) }
            assert!((turned / TAU - 10.).abs() < 0.02, "{hz}: {}", turned / TAU);
        }
    }
    #[test]
    fn disco_acelera_e_para() {
        let mut p = Platter::default(); for _ in 0..30 { p.step(1. / 60., true) } assert!(p.rate > 0.6 && p.rate < 1.);
        for _ in 0..120 { p.step(1. / 60., true) } assert_eq!(p.rate, 1.);
        for _ in 0..180 { p.step(1. / 60., false) } assert_eq!(p.rate, 0.);
    }
    #[test]
    fn relogio_alisa_o_tremido_sem_atrasar() {
        let (mut c, mut sum, mut worst) = (Clock::default(), 0f64, 0f64); c.tick(100.);
        for i in 1..=600 {
            let jitter = if i == 600 { 0. } else { ((i * 7919) % 13) as f64 / 13. * 0.006 - 0.003 };
            let d = c.tick(100. + i as f64 / 60. + jitter) as f64; sum += d; if i > 60 { worst = worst.max((d - 1. / 60.).abs()) }
        }
        assert!((sum - 10.).abs() < 0.02, "{sum}"); assert!(worst < 0.0015, "{worst}");
        assert!(c.tick(500.) < 0.02); // voltou de uma pausa: não dá um salto
    }
    /// Simula um monitor: devolve quadros por segundo com o disco girando.
    fn paced(hz: f64) -> f64 {
        let (mut p, mut c, mut t, mut n) = (Pace::default(), Clock::default(), 10., 0); c.tick(t); let mut turned = 0.;
        while t < 20. {
            let wait = p.wait(t, c.beat(), t < 12.).unwrap_or(0.); let next = (((t + wait) * hz + 1e-6).floor() + 1.) / hz;
            t = if wait > 0. { t + wait } else { next }; let d = c.tick(t); if t > 12. { n += 1; turned += d as f64 }
        }
        assert!((turned - 8.).abs() < 0.05, "{hz}: {turned}"); n as f64 / 8.
    }
    #[test]
    fn monitor_rapido_nao_gasta_todos_os_quadros() {
        for (hz, want) in [(60., 60.), (75., 75.), (120., 60.), (144., 72.), (165., 82.5), (240., 60.)] { let got = paced(hz); assert!((got - want).abs() < 2., "{hz}: {got}") }
    }
    #[test]
    fn braco_levanta_pousa_e_segue_a_musica() {
        let arm = Arm::new(&LARGA); let mut s = Swing::at(arm.angle(REST)); s.go(true); let (mut t, mut top) = (0f64, 0f32);
        while s.busy() { s.step(1. / 60., &arm, |a| arm.angle(groove(true, t + a, 200.))); t += 1. / 60.; top = top.max(s.height); assert!(t < 5.) }
        assert!(top > 0.99 && s.height == 0. && (2.7..3.).contains(&t));
        assert!(arm.travel(s.angle - arm.angle(groove(true, t, 200.))) < 1.5); // pousa onde a música está
        s.step(0.016, &arm, |a| arm.angle(groove(true, 200. + a, 200.))); assert!((s.angle - arm.angle(END)).abs() < 1e-5);
        assert_eq!(groove(false, 50., 200.), REST); assert_eq!(groove(true, 50., 0.), START);
    }
    #[test]
    fn curvas_comecam_e_terminam_no_lugar() {
        assert!(settle(0.).abs() < 1e-3 && (settle(1.) - 1.).abs() < 1e-3 && settle(0.3) > 0.5);
        assert!((breath(0.) - breath(6.9999)).abs() < 1e-2 && (sway(0., 11.) - sway(22., 11.)).abs() < 1e-4 && (sway(11., 11.) - 1.).abs() < 1e-4);
    }
}
