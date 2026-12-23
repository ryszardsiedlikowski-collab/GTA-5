// GTA 5: Rust City - auta: fizyka, ruch uliczny AI, policja (poscig), obrazenia, pozary i eksplozje
use bevy::prelude::*;
use crate::util::*;
use crate::state::*;
use crate::city::CityData;
use crate::peds::{kill_ped, spawn_ped, Ped, PedKind};

// ------------------------------------------------------------------ komponenty
#[derive(Clone, Copy, PartialEq)]
pub enum CarKind {
    Sedan,
    Taxi,
    Van,
    Sports,
    Police,
}

#[derive(Component)]
pub struct Car {
    pub kind: CarKind,
}

#[derive(Component)]
pub struct CarHp {
    pub hp: f32,
    pub by_player: bool, // obrazenia zostaly zadane przez gracza (wplywa na gwiazdki)
    pub burn: f32,       // -1 = nie pali sie; >0 = odliczanie do wybuchu
    pub smoke_t: f32,
}

#[derive(Component)]
pub struct TrafficCar {
    pub node: (i32, i32), // skrzyzowanie, do ktorego auto jedzie
    pub dir: Dir,
    pub cruise: f32,
}

#[derive(Component)]
pub struct PoliceCar {
    pub foot_spawned: bool,
    pub stuck: f32,
    pub reverse: f32,
    pub shoot_cd: f32,
}

pub fn car_stats(kind: CarKind) -> (Vec3, f32, f32, f32) {
    // (skala karoserji, predkosc maks, przyspieszenie, wytrzymalosc)
    match kind {
        CarKind::Sedan => (Vec3::new(4.4, 0.95, 2.0), 26.0, 15.0, 100.0),
        CarKind::Taxi => (Vec3::new(4.4, 0.95, 2.0), 27.0, 15.0, 100.0),
        CarKind::Van => (Vec3::new(5.0, 1.5, 2.2), 22.0, 10.0, 130.0),
        CarKind::Sports => (Vec3::new(4.6, 0.75, 2.0), 36.0, 21.0, 80.0),
        CarKind::Police => (Vec3::new(4.7, 1.0, 2.05), 29.0, 17.0, 120.0),
    }
}

pub fn random_traffic_kind(rng: &mut Rng) -> CarKind {
    match rng.ri(0, 5) {
        0 => CarKind::Taxi,
        1 => CarKind::Taxi,
        2 => CarKind::Van,
        _ => CarKind::Sedan,
    }
}

