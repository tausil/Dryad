/// Node positions that settle over time: nodes push apart, edges pull together.
pub struct Layout {
    pub pos: Vec<(f64, f64)>,
    edges: Vec<(usize, usize)>,
    heat: f64,
}

const PUSH: f64 = 14_000.0;
const REST: f64 = 150.0;
const PULL: f64 = 0.06;
const CENTRE: f64 = 0.012;
/// How close a node may come to a line it is not part of.
const CLEAR: f64 = 60.0;

impl Layout {
    pub fn new(nodes: usize, edges: Vec<(usize, usize)>) -> Self {
        // A sunflower spiral: evenly spread, and the same every time.
        let pos = (0..nodes)
            .map(|i| {
                let (r, a) = (60.0 * (i as f64 + 0.5).sqrt(), i as f64 * 2.399_963);
                (r * a.cos(), r * a.sin())
            })
            .collect();
        Self {
            pos,
            edges,
            heat: 1.0,
        }
    }

    /// Advance one frame. Returns false once settled. `held` stays where it is.
    pub fn step(&mut self, held: Option<usize>) -> bool {
        if self.heat < 0.01 {
            return false;
        }
        let mut force: Vec<(f64, f64)> = self
            .pos
            .iter()
            .map(|p| (-p.0 * CENTRE, -p.1 * CENTRE))
            .collect();
        // ponytail: compares every pair, fine to about 500 nodes; use a Barnes-Hut tree beyond that.
        for i in 0..self.pos.len() {
            for j in 0..i {
                let (dx, dy) = (self.pos[i].0 - self.pos[j].0, self.pos[i].1 - self.pos[j].1);
                let d2 = (dx * dx + dy * dy).max(1.0);
                let f = PUSH / (d2 * d2.sqrt());
                force[i].0 += dx * f;
                force[i].1 += dy * f;
                force[j].0 -= dx * f;
                force[j].1 -= dy * f;
            }
        }
        for &(a, b) in &self.edges {
            let (dx, dy) = (self.pos[b].0 - self.pos[a].0, self.pos[b].1 - self.pos[a].1);
            let d = dx.hypot(dy).max(1.0);
            let f = PULL * (d - REST) / d;
            force[a].0 += dx * f;
            force[a].1 += dy * f;
            force[b].0 -= dx * f;
            force[b].1 -= dy * f;

            // Keep other nodes off this line, or they would look connected to it.
            for i in (0..self.pos.len()).filter(|&i| i != a && i != b) {
                let (px, py) = (self.pos[i].0 - self.pos[a].0, self.pos[i].1 - self.pos[a].1);
                let t = (px * dx + py * dy) / (d * d);
                let side = (px * dy - py * dx) / d;
                if (0.0..=1.0).contains(&t) && side.abs() < CLEAR {
                    let f = (CLEAR - side.abs()) * 0.4 * if side < 0.0 { -1.0 } else { 1.0 };
                    force[i].0 += dy / d * f;
                    force[i].1 -= dx / d * f;
                }
            }
        }
        for (i, (p, f)) in self.pos.iter_mut().zip(force).enumerate() {
            if held != Some(i) {
                let cap = (20.0 / f.0.hypot(f.1).max(1e-9)).min(1.0) * self.heat;
                p.0 += f.0 * cap;
                p.1 += f.1 * cap;
            }
        }
        self.heat *= 0.985;
        true
    }

    /// Let things move again, for example while a node is dragged.
    pub fn reheat(&mut self) {
        self.heat = self.heat.max(0.5);
    }
}
