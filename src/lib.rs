use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use rand::Rng;

const NUM_AGENTS: usize = 20;
const AGENT_NAMES: [&str; NUM_AGENTS] = [
    "Spiral", "Bouncer", "Wave", "Chaser", "Drifter",
    "Orbiter", "Zigzag", "Pulsar", "Vortex", "Phantom",
    "Comet", "Nebula", "Quasar", "Eclipse", "Meteor",
    "Aurora", "Cosmos", "Nova", "Stellar", "Zenith",
];

const AGENT_COLORS: [(u32, u32, u32); NUM_AGENTS] = [
    (255, 50, 50), (50, 255, 50), (50, 50, 255), (255, 255, 50),
    (255, 50, 255), (50, 255, 255), (255, 150, 50), (150, 50, 255),
    (50, 255, 150), (255, 100, 150), (100, 200, 255), (200, 255, 100),
    (255, 200, 100), (200, 100, 255), (100, 255, 200), (255, 100, 200),
    (100, 200, 255), (200, 255, 150), (150, 100, 255), (255, 150, 100),
];

const BEHAVIORS: [&str; 8] = ["Spirale", "Bouncer", "Welle", "Jäger", "Drifter", "Orbiter", "Zickzack", "Vortex"];

fn rgba(r: u32, g: u32, b: u32, a: f64) -> String {
    format!("rgba({},{},{},{})", r, g, b, a)
}

fn rgb(r: u32, g: u32, b: u32) -> String {
    format!("rgb({},{},{})", r, g, b)
}

#[wasm_bindgen]
pub struct Agent {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    hue: f64,
    size: f64,
    angle: f64,
    speed: f64,
    behavior: usize,
    trail_length: usize,
    trail: Vec<(f64, f64)>,
    phase: f64,
    score: u32,
}

impl Agent {
    fn new(behavior: usize, canvas_w: f64, canvas_h: f64) -> Self {
        let mut rng = rand::thread_rng();
        let x = rng.gen_range(50.0..canvas_w - 50.0);
        let y = rng.gen_range(50.0..canvas_h - 50.0);
        let angle = rng.gen_range(0.0..std::f64::consts::TAU);
        let speed = rng.gen_range(1.0..4.0);

        Agent {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            hue: rng.gen_range(0.0..360.0),
            size: rng.gen_range(3.0..8.0),
            angle,
            speed,
            behavior,
            trail_length: rng.gen_range(10..50),
            trail: Vec::new(),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            score: 0,
        }
    }

    fn update(&mut self, time: f64, canvas_w: f64, canvas_h: f64, positions: &[(f64, f64)]) {
        self.phase += 0.02;
        self.hue = (self.hue + 0.5) % 360.0;

        match self.behavior % 8 {
            0 => self.behavior_spiral(canvas_w, canvas_h),
            1 => self.behavior_bounce(canvas_w, canvas_h),
            2 => self.behavior_wave(canvas_w, canvas_h),
            3 => self.behavior_chaser(canvas_w, canvas_h, positions),
            4 => self.behavior_drifter(time, canvas_w, canvas_h),
            5 => self.behavior_orbit(time, canvas_w, canvas_h),
            6 => self.behavior_zigzag(canvas_w, canvas_h),
            7 => self.behavior_vortex(canvas_w, canvas_h),
            _ => self.behavior_spiral(canvas_w, canvas_h),
        }

        self.trail.push((self.x, self.y));
        if self.trail.len() > self.trail_length {
            self.trail.remove(0);
        }

        if self.x > 0.0 && self.x < canvas_w && self.y > 0.0 && self.y < canvas_h {
            self.score += 1;
        }
    }

    fn behavior_spiral(&mut self, w: f64, h: f64) {
        let cx = w / 2.0;
        let cy = h / 2.0;
        self.angle += 0.05;
        let radius = 50.0 + 80.0 * (self.phase * 0.5).sin().abs();
        let tx = cx + self.angle.cos() * radius;
        let ty = cy + self.angle.sin() * radius;
        self.x += (tx - self.x) * 0.05;
        self.y += (ty - self.y) * 0.05;
    }

    fn behavior_bounce(&mut self, w: f64, h: f64) {
        self.x += self.vx;
        self.y += self.vy;
        if self.x < 0.0 || self.x > w {
            self.vx = -self.vx;
            self.x = self.x.clamp(0.0, w);
        }
        if self.y < 0.0 || self.y > h {
            self.vy = -self.vy;
            self.y = self.y.clamp(0.0, h);
        }
    }