// ------------------------------------------------------------------ spawner auta
pub fn spawn_car(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    rng: &mut Rng,
    pos: Vec2,
    yaw: f32,
    kind: CarKind,
) -> Entity {
    let (sc, max_s, accel, hp) = car_stats(kind);
    let _ = (max_s, accel); // uzywane przy komponentach nizej przez stats
    let body_mat = match kind {
        CarKind::Taxi => mats.taxi.clone(),
        CarKind::Van => mats.van.clone(),
        CarKind::Sports => mats.sports.clone(),
        CarKind::Police => mats.police_w.clone(),
        CarKind::Sedan => mats.car_body[rng.ri(0, mats.car_body.len() as i32 - 1) as usize].clone(),
    };
    let cabin_top = sc.y + 0.72;

    let mut root = cmd.spawn((
        Transform::from_xyz(pos.x, 0.0, pos.y).with_rotation(Quat::from_rotation_y(yaw)),
        Visibility::default(),
    ));
    root.insert((
        Pos(pos),
        Yaw(yaw),
        Velocity(Vec2::ZERO),
        Car { kind },
        CarHp { hp, by_player: false, burn: -1.0, smoke_t: 0.0 },
    ))
    .with_children(|p| {
        // karoserja (przod w +X)
        p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(body_mat),
        Transform::from_xyz(0.0, sc.y / 2.0 + 0.18, 0.0).with_scale(sc),
    ));
        // kabina
        p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.glass.clone()),
        Transform::from_xyz(-sc.x * 0.06, sc.y + 0.27, 0.0)
                .with_scale(Vec3::new(sc.x * 0.48, 0.62, sc.z * 0.86)),
    ));
        // kola
        for sx in [1.0, -1.0] {
            for sz in [1.0, -1.0] {
                p.spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.wheel.clone()),
        Transform::from_xyz(sx * sc.x * 0.33, 0.36, sz * (sc.z / 2.0 + 0.02))
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.76, 0.26, 0.76)),
    ));
            }
        }
        // swiatla przod/tyl
        for sz in [0.62, -0.62] {
            p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.lamp.clone()),
        Transform::from_xyz(sc.x / 2.0 - 0.06, 0.18 + sc.y * 0.55, sz * sc.z * 0.3)
                    .with_scale(Vec3::new(0.16, 0.18, 0.34)),
    ));
            p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.tail.clone()),
        Transform::from_xyz(-sc.x / 2.0 + 0.06, 0.18 + sc.y * 0.55, sz * sc.z * 0.3)
                    .with_scale(Vec3::new(0.16, 0.18, 0.34)),
    ));
        }
        match kind {
            CarKind::Taxi => {
                p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.taxi.clone()),
        Transform::from_xyz(0.0, cabin_top + 0.12, 0.0)
                        .with_scale(Vec3::new(0.55, 0.25, 0.55)),
    ));
            }
            CarKind::Police => {
                p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.police_b.clone()),
        Transform::from_xyz(sc.x * 0.30, sc.y + 0.28, 0.0)
                        .with_scale(Vec3::new(sc.x * 0.28, 0.16, sc.z + 0.04)),
    ));
                p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.siren_r.clone()),
        Transform::from_xyz(0.22, cabin_top + 0.12, 0.0)
                        .with_scale(Vec3::new(0.38, 0.22, 0.3)),
    ))
                .insert(Siren { red: true });
                p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.siren_b.clone()),
        Transform::from_xyz(-0.22, cabin_top + 0.12, 0.0)
                        .with_scale(Vec3::new(0.38, 0.22, 0.3)),
    ))
                .insert(Siren { red: false });
            }
            _ => {}
        }
    });
    root.id()
}

// ------------------------------------------------------------------ jazda gracza
pub fn player_drive_system(
    mut q: Query<(Entity, &mut Pos, &mut Yaw, &mut Velocity, &Car), With<Car>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ps: ResMut<PlayerState>,
    gt: Res<GameTime>,
) {
    let Some(ce) = ps.car else { return };
    if ps.dead.is_some() {
        return;
    }
    let throttle = (keys.pressed(KeyCode::KeyW) as i32 - keys.pressed(KeyCode::KeyS) as i32) as f32;
    let steer = (keys.pressed(KeyCode::KeyA) as i32 - keys.pressed(KeyCode::KeyD) as i32) as f32;
    let handbrake = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if let Ok((_, mut pos, mut yaw, mut vel, car)) = q.get_mut(ce) {
        let st = car_stats(car.kind);
        drive_car(&mut pos.0, &mut yaw.0, &mut vel.0, throttle, steer, handbrake, st.1, st.2, gt.dt);
        ps.pos = pos.0;
        ps.yaw = yaw.0;
        ps.vel = vel.0;
    }
}

// ------------------------------------------------------------------ snapshot pieszych (przeszkody dla ruchu)
pub fn ped_snapshot(q: Query<(&Pos, &Ped)>, mut obs: ResMut<Obstacles>) {
    obs.peds = q.iter().map(|(p, _)| p.0).collect();
}

