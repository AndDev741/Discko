//! O braço do toca-discos: geometria 3D projetada na câmera da foto, desenhada direto em malha (nada é assado ao se mexer).
use crate::{camera::Camera, tinta::*};
use egui::{Color32, Mesh, Pos2, Vec2, epaint::Vertex, epaint::WHITE_UV, pos2, vec2};

pub const H: f32 = 0.05;
pub const L: f32 = 1.25;
/// Raios no disco: descanso, começo e fim da faixa.
pub const REST: f32 = 1.15;
pub const START: f32 = 0.95;
pub const END: f32 = 0.45;

pub struct Arm { cam: &'static Camera, p: Pos2, reach: f32, dir: f32 }

impl Arm {
    pub fn new(v: &'static Camera) -> Self {
        let w0 = 1. - v.k2 * H; let dy = v.hole.y - v.cy; let z = (dy * w0 + v.e * H) / (v.b + dy * v.k);
        let p = pos2(((v.hole.x - v.cx) * (w0 - v.k * z) - v.d * z) / v.a, z);
        Self { cam: v, p, reach: p.to_vec2().length(), dir: (-p.y).atan2(-p.x) }
    }
    /// Ângulo que põe a agulha neste raio do disco.
    pub fn angle(&self, r: f32) -> f32 { self.dir - ((self.reach * self.reach + L * L - r * r) / (2. * self.reach * L)).acos() }
    /// Quanto a ponta anda na tela, em pixels da foto, para esta diferença de ângulo.
    pub fn travel(&self, d: f32) -> f32 { d.abs() * self.cam.a * L }