    fn behavior_wave(&mut self, w: f64, h: f64) {
        self.x += self.speed * 2.0;
        if self.x > w {
            self.x = 0.0;
        }
        self.y = h / 2.0 + (self.x * 0.02 + self.phase).sin() * (h * 0.3);
    }

    fn behavior_chaser(&mut self, w: f64, h: f64, positions: &[(f64, f64)]) {
        let mut nearest_idx: Option<usize> = None;
        let mut min_dist = f64::MAX;
        for (idx, &(tx, ty)) in positions.iter().enumerate() {
            let dx = tx - self.x;
            let dy = ty - self.y;
            let d = dx * dx + dy * dy;
            if d < min_dist {
                min_dist = d;
                nearest_idx = Some(idx);
            }
        }
        if let Some(idx) = nearest_idx {
            let (tx, ty) = positions[idx];
            let dx = tx - self.x;
            let dy = ty - self.y;
            let d = dx.hypot(dy).max(1.0);
            self.vx += (dx / d) * 0.3;
            self.vy += (dy / d) * 0.3;
            let speed = self.vx.hypot(self.vy).clamp(0.5, 5.0);
            let norm = self.vx.hypot(self.vy).max(1.0);
            self.vx = (self.vx / norm) * speed;
            self.vy = (self.vy / norm) * speed;
        }
        self.x += self.vx;
        self.y += self.vy;
        self.x = self.x.clamp(0.0, w);
        self.y = self.y.clamp(0.0, h);
    }

    fn behavior_drifter(&mut self, time: f64, w: f64, h: f64) {
        let noise_x = (time * 0.001 + self.phase).sin() * 2.0;
        let noise_y = (time * 0.0013 + self.phase * 1.5).cos() * 2.0;
        self.vx += noise_x * 0.1;
        self.vy += noise_y * 0.1;
        self.vx *= 0.98;
        self.vy *= 0.98;
        self.x += self.vx;
        self.y += self.vy;
        if self.x < 0.0 { self.x = w; }
        if self.x > w { self.x = 0.0; }
        if self.y < 0.0 { self.y = h; }
        if self.y > h { self.y = 0.0; }
    }

    fn behavior_orbit(&mut self, time: f64, w: f64, h: f64) {
        let cx = w / 2.0 + (time * 0.001).sin() * 100.0;
        let cy = h / 2.0 + (time * 0.0013).cos() * 100.0;
        self.angle += 0.03;
        let radius = 100.0 + 30.0 * self.phase.sin();
        let tx = cx + self.angle.cos() * radius;
        let ty = cy + self.angle.sin() * radius;
        self.x += (tx - self.x) * 0.08;
        self.y += (ty - self.y) * 0.08;
    }

    fn behavior_zigzag(&mut self, w: f64, h: f64) {
        let segment = (self.phase * 2.0) as i32;
        if segment % 2 == 0 {
            self.x += self.speed * 3.0;
            self.y += self.speed;
        } else {
            self.x += self.speed * 3.0;
            self.y -= self.speed;
        }
        if self.x > w { self.x = 0.0; }
        if self.y < 0.0 { self.y = h; }
        if self.y > h { self.y = 0.0; }
    }

    fn behavior_vortex(&mut self, w: f64, h: f64) {
        let cx = w / 2.0;
        let cy = h / 2.0;
        let dx = self.x - cx;
        let dy = self.y - cy;
        let dist = dx.hypot(dy).max(1.0);
        let angle_to_center = dy.atan2(dx);
        let new_angle = angle_to_center + 0.1 + 50.0 / (dist + 10.0);
        let new_dist = dist - 0.5;
        if new_dist < 10.0 {
            self.x = cx + rand::thread_rng().gen_range(-50.0..50.0);
            self.y = cy + rand::thread_rng().gen_range(-50.0..50.0);
        } else {
            self.x = cx + new_angle.cos() * new_dist;
            self.y = cy + new_angle.sin() * new_dist;
        }
    }
}