// ------------------------------------------------------------------ ruch uliczny
pub fn traffic_system(
    mut q: Query<(
        Entity,
        &mut Pos,
        &mut Yaw,
        &mut Velocity,
        &mut TrafficCar,
        &Car,
    )>,
    obs: Res<Obstacles>,
    ps: Res<PlayerState>,
    mut rng: ResMut<Rng>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    let snap: Vec<Vec2> = q.iter().map(|(_, p, _, _, _, _)| p.0).collect();
    let mut obstacles: Vec<Vec2> = snap;
    for pp in obs.peds.iter() {
        obstacles.push(*pp);
    }
    if ps.on_foot {
        obstacles.push(ps.pos);
    }

    for (e, mut pos, mut yaw, mut vel, mut tc, car) in q.iter_mut() {
        if Some(e) == ps.car {
            continue; // to auto prowadzi gracz
        }
        // nawigacja: dotarlo do celu -> wybierz nowy kierunek na skrzyzowaniu
        if vlen(lane_target(tc.node, tc.dir) - pos.0) < 3.2 {
            let (i, j) = tc.node;
            let mut opts: Vec<(Dir, f32)> = vec![
                (tc.dir, 0.55),
                (tc.dir.left(), 0.22),
                (tc.dir.right(), 0.23),
            ];
            opts.retain(|(d, _)| in_grid(i + d.vec().x, j + d.vec().y));
            if !opts.is_empty() {
                let total: f32 = opts.iter().map(|o| o.1).sum();
                let mut pick = rng.f() * total;
                let mut chosen = opts[0].0;
                for (d, w) in opts.iter() {
                    pick -= *w;
                    if pick <= 0.0 {
                        chosen = *d;
                        break;
                    }
                }
                tc.node = (i + chosen.vec().x, j + chosen.vec().y);
                tc.dir = chosen;
            } else {
                tc.dir = tc.dir.left().left(); // zawroc (nie powinno sie zdarzyc w srodku siatki)
            }
        }
        let target = lane_target(tc.node, tc.dir);
        let desired = yaw_to(target - pos.0);
        let steer = (ang_diff(desired, yaw.0) * 2.2).clamp(-1.0, 1.0);

        // hamuj, jesli cos jest przed maska
        let f = forward(yaw.0);
        let mut blocked = false;
        for op in obstacles.iter() {
            let rel = *op - pos.0;
            let along = vdot(rel, f);
            if along > 0.5 && along < 10.0 {
                let right = Vec2::new(-f.y, f.x);
                if vdot(rel, right).abs() < 2.2 {
                    blocked = true;
                    break;
                }
            }
        }
        let throttle = if blocked {
            if vlen(vel.0) > 2.0 { -1.0 } else { 0.0 }
        } else if vlen(vel.0) < tc.cruise {
            1.0
        } else {
            0.0
        };
        let _ = car;
        drive_car(&mut pos.0, &mut yaw.0, &mut vel.0, throttle, steer, false, tc.cruise * 1.1, 10.0, dt);
    }
}

// ------------------------------------------------------------------ policja (poscig)
pub fn police_system(
    mut cmd: Commands,
    mut q: Query<(
        Entity,
        &mut Pos,
        &mut Yaw,
        &mut Velocity,
        &mut PoliceCar,
        &Car,
    )>,
    ps: Res<PlayerState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    gt: Res<GameTime>,
    mut siren: ResMut<SirenPhase>,
) {
    let dt = gt.dt;
    siren.0 += dt * 8.0;
    for (e, mut pos, mut yaw, mut vel, mut pc, car) in q.iter_mut() {
        if Some(e) == ps.car {
            continue; // gracz kradnie radiowoz - nie goni sie samego siebie
        }
        let to_player = ps.pos - pos.0;
        let dist = vlen(to_player);

        if vlen(vel.0) < 0.8 {
            pc.stuck += dt;
        } else {
            pc.stuck = 0.0;
        }
        if pc.stuck > 1.5 {
            pc.reverse = 1.1;
            pc.stuck = 0.0;
        }

        let st = car_stats(car.kind);
        let (throttle, steer) = if pc.reverse > 0.0 {
            pc.reverse -= dt;
            (-1.0, 0.6)
        } else if ps.on_foot && dist < 14.0 && ps.dead.is_none() {
            // hamuje i wysadza policjantow
            let th = if vlen(vel.0) > 1.0 { -1.0 } else { 0.0 };
            if vlen(vel.0) < 2.0 && !pc.foot_spawned {
                pc.foot_spawned = true;
                let f = forward(yaw.0);
                let right = Vec2::new(-f.y, f.x);
                for s in [1.0, -1.0] {
                    spawn_ped(&mut cmd, &meshes, &mats, &mut rng, pos.0 + right * s * 1.9, PedKind::Cop);
                }
            }
            (th, 0.0)
        } else {
            if dist > 55.0 {
                pc.foot_spawned = false;
            }
            let target = ps.pos + ps.vel * 0.4; // predykcja ruchu gracza
            let desired = yaw_to(target - pos.0);
            let diff = ang_diff(desired, yaw.0);
            let mut th = 1.0;
            if diff.abs() > 1.2 && vlen(vel.0) > 12.0 {
                th = 0.2; // zwolnij na ostry zakret
            }
            (th, (diff * 2.4).clamp(-1.0, 1.0))
        };
        drive_car(&mut pos.0, &mut yaw.0, &mut vel.0, throttle, steer, false, st.1, st.2, dt);

        // strzelanie z jadacego radiowoza (3+ gwiazdki)
        pc.shoot_cd -= dt;
        if ps.wanted >= 3.0 && pc.shoot_cd <= 0.0 && dist < 35.0 && ps.dead.is_none() {
            pc.shoot_cd = 1.7 + rng.f();
            let from = Vec3::new(pos.0.x, 1.25, pos.0.y);
            let to = Vec3::new(ps.pos.x, 1.1, ps.pos.y);
            let mut dir = to - from;
            dir.x += rng.r(-1.5, 1.5);
            dir.z += rng.r(-1.5, 1.5);
            let l = vlen(Vec2::new(dir.x, dir.z)).max(0.1);
            dir = dir * (55.0 / l);
            spawn_bullet(&mut cmd, &meshes, &mats, from, dir, 9.0, false);
        }
    }
}

