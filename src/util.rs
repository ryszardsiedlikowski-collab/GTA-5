// GTA 5: Rust City - narzedzia wspolne (matematyka 2D na plaszczyznie XZ, RNG, kolizje, fizyka auta)
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------ miasto
pub const BLOCK: f32 = 48.0; // odstep miedzy skrzyzowaniami
pub const ROAD_W: f32 = 16.0; // szerokosc jezdni (2 pasy po 8)
pub const GRID_W: i32 = 10; // liczba odcinkow ulic w poziomie
pub const GRID_H: i32 = 8; // liczba odcinkow ulic w pionie
pub const LANE: f32 = 4.0; // odleglosc osi pasa od osi jezdni
pub const CITY_W: f32 = GRID_W as f32 * BLOCK;
pub const CITY_H: f32 = GRID_H as f32 * BLOCK;

// punkt odrodzenia przy szpitalu (start gry)
pub const HOSPITAL_SPAWN: Vec2 = Vec2::new(72.0, 86.5);

// ------------------------------------------------------------------ RNG (xorshift64*)
#[derive(Resource)]
pub struct Rng {
    s: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { s: seed.max(1) }
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.s;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.s = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / 16_777_216.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn ri(&mut self, a: i32, b: i32) -> i32 {
        a + (self.next() % ((b - a + 1) as u64).max(1)) as i32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

// ------------------------------------------------------------------ kierunki i pasy ruchu
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    N,
    S,
    E,
    W,
}

impl Dir {
    pub fn vec(self) -> IVec2 {
        match self {
            Dir::N => IVec2::new(0, -1),
            Dir::S => IVec2::new(0, 1),
            Dir::E => IVec2::new(1, 0),
            Dir::W => IVec2::new(-1, 0),
        }
    }
    // yaw taki, ze forward(yaw) == kierunek (forward = (cos, -sin))
    pub fn yaw(self) -> f32 {
        match self {
            Dir::N => std::f32::consts::FRAC_PI_2,
            Dir::S => -std::f32::consts::FRAC_PI_2,
            Dir::E => 0.0,
            Dir::W => PI,
        }
    }
    pub fn left(self) -> Dir {
        match self {
            Dir::N => Dir::W,
            Dir::W => Dir::S,
            Dir::S => Dir::E,
            Dir::E => Dir::N,
        }
    }
    pub fn right(self) -> Dir {
        match self {
            Dir::N => Dir::E,
            Dir::E => Dir::S,
            Dir::S => Dir::W,
            Dir::W => Dir::N,
        }
    }
}

pub fn inter(i: i32, j: i32) -> Vec2 {
    Vec2::new(i as f32 * BLOCK, j as f32 * BLOCK)
}

pub fn in_grid(i: i32, j: i32) -> bool {
    i >= 0 && i <= GRID_W && j >= 0 && j <= GRID_H
}

// punkt na pasie ruchu, do ktorego jedzie auto (skrzyzowanie + offset pasa)
pub fn lane_target(node: (i32, i32), d: Dir) -> Vec2 {
    let p = inter(node.0, node.1);
    match d {
        Dir::N => Vec2::new(p.x + LANE, p.y),
        Dir::S => Vec2::new(p.x - LANE, p.y),
        Dir::E => Vec2::new(p.x, p.y + LANE),
        Dir::W => Vec2::new(p.x, p.y - LANE),
    }
}

// losowy punkt na jezdni + kierunek jazdy + najblizsze "przednie" skrzyzowanie
pub fn random_road_point(rng: &mut Rng) -> (Vec2, Dir, (i32, i32)) {
    if rng.chance(0.5) {
        let i = rng.ri(0, GRID_W);
        let d = if rng.chance(0.5) { Dir::N } else { Dir::S };
        let x = i as f32 * BLOCK + if d == Dir::N { LANE } else { -LANE };
        let j = rng.ri(0, GRID_H - 1);
        let z = j as f32 * BLOCK + rng.r(12.0, BLOCK - 12.0);
        let node = if d == Dir::N { (i, j) } else { (i, j + 1) };
        (Vec2::new(x, z), d, node)
    } else {
        let j = rng.ri(0, GRID_H);
        let d = if rng.chance(0.5) { Dir::E } else { Dir::W };
        let z = j as f32 * BLOCK + if d == Dir::E { LANE } else { -LANE };
        let i = rng.ri(0, GRID_W - 1);
        let x = i as f32 * BLOCK + rng.r(12.0, BLOCK - 12.0);
        let node = if d == Dir::E { (i + 1, j) } else { (i, j) };
        (Vec2::new(x, z), d, node)
    }
}

// losowy punkt na chodniku (obrzeze kwartalu)
pub fn random_sidewalk_point(rng: &mut Rng) -> Vec2 {
    let i = rng.ri(0, GRID_W - 1);
    let j = rng.ri(0, GRID_H - 1);
    let min = inter(i, j) + Vec2::splat(ROAD_W * 0.5);
    let size = BLOCK - ROAD_W;
    let inset = 1.4;
    let t = rng.r(1.5, size - 1.5);
    match rng.ri(0, 3) {
        0 => Vec2::new(min.x + t, min.y + inset),
        1 => Vec2::new(min.x + t, min.y + size - inset),
        2 => Vec2::new(min.x + inset, min.y + t),
        _ => Vec2::new(min.x + size - inset, min.y + t),
    }
}

// ------------------------------------------------------------------ wektory (Vec2 = plaszczyzna XZ)
pub fn forward(yaw: f32) -> Vec2 {
    Vec2::new(yaw.cos(), -yaw.sin())
}

pub fn yaw_to(d: Vec2) -> f32 {
    (-d.y).atan2(d.x)
}

pub fn vdot(a: Vec2, b: Vec2) -> f32 {
    a.x * b.x + a.y * b.y
}

pub fn vlen(v: Vec2) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

pub fn vnorm(v: Vec2) -> Vec2 {
    let l = vlen(v);
    if l > 1e-6 {
        Vec2::new(v.x / l, v.y / l)
    } else {
        Vec2::ZERO
    }
}

pub fn ang_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b) % TAU;
    if d > PI {
        d -= TAU;
    } else if d < -PI {
        d += TAU;
    }
    d
}