#[wasm_bindgen]
pub struct Game {
    ctx: CanvasRenderingContext2d,
    agents: Vec<Agent>,
    time: f64,
    width: f64,
    height: f64,
    painting: Vec<Vec<f64>>,
    paint_width: usize,
    paint_height: usize,
    paint_scale: usize,
    memory: Vec<Vec<(u32, u32, u32, f64)>>,
    memory_decay: f64,
    memory_blend: bool,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Game {
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        let canvas = document
            .get_element_by_id(canvas_id)
            .unwrap()
            .dyn_into::<HtmlCanvasElement>()
            .unwrap();

        let width = window.inner_width().unwrap().as_f64().unwrap();
        let height = window.inner_height().unwrap().as_f64().unwrap();

        canvas.set_width(width as u32);
        canvas.set_height(height as u32);

        let ctx = canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        let paint_scale = 4;
        let paint_width = (width as usize) / paint_scale;
        let paint_height = (height as usize) / paint_scale;

        let mut agents = Vec::with_capacity(NUM_AGENTS);
        for i in 0..NUM_AGENTS {
            agents.push(Agent::new(i, width, height));
        }

        Game {
            ctx,
            agents,
            time: 0.0,
            width,
            height,
            painting: vec![vec![0.0; paint_height]; paint_width],
            paint_width,
            paint_height,
            paint_scale,
            memory: vec![vec![(0, 0, 0, 0.0); paint_height]; paint_width],
            memory_decay: 0.995,
            memory_blend: true,
        }
    }

    pub fn tick(&mut self, delta: f64) {
        self.time += delta;

        let positions: Vec<(f64, f64)> = self.agents.iter().map(|a| (a.x, a.y)).collect();
        for agent in self.agents.iter_mut() {
            agent.update(self.time, self.width, self.height, &positions);
        }

        self.render();
    }

    fn render(&mut self) {
        let w = self.width;
        let h = self.height;

        self.ctx.set_global_alpha(0.03);
        self.ctx.set_fill_style(&JsValue::from_str("#000000"));
        self.ctx.fill_rect(0.0, 0.0, w, h);
        self.ctx.set_global_alpha(1.0);

        for (i, agent) in self.agents.iter().enumerate() {
            let (r, g, b) = AGENT_COLORS[i];

            if agent.trail.len() > 1 {
                self.ctx.set_line_width(agent.size * 0.5);
                for (j, &(tx, ty)) in agent.trail.iter().enumerate() {
                    let alpha = j as f64 / agent.trail.len() as f64;
                    self.ctx.set_stroke_style(&JsValue::from_str(&rgba(r, g, b, alpha * 0.6)));
                    self.ctx.begin_path();
                    self.ctx.move_to(tx, ty);
                    if j + 1 < agent.trail.len() {
                        let (nx, ny) = agent.trail[j + 1];
                        self.ctx.line_to(nx, ny);
                    }
                    self.ctx.stroke();
                }
            }

            let glow_size = agent.size * 3.0 + (self.time * 0.005 + agent.phase).sin() * 2.0;
            let gradient = self.ctx
                .create_radial_gradient(
                    agent.x, agent.y, 0.0,
                    agent.x, agent.y, glow_size,
                )
                .unwrap();
            let color1 = rgba(r, g, b, 0.8);
            let color2 = rgba(r, g, b, 0.0);
            gradient.add_color_stop(0.0, &color1).unwrap();
            gradient.add_color_stop(1.0, &color2).unwrap();

            self.ctx.set_fill_style(&gradient);
            self.ctx.begin_path();
            self.ctx.arc(agent.x, agent.y, glow_size, 0.0, std::f64::consts::TAU)
                .unwrap();
            self.ctx.fill();

            self.ctx.set_fill_style(&JsValue::from_str(&rgb(r, g, b)));
            self.ctx.begin_path();
            self.ctx.arc(agent.x, agent.y, agent.size * 0.5, 0.0, std::f64::consts::TAU)
                .unwrap();
            self.ctx.fill();

            let px = (agent.x as usize / self.paint_scale).min(self.paint_width - 1);
            let py = (agent.y as usize / self.paint_scale).min(self.paint_height - 1);
            self.painting[px][py] = 1.0;

            for dx in -1..=1 {
                for dy in -1..=1 {
                    let nx = (px as isize + dx) as usize;
                    let ny = (py as isize + dy) as usize;
                    if nx < self.paint_width && ny < self.paint_height {
                        self.painting[nx][ny] = self.painting[nx][ny].max(0.3);
                    }
                }
            }

            let mx = (agent.x as usize / self.paint_scale).min(self.paint_width - 1);
            let my = (agent.y as usize / self.paint_scale).min(self.paint_height - 1);
            if mx < self.memory.len() && my < self.memory[0].len() {
                self.memory[mx][my] = (r, g, b, 1.0);
                for ddx in -2..=2 {
                    for ddy in -2..=2 {
                        let nnx = (mx as isize + ddx) as usize;
                        let nny = (my as isize + ddy) as usize;
                        if nnx < self.memory.len() && nny < self.memory[0].len() {
                            let dist = (ddx * ddx + ddy * ddy) as f64;
                            let intensity = (1.0 - dist / 10.0).max(0.0);
                            let (mr, mg, mb, ma) = self.memory[nnx][nny];
                            let new_r = (mr as f64 * (1.0 - intensity) + r as f64 * intensity) as u32;
                            let new_g = (mg as f64 * (1.0 - intensity) + g as f64 * intensity) as u32;
                            let new_b = (mb as f64 * (1.0 - intensity) + b as f64 * intensity) as u32;
                            let new_a = (ma * (1.0 - intensity) + 1.0 * intensity).min(1.0);
                            self.memory[nnx][nny] = (new_r, new_g, new_b, new_a);
                        }
                    }
                }
            }
        }

        if self.memory_blend {
            for x in 0..self.memory.len() {
                for y in 0..self.memory[0].len() {
                    let (r, g, b, a) = self.memory[x][y];
                    if a > 0.01 {
                        let px = x * self.paint_scale;
                        let py = y * self.paint_scale;
                        self.ctx.set_fill_style(&JsValue::from_str(&rgba(r, g, b, a * 0.3)));
                        self.ctx.fill_rect(px as f64, py as f64, self.paint_scale as f64, self.paint_scale as f64);
                        let decay = self.memory_decay;
                        self.memory[x][y] = (r, g, b, a * decay);
                    }
                }
            }
        }

        self.render_ui();
    }