pub fn siren_flash_system(phase: Res<SirenPhase>, mut q: Query<(&Siren, &mut Visibility)>) {
    let on = phase.0 % 2.0 < 1.0;
    for (s, mut v) in q.iter_mut() {
        *v = if s.red == on { Visibility::Visible } else { Visibility::Hidden };
    }
}

// ------------------------------------------------------------------ kolizje auta z budynkami
pub fn car_building_system(
    mut cmd: Commands,
    mut q: Query<(Entity, &mut Pos, &mut Yaw, &mut Velocity, &mut CarHp), With<Car>>,
    city: Res<CityData>,
    ps: Res<PlayerState>,
    mut cam: ResMut<CamState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    gt: Res<GameTime>,
) {
    let _ = gt.dt;
    for (e, mut pos, yaw, mut vel, mut chp) in q.iter_mut() {
        let f = forward(yaw.0);
        let mut impact = 0.0;
        let mut hit_pos = Vec3::ZERO;
        for sgn in [1.0, -1.0] {
            let probe = pos.0 + f * (1.35 * sgn);
            for b in city.blds.iter() {
                if let Some(push) = circle_bld(probe, 1.05, b) {
                    pos.0 += push;
                    let n = vnorm(push);
                    let vn = vdot(vel.0, n);
                    if vn < 0.0 {
                        vel.0 -= n * (vn * 1.55);
                        if -vn > impact {
                            impact = -vn;
                            hit_pos = Vec3::new(probe.x, 0.8, probe.y);
                        }
                    }
                }
            }
        }
        if impact > 4.0 {
            chp.hp -= impact * 2.2;
            if Some(e) == ps.car {
                cam.shake = (cam.shake + impact * 0.05).min(0.9);
            }
            for _ in 0..4 {
                spawn_particle(
                    &mut cmd,
                    &meshes,
                    &mats,
                    hit_pos,
                    Vec3::new(rng.r(-3.0, 3.0), rng.r(0.5, 3.0), rng.r(-3.0, 3.0)),
                    0.3,
                    0.14,
                    &mats.spark,
                    8.0,
                    0.0,
                );
            }
        }
        pos.0.x = pos.0.x.clamp(2.0, CITY_W - 2.0);
        pos.0.y = pos.0.y.clamp(2.0, CITY_H - 2.0);
    }
}