#[allow(dead_code)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn angle_lerp(a: f32, b: f32, t: f32) -> f32 {
    a + ang_diff(b, a) * t
}

// ------------------------------------------------------------------ budynki (AABB w XZ + wysokosc)
pub struct Bld {
    pub min: Vec2,
    pub max: Vec2,
    pub h: f32,
}

// wypychanie kola (srodek p, promien r) z prostokata budynku; zwraca wektor korekty
pub fn circle_bld(p: Vec2, r: f32, b: &Bld) -> Option<Vec2> {
    let cx = p.x.clamp(b.min.x, b.max.x);
    let cy = p.y.clamp(b.min.y, b.max.y);
    let dx = p.x - cx;
    let dy = p.y - cy;
    let d2 = dx * dx + dy * dy;
    if d2 > r * r {
        return None;
    }
    if d2 > 1e-8 {
        let d = d2.sqrt();
        return Some(Vec2::new(dx / d * (r - d), dy / d * (r - d)));
    }
    // srodek w srodku budynku - wypchnij najkrotsza droga
    let l = p.x - b.min.x;
    let rr = b.max.x - p.x;
    let bo = p.y - b.min.y;
    let to = b.max.y - p.y;
    let m = l.min(rr).min(bo).min(to);
    if m == l {
        Some(Vec2::new(-(l + r), 0.0))
    } else if m == rr {
        Some(Vec2::new(rr + r, 0.0))
    } else if m == bo {
        Some(Vec2::new(0.0, -(bo + r)))
    } else {
        Some(Vec2::new(0.0, to + r))
    }
}

pub fn point_in_bld(p: Vec2, b: &Bld) -> bool {
    p.x >= b.min.x && p.x <= b.max.x && p.y >= b.min.y && p.y <= b.max.y
}

// ------------------------------------------------------------------ fizyka auta (arkadowa, z dryfem)
pub fn drive_car(
    pos: &mut Vec2,
    yaw: &mut f32,
    vel: &mut Vec2,
    throttle: f32,
    steer: f32,
    handbrake: bool,
    max_speed: f32,
    accel: f32,
    dt: f32,
) {
    let f = forward(*yaw);
    let fwd_speed = vdot(*vel, f);

    if throttle > 0.05 {
        *vel += f * (accel * throttle * dt);
    } else if throttle < -0.05 {
        if fwd_speed > 0.6 {
            *vel += f * (accel * 1.7 * throttle * dt); // hamulec
        } else {
            *vel += f * (accel * 0.55 * throttle * dt); // cofanie
        }
    }

    // ograniczenia predkosci (w przod / w tyl)
    let f2 = forward(*yaw);
    let fs = vdot(*vel, f2);
    if fs > max_speed && fs > 0.0 {
        let k = max_speed / fs;
        *vel *= k;
    }
    if fs < -max_speed * 0.4 {
        let k = (max_speed * 0.4) / (-fs);
        *vel *= k;
    }

    // skret (skuteczny tylko w ruchu; w cofaniu odwrotny)
    let sp = vlen(*vel);
    let fs2 = vdot(*vel, f2);
    let sgn = if fs2 >= 0.0 { 1.0 } else { -1.0 };
    let eff = (sp / 10.0).clamp(0.0, 1.0);
    *yaw += steer * 2.7 * dt * eff * sgn;

    // przyczepnosc: gaszenie predkosci poprzecznej (reczny = poslizg)
    let f3 = forward(*yaw);
    let fs3 = vdot(*vel, f3);
    let lat = *vel - f3 * fs3;
    let grip = if handbrake { 1.8 } else { 8.0 };
    let k = (grip * dt).min(1.0);
    *vel = f3 * fs3 + lat * (1.0 - k);

    // opory toczenia
    let drag = if handbrake { 1.6 } else { 0.35 };
    *vel *= (1.0 - drag * dt).max(0.0);

    *pos += *vel * dt;
}