    fn render_ui(&self) {
        self.ctx.set_fill_style(&JsValue::from_str("rgba(0, 0, 0, 0.7)"));
        self.ctx.fill_rect(10.0, 10.0, 220.0, 30.0 + (NUM_AGENTS as f64) * 18.0);

        self.ctx.set_font("14px monospace");
        self.ctx.set_fill_style(&JsValue::from_str("#ffffff"));
        self.ctx
            .fill_text(
                &format!("MAL 20 - {} Agenten", NUM_AGENTS),
                20.0,
                30.0,
            )
            .unwrap();

        for (i, agent) in self.agents.iter().enumerate() {
            let (r, g, b) = AGENT_COLORS[i];
            let y = 50.0 + i as f64 * 18.0;

            self.ctx.set_fill_style(&JsValue::from_str(&rgb(r, g, b)));
            self.ctx.fill_rect(20.0, y - 10.0, 10.0, 10.0);

            self.ctx.set_fill_style(&JsValue::from_str("#ffffff"));
            self.ctx
                .fill_text(
                    &format!(
                        "{}: {} [{}]",
                        AGENT_NAMES[i],
                        agent.score,
                        BEHAVIORS[agent.behavior % 8]
                    ),
                    35.0,
                    y,
                )
                .unwrap();
        }

        let total_painted = self.painting.iter().flatten().filter(|&&v| v > 0.5).count();
        let total_pixels = self.paint_width * self.paint_height;
        let percent = (total_painted as f64 / total_pixels as f64) * 100.0;

        self.ctx.set_fill_style(&JsValue::from_str("rgba(0, 0, 0, 0.7)"));
        let bar_y = 40.0 + (NUM_AGENTS as f64) * 18.0;
        self.ctx.fill_rect(10.0, bar_y, 220.0, 25.0);

        self.ctx.set_fill_style(&JsValue::from_str("#00ff00"));
        self.ctx.fill_rect(15.0, bar_y + 5.0, 210.0 * (percent / 100.0), 12.0);

        self.ctx.set_fill_style(&JsValue::from_str("#ffffff"));
        self.ctx.set_font("11px monospace");
        self.ctx
            .fill_text(
                &format!("Canvas: {:.1}%", percent),
                20.0,
                bar_y + 16.0,
            )
            .unwrap();
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    web_sys::console::log_1(&"MAL 20 Agenten gestartet!".into());
}