// ------------------------------------------------------------------ kolizje auta z autem
pub fn car_car_system(
    mut q: Query<(Entity, &mut Pos, &mut Velocity, &mut CarHp), With<Car>>,
    ps: Res<PlayerState>,
    mut cam: ResMut<CamState>,
    mut cmd: Commands,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
) {
    let snaps: Vec<(Entity, Vec2, Vec2)> = q.iter().map(|(e, p, v, _)| (e, p.0, v.0)).collect();
    for i in 0..snaps.len() {
        for j in (i + 1)..snaps.len() {
            let (e1, p1, v1) = snaps[i];
            let (e2, p2, v2) = snaps[j];
            let d = vlen(p2 - p1);
            if d > 2.9 || d < 1e-4 {
                continue;
            }
            let n = (p2 - p1) / d;
            let overlap = 2.9 - d;
            let rel = v2 - v1;
            let vn = vdot(rel, n);
            if vn < 0.0 {
                let imp = -vn;
                let jimp = imp * 0.55;
                let nv1 = v1 - n * jimp;
                let nv2 = v2 + n * jimp;
                if let Ok((_, mut pos, mut vel, mut chp)) = q.get_mut(e1) {
                    pos.0 -= n * (overlap * 0.5);
                    vel.0 = nv1;
                    if imp > 3.0 {
                        chp.hp -= imp * 1.6;
                    }
                }
                if let Ok((_, mut pos, mut vel, mut chp)) = q.get_mut(e2) {
                    pos.0 += n * (overlap * 0.5);
                    vel.0 = nv2;
                    if imp > 3.0 {
                        chp.hp -= imp * 1.6;
                    }
                }
                if imp > 3.0 {
                    if ps.car == Some(e1) {
                        if let Ok((_, _, _, mut chp)) = q.get_mut(e2) {
                            chp.by_player = true;
                        }
                        cam.shake = (cam.shake + imp * 0.03).min(0.8);
                    }
                    if ps.car == Some(e2) {
                        if let Ok((_, _, _, mut chp)) = q.get_mut(e1) {
                            chp.by_player = true;
                        }
                        cam.shake = (cam.shake + imp * 0.03).min(0.8);
                    }
                    let mid = (p1 + p2) * 0.5;
                    for _ in 0..3 {
                        spawn_particle(
                            &mut cmd,
                            &meshes,
                            &mats,
                            Vec3::new(mid.x, 0.9, mid.y),
                            Vec3::new(rng.r(-3.0, 3.0), rng.r(0.5, 3.0), rng.r(-3.0, 3.0)),
                            0.3,
                            0.14,
                            &mats.spark,
                            8.0,
                            0.0,
                        );
                    }
                }
            } else {
                if let Ok((_, mut pos, _, _)) = q.get_mut(e1) {
                    pos.0 -= n * (overlap * 0.5);
                }
                if let Ok((_, mut pos, _, _)) = q.get_mut(e2) {
                    pos.0 += n * (overlap * 0.5);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ obrazenia, pozar, wybuch
pub fn car_hp_system(
    mut cmd: Commands,
    mut q: Query<(Entity, &mut CarHp, &Pos, &Yaw, &Car), With<Car>>,
    mut q_peds: Query<(Entity, &mut Ped, &Pos), With<Ped>>,
    mut ps: ResMut<PlayerState>,
    mut cam: ResMut<CamState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut msgs: ResMut<Msgs>,
    mut mission: ResMut<crate::missions::MissionState>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    let mut explosions: Vec<(Entity, Vec2, bool)> = vec![];

    for (e, mut chp, pos, yaw, _car) in q.iter_mut() {
        // dym/ogen na masce
        chp.smoke_t -= dt;
        if chp.hp < 45.0 && chp.smoke_t <= 0.0 {
            chp.smoke_t = 0.18;
            let f = forward(yaw.0);
            let at = Vec3::new(pos.0.x + f.x * 1.5, 1.0, pos.0.y + f.y * 1.5);
            let burning = chp.hp < 16.0;
            let mat = if burning { &mats.fire } else { &mats.smoke };
            spawn_particle(
                &mut cmd,
                &meshes,
                &mats,
                at,
                Vec3::new(rng.r(-0.5, 0.5), 2.2 + rng.f() * 2.0, rng.r(-0.5, 0.5)),
                0.8,
                if burning { 0.45 } else { 0.9 },
                mat,
                -1.0,
                0.6,
            );
        }
        // start pozaru po zniszczeniu
        if chp.hp <= 0.0 && chp.burn < 0.0 {
            chp.burn = 1.3 + rng.f() * 0.8;
            if Some(e) == ps.car {
                msgs.push("Your car is on fire! BAIL OUT (E)!", Color::srgb(1.0, 0.4, 0.1));
            }
        }
        // odliczanie do wybuchu
        if chp.burn > 0.0 {
            chp.burn -= dt;
            if chp.burn <= 0.0 {
                // ===== EKSPLOZJA =====
                let p = pos.0;
                let by_player = chp.by_player;
                let player_inside = ps.car == Some(e);
                explosions.push((e, p, by_player));

                cam.shake = (cam.shake + 0.9).min(1.2);
                for k in 0..28 {
                    let dir = Vec3::new(rng.r(-1.0, 1.0), rng.r(0.3, 1.2), rng.r(-1.0, 1.0));
                    let mat = if k % 3 == 0 {
                        &mats.smoke
                    } else if k % 3 == 1 {
                        &mats.fire
                    } else {
                        &mats.spark
                    };
                    spawn_particle(
                        &mut cmd,
                        &meshes,
                        &mats,
                        Vec3::new(p.x, 1.0, p.y),
                        dir * rng.r(4.0, 11.0),
                        rng.r(0.5, 1.1),
                        rng.r(0.5, 1.0),
                        mat,
                        6.0,
                        0.0,
                    );
                }
                // blysk swiatla
                cmd.spawn((
        PointLight {
                        intensity: 300000.0,
                        range: 45.0,
                        color: Color::srgb(1.0, 0.7, 0.3),
                        ..default()
                    },
        Transform::from_xyz(p.x, 2.5, p.y),
    ))
                .insert(LightFlash { t: 0.35 });
                // sciemniacz na asfalcie
                cmd.spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.scorch.clone()),
        Transform::from_xyz(p.x, 0.03, p.y).with_scale(Vec3::new(7.0, 0.04, 7.0)),
    ))
                .insert(Decal { t: 60.0 });
                // wreck
                cmd.spawn((
        Transform::from_xyz(p.x, 0.0, p.y)
                        .with_rotation(Quat::from_rotation_y(yaw.0)),
        Visibility::default(),
    ))
                .insert(Wreck { t: 30.0 })
                .with_children(|w| {
                    w.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.wreck.clone()),
        Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(4.3, 0.8, 1.95)),
    ));
                });
                // piesi w promieniu
                for (pe, mut ped, ppos) in q_peds.iter_mut() {
                    if ped.hp > 0.0 && vlen(ppos.0 - p) < 8.0 {
                        ped.hp = 0.0;
                        let shirt = ped.shirt.clone();
                        let kind = ped.kind;
                        let ppos = ppos.0;
                        kill_ped(
                            &mut cmd,
                            &meshes,
                            &mats,
                            &mut rng,
                            ppos,
                            kind,
                            &shirt,
                            by_player,
                            &mut ps,
                            &mut mission,
                        );
                        cmd.entity(pe).despawn_related::<Children>().despawn();
                    } else if ped.kind == PedKind::Civilian && vlen(ppos.0 - p) < 30.0 {
                        ped.state = crate::peds::PedState::Flee { from: p };
                    }
                }
                // gracz
                if player_inside {
                    ps.hp = 0.0;
                    ps.car = None;
                    ps.on_foot = true;
                    ps.pos = p;
                    ps.vel = Vec2::ZERO;
                } else if ps.dead.is_none() && vlen(ps.pos - p) < 8.0 {
                    ps.hp -= 70.0 * (1.0 - vlen(ps.pos - p) / 9.0);
                }
                if by_player {
                    ps.wanted = (ps.wanted + 0.8).min(5.0);
                }
                msgs.push("BOOM!", Color::srgb(1.0, 0.5, 0.1));
                cmd.entity(e).despawn_related::<Children>().despawn();
            }
        }
    }

    // pozar wokol eksplozji: obrazenia sasiednim autom (mozliwe reakcje lancuchowe)
    for (e, p, _by) in explosions {
        let targets: Vec<Entity> = q
            .iter()
            .filter(|(oe, _, opos, _, _)| *oe != e && vlen(opos.0 - p) < 9.0)
            .map(|(oe, _, _, _, _)| oe)
            .collect();
        for t in targets {
            if let Ok((_, mut chp, _, _, _)) = q.get_mut(t) {
                chp.hp -= 55.0;
            }
        }
    }
}