    /// `to`: ponto da foto → da janela; `k`: escala; `soft`: um pixel, em pontos da janela.
    pub fn mesh(&self, angle: f32, raised: f32, to: impl Fn(Pos2) -> Pos2, k: f32, soft: f32, light: (Rgb, f32)) -> Mesh {
        let v = self.cam; let (n, c) = angle.sin_cos(); let lift = raised * 0.075; let t = v.a * 0.031;
        // u: ao longo do braço; v: para o lado de fora do disco
        let at = |u: f32, s: f32, h: f32| v.at(self.p.x + u * c + s * n, self.p.y + u * n - s * c, h + lift * u.max(0.) / L);
        let mut m = Pen { mesh: Mesh::default(), soft };
        let tone = |v: u32| ink(mix(hex(v), light.0, light.1), 1.);
        let line = |m: &mut Pen, pts: &[Pos2], w: f32, color: u32, dy: f32, round: bool| {
            let pts: Vec<Pos2> = pts.iter().map(|p| to(*p + vec2(0., dy))).collect(); m.line(&pts, w * k, tone(color), round);
        };
        // reto, com uma curva suave antes da cápsula
        let path: Vec<(f32, f32)> = (0..=24).map(|i| { let u = i as f32 / 24. * 1.04; let q = ((u - 0.72) / 0.32).max(0.); (u, 0.085 * (u / 0.72).min(1.) - 0.03 * q * q) }).collect();
        // sombra no disco e no tampo
        let drop = |u: f32, s: f32| to(at(u, s, 0.) + vec2(11. + 13. * raised, 5. + 9. * raised + lift * v.e * u / L));
        let mut shadow: Vec<(Pos2, f32)> = path.iter().map(|p| (drop(p.0, p.1), t * 0.95 * k)).collect();
        shadow.push((drop(1.06, 0.045), t * 2. * k)); shadow.push((drop(L, 0.), t * 2. * k));
        m.shadow(&shadow, (7. + 12. * raised) * k / 2., 0.6, light);
        let steel = |m: &mut Pen, pts: &[Pos2], w: f32| for (s, c, dy) in [(1., 0x24211f, 0.), (0.8, 0x8d8780, -0.03), (0.42, 0xc9c2b8, -0.14), (0.13, 0xfff7ea, -0.24)] { line(m, pts, w * s, c, w * dy, true) };
        steel(&mut m, &[at(-0.2, -0.02, H), at(0., 0., H)], t * 0.8);
        // contrapeso
        let cw = [at(-0.27, -0.03, H), at(-0.13, -0.015, H)];
        for (w, c, dy) in [(3.2, 0x141210, 0.), (2.7, 0x35302c, -0.12), (0.9, 0x6d655d, -0.75), (0.22, 0xcfc4b5, -0.95)] { line(&mut m, &cw, t * w, c, t * dy, false) }
        steel(&mut m, &path.iter().map(|p| at(p.0, p.1, H)).collect::<Vec<_>>(), t);
        let hub = [at(-0.045, 0., H), at(0.075, 0.009, H)];
        for (w, c, dy) in [(2.1, 0x171513, 0.), (1.7, 0x4b4540, -0.1), (0.4, 0xa79d92, -0.55)] { line(&mut m, &hub, t * w, c, t * dy, true) }
        // cápsula: caixinha com topo, lateral e agulha
        let (a0, tip, hw) = (path[24], (L + 0.035, -0.012), 0.038); let (dx, dy) = (tip.0 - a0.0, tip.1 - a0.1); let len = dx.hypot(dy); let (nx, ny) = (-dy / len * hw, dx / len * hw);
        let face = |z: f32| [at(a0.0 + nx, a0.1 + ny, z), at(tip.0 + nx, tip.1 + ny, z), at(tip.0 - nx, tip.1 - ny, z), at(a0.0 - nx, a0.1 - ny, z)];
        let (top, low) = (face(H + 0.012), face(H - 0.018));
        line(&mut m, &[at(L, 0., H - 0.01), at(L, 0., 0.002)], t * 0.22, 0xe8dfd0, 0., true);
        let mut sides = [(0, 1), (1, 2), (2, 3), (3, 0)]; sides.sort_by(|a, b| (top[a.0].y + top[a.1].y).total_cmp(&(top[b.0].y + top[b.1].y)));
        for (i, j) in sides { m.fill(&[top[i], top[j], low[j], low[i]].map(&to), tone(if i == 1 { 0x6f5426 } else { 0x4d3a1b })) }
        m.fill(&top.map(&to), tone(0xc49a4c));
        line(&mut m, &[top[0], top[1]], t * 0.12, 0xffe6ae, 0., true); line(&mut m, &[top[3], top[2]], t * 0.1, 0xe9c67c, 0., true);
        line(&mut m, &[at(L - 0.02, hw, H + 0.012), at(L, hw + 0.05, H + 0.03)], t * 0.3, 0xd8cdbd, 0., true);
        m.mesh
    }
}

/// Traços e sombras com borda suave.
struct Pen { mesh: Mesh, soft: f32 }
impl Pen {
    fn dot(&mut self, p: Pos2, c: Color32) -> u32 { self.mesh.vertices.push(Vertex { pos: p, uv: WHITE_UV, color: c }); self.mesh.vertices.len() as u32 - 1 }
    fn line(&mut self, pts: &[Pos2], w: f32, c: Color32, round: bool) {
        let (inner, outer) = ((w - self.soft).max(0.) / 2., (w + self.soft) / 2.); let c = if w < self.soft { c.gamma_multiply(w / self.soft) } else { c };
        self.sweep(&pts.iter().map(|p| (*p, 0.)).collect::<Vec<_>>(), &[(0., c), (inner, c), (outer, Color32::TRANSPARENT)], round);
    }
    /// Sombra borrada de um traço de largura variável.
    fn shadow(&mut self, pts: &[(Pos2, f32)], sigma: f32, alpha: f32, light: (Rgb, f32)) {
        let phi = |x: f32| 1. / (1. + (-1.7 * x).exp()); // aproxima a curva normal acumulada
        let w = pts[0].1; let tone = mix([0.; 3], light.0, light.1);
        let row: Vec<_> = (0..=8).map(|i| {
            let d = i as f32 / 8. * (w / 2. + 2.6 * sigma); let a = if i == 8 { 0. } else { phi((d + w / 2.) / sigma) - phi((d - w / 2.) / sigma) };
            (d, ink(tone, alpha * a))
        }).collect();
        self.sweep(&pts.iter().map(|p| (p.0, (p.1 - w) / 2.)).collect::<Vec<_>>(), &row, true);
    }
    /// Varre um perfil (distância do meio, cor) ao longo do caminho; cada ponto pode alargar o perfil.
    fn sweep(&mut self, pts: &[(Pos2, f32)], row: &[(f32, Color32)], round: bool) {
        let n = pts.len(); let dir = |i: usize| (pts[i + 1].0 - pts[i].0).normalized();
        let side = |i: usize| -> Vec2 {
            if i == 0 { return dir(0).rot90() } if i == n - 1 { return dir(n - 2).rot90() }
            let (a, b) = (dir(i - 1).rot90(), dir(i).rot90()); let m = (a + b).normalized(); m / m.dot(a).max(0.5)
        };
        let r = row.len() as u32;
        for s in [-1., 1.] {
            let mut last = 0;
            for (i, (p, wide)) in pts.iter().enumerate() {
                let v = side(i) * s; let first = self.mesh.vertices.len() as u32;
                for (j, (d, c)) in row.iter().enumerate() { self.dot(*p + v * (d + if j > 0 { *wide } else { 0. }), *c); }
                if i > 0 { self.stitch(last, first, r) }
                last = first;
            }
        }
        for (i, sign) in [(0, -1.), (n - 1, 1.)] {
            let (p, wide) = pts[i]; let out = side(i) * sign; // meia-volta por fora da ponta
            if round {
                const N: usize = 10; let mut last = 0;
                for s in 0..=N {
                    let v = Vec2::angled(out.angle() + s as f32 / N as f32 * std::f32::consts::PI) * out.length(); let first = self.mesh.vertices.len() as u32;
                    for (j, (d, c)) in row.iter().enumerate() { self.dot(p + v * (d + if j > 0 { wide } else { 0. }), *c); }
                    if s > 0 { self.stitch(last, first, r) }
                    last = first;
                }
            }
        }
    }
    fn stitch(&mut self, a: u32, b: u32, r: u32) { for j in 0..r - 1 { self.mesh.add_triangle(a + j, b + j, a + j + 1); self.mesh.add_triangle(b + j, b + j + 1, a + j + 1) } }
    /// Polígono convexo.
    fn fill(&mut self, q: &[Pos2; 4], c: Color32) {
        let area: f32 = (0..4).map(|i| { let (a, b) = (q[i], q[(i + 1) % 4]); a.x * b.y - b.x * a.y }).sum(); let s = area.signum() * self.soft / 2.;
        let out: Vec<Vec2> = (0..4).map(|i| {
            let e = |a: Pos2, b: Pos2| { let d = (b - a).normalized(); vec2(d.y, -d.x) }; let (a, b) = (e(q[(i + 3) % 4], q[i]), e(q[i], q[(i + 1) % 4])); let m = (a + b).normalized(); m / m.dot(a).max(0.4) * s
        }).collect();
        let first = self.mesh.vertices.len() as u32;
        for i in 0..4 { self.dot(q[i] - out[i], c); self.dot(q[i] + out[i], Color32::TRANSPARENT); }
        self.mesh.add_triangle(first, first + 2, first + 4); self.mesh.add_triangle(first, first + 4, first + 6);
        for i in 0..4 { let j = (i + 1) % 4; self.mesh.add_triangle(first + i * 2, first + i * 2 + 1, first + j * 2); self.mesh.add_triangle(first + i * 2 + 1, first + j * 2 + 1, first + j * 2) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{ALTA, LARGA};
    #[test]
    fn agulha_cai_no_raio_pedido_e_o_eixo_no_furo() {
        for cam in [&LARGA, &ALTA] {
            let a = Arm::new(cam);
            assert!((cam.at(a.p.x, a.p.y, H) - cam.hole).length() < 0.5);
            for r in [REST, START, 0.7, END] {
                let t = a.angle(r); let tip = pos2(a.p.x + L * t.cos(), a.p.y + L * t.sin());
                assert!((tip.to_vec2().length() - r).abs() < 1e-3, "{r}");
            }
            // da borda para o centro, sempre no mesmo sentido, e a faixa inteira anda bastante na tela
            assert!((a.angle(REST) - a.angle(START)).signum() == (a.angle(START) - a.angle(END)).signum());
            assert!(a.travel(a.angle(START) - a.angle(END)) > 100.);
        }
    }
    #[test]
    fn malha_do_braco_e_valida() {
        let a = Arm::new(&LARGA); let m = a.mesh(a.angle(0.7), 0.5, |p| p, 1., 1., ([0.; 3], 0.));
        assert!(m.is_valid() && m.vertices.len() < 4000 && m.vertices.iter().all(|v| v.pos.is_finite()));
    }
}