// ------------------------------------------------------------------ zarzadzanie populacja
pub fn traffic_manager(
    mut cmd: Commands,
    q: Query<(Entity, &Pos, &TrafficCar)>,
    ps: Res<PlayerState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut timers: ResMut<SpawnTimers>,
    gt: Res<GameTime>,
) {
    timers.traffic_cd -= gt.dt;
    let mut count = 0;
    let mut far: Vec<Entity> = vec![];
    for (e, p, _) in q.iter() {
        if vlen(p.0 - ps.pos) > 190.0 {
            far.push(e);
        } else {
            count += 1;
        }
    }
    for e in far {
        cmd.entity(e).despawn_related::<Children>().despawn();
    }
    if count < 10 && timers.traffic_cd <= 0.0 {
        timers.traffic_cd = 0.7;
        for _ in 0..10 {
            let (p, d, node) = random_road_point(&mut rng);
            let dist = vlen(p - ps.pos);
            if dist > 60.0 && dist < 140.0 {
                let kind = random_traffic_kind(&mut rng);
                let e = spawn_car(&mut cmd, &meshes, &mats, &mut rng, p, d.yaw(), kind);
                cmd.entity(e).insert(TrafficCar { node, dir: d, cruise: rng.r(9.5, 13.0) });
                break;
            }
        }
    }
}

pub fn police_manager(
    mut cmd: Commands,
    q: Query<(Entity, &Pos, &PoliceCar)>,
    ps: Res<PlayerState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut timers: ResMut<SpawnTimers>,
    gt: Res<GameTime>,
) {
    timers.cop_cd -= gt.dt;
    let mut count = 0;
    let mut despawn: Vec<Entity> = vec![];
    for (e, p, _) in q.iter() {
        let d = vlen(p.0 - ps.pos);
        if (ps.wanted < 0.5 && d > 55.0) || d > 170.0 {
            despawn.push(e);
        } else {
            count += 1;
        }
    }
    for e in despawn {
        if ps.car != Some(e) {
            cmd.entity(e).despawn_related::<Children>().despawn();
        }
    }
    let want = if ps.wanted >= 1.0 {
        ((ps.wanted - 0.01).ceil() as i32).clamp(1, 5)
    } else {
        0
    };
    if want > count && timers.cop_cd <= 0.0 {
        timers.cop_cd = 2.2;
        for _ in 0..12 {
            let (p, _, _) = random_road_point(&mut rng);
            let dist = vlen(p - ps.pos);
            if dist > 90.0 && dist < 150.0 {
                let yaw = yaw_to(ps.pos - p);
                let e = spawn_car(&mut cmd, &meshes, &mats, &mut rng, p, yaw, CarKind::Police);
                cmd.entity(e).insert(PoliceCar {
                    foot_spawned: false,
                    stuck: 0.0,
                    reverse: 0.0,
                    shoot_cd: 2.5,
                });
                break;
            }
        }
    }
}

// ------------------------------------------------------------------ sprzatanie
pub fn wreck_cleanup(mut cmd: Commands, mut q: Query<(Entity, &mut Wreck)>, gt: Res<GameTime>) {
    for (e, mut w) in q.iter_mut() {
        w.t -= gt.dt;
        if w.t <= 0.0 {
            cmd.entity(e).despawn_related::<Children>().despawn();
        }
    }
}

pub fn light_cleanup(mut cmd: Commands, mut q: Query<(Entity, &mut LightFlash)>, gt: Res<GameTime>) {
    for (e, mut l) in q.iter_mut() {
        l.t -= gt.dt;
        if l.t <= 0.0 {
            cmd.entity(e).despawn();
        }
    }
}
