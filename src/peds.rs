// GTA 5: Rust City - piesi: spacerujacy mieszkanicy, panika, policjanci piesi, gangi, zwloki
use bevy::prelude::*;
use std::f32::consts::TAU;
use crate::util::*;
use crate::state::*;
use crate::city::{resolve_point, CityData};
use crate::cars::Car;
use crate::missions::MissionState;

#[derive(Clone, Copy, PartialEq)]
pub enum PedKind {
    Civilian,
    Cop,
    Gang,
}

#[derive(Clone, Copy, PartialEq)]
pub enum PedState {
    Walk,
    Idle,
    Flee { from: Vec2 },
    Chase,
}

#[derive(Component)]
pub struct Ped {
    pub kind: PedKind,
    pub state: PedState,
    pub hp: f32,
    pub waypoint: Vec2,
    pub idle_t: f32,
    pub attack_cd: f32,
    pub shoot_cd: f32,
    pub speed: f32,
    pub shirt: Handle<StandardMaterial>,
}

// ------------------------------------------------------------------ spawner
pub fn spawn_ped(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    rng: &mut Rng,
    pos: Vec2,
    kind: PedKind,
) -> Entity {
    let shirt = match kind {
        PedKind::Cop => mats.cop.clone(),
        PedKind::Gang => mats.gang.clone(),
        PedKind::Civilian => mats.shirt[rng.ri(0, mats.shirt.len() as i32 - 1) as usize].clone(),
    };
    let skin = mats.skin[rng.ri(0, mats.skin.len() as i32 - 1) as usize].clone();
    let state = if kind == PedKind::Civilian {
        PedState::Walk
    } else {
        PedState::Chase
    };
    let mut root = cmd.spawn((
        Transform::from_xyz(pos.x, 0.0, pos.y),
        Visibility::default(),
    ));
    root.insert((
        Pos(pos),
        Yaw(0.0),
        Ped {
            kind,
            state,
            hp: 60.0,
            waypoint: random_sidewalk_point(rng),
            idle_t: 0.0,
            attack_cd: 0.0,
            shoot_cd: 1.0,
            speed: rng.r(1.5, 2.2),
            shirt: shirt.clone(),
        },
    ))
    .with_children(|p| {
        p.spawn((
        Mesh3d(meshes.capsule.clone()),
        MeshMaterial3d(shirt),
        Transform::from_xyz(0.0, 0.98, 0.0),
    ));
        p.spawn((
        Mesh3d(meshes.sphere.clone()),
        MeshMaterial3d(skin),
        Transform::from_xyz(0.0, 1.86, 0.0).with_scale(Vec3::splat(0.48)),
    ));
    });
    root.id()
}

// ------------------------------------------------------------------ smierc pieszego
pub fn kill_ped(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    rng: &mut Rng,
    pos: Vec2,
    kind: PedKind,
    shirt: &Handle<StandardMaterial>,
    by_player: bool,
    ps: &mut PlayerState,
    mission: &mut MissionState,
) {
    // zwloki
    cmd.spawn((
        Transform::from_xyz(pos.x, 0.0, pos.y)
            .with_rotation(Quat::from_rotation_y(rng.r(0.0, TAU))),
        Visibility::default(),
    ))
    .insert(Corpse { t: 20.0 })
    .with_children(|p| {
        p.spawn((
        Mesh3d(meshes.capsule.clone()),
        MeshMaterial3d(shirt.clone()),
        Transform::from_xyz(0.0, 0.35, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    ));
        p.spawn((
        Mesh3d(meshes.sphere.clone()),
        MeshMaterial3d(mats.skin[0].clone()),
        Transform::from_xyz(0.9, 0.28, 0.0).with_scale(Vec3::splat(0.48)),
    ));
    });
    // plama krwi
    cmd.spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.blood.clone()),
        Transform::from_xyz(pos.x, 0.02, pos.y).with_scale(Vec3::new(3.2, 0.02, 3.2)),
    ))
    .insert(Decal { t: 50.0 });

    match kind {
        PedKind::Civilian => {
            if by_player {
                ps.wanted = (ps.wanted + 0.7).min(5.0);
            }
            if rng.chance(0.45) {
                spawn_pickup(
                    cmd,
                    meshes,
                    mats,
                    pos + Vec2::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)),
                    PickupKind::Money,
                    rng.ri(20, 60),
                    Some(25.0),
                    None,
                );
            }
        }
        PedKind::Cop => {
            if by_player {
                ps.wanted = (ps.wanted + 1.5).min(5.0);
            }
        }
        PedKind::Gang => {
            if by_player {
                ps.wanted = (ps.wanted + 0.25).min(5.0);
            }
            if let Some(am) = mission.active.as_mut() {
                am.done += 1;
            }
        }
    }
}

// ------------------------------------------------------------------ utrzymanie populacji mieszkanicow
pub fn ped_manager(
    mut cmd: Commands,
    q: Query<(Entity, &Pos, &Ped)>,
    ps: Res<PlayerState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut timers: ResMut<SpawnTimers>,
    gt: Res<GameTime>,
) {
    timers.ped_cd -= gt.dt;
    let mut civilians = 0;
    let mut despawn: Vec<Entity> = vec![];
    for (e, p, ped) in q.iter() {
        if ped.kind == PedKind::Civilian {
            let d = vlen(p.0 - ps.pos);
            if d > 130.0 {
                despawn.push(e);
            } else {
                civilians += 1;
            }
        }
    }
    for e in despawn {
        cmd.entity(e).despawn_related::<Children>().despawn();
    }
    if civilians < 24 && timers.ped_cd <= 0.0 {
        timers.ped_cd = 0.4;
        for _ in 0..8 {
            let p = random_sidewalk_point(&mut rng);
            let d = vlen(p - ps.pos);
            if d > 45.0 && d < 100.0 {
                spawn_ped(&mut cmd, &meshes, &mats, &mut rng, p, PedKind::Civilian);
                break;
            }
        }
    }
}

// ------------------------------------------------------------------ AI pieszych
pub fn ped_update(
    mut cmd: Commands,
    mut q: Query<(Entity, &mut Ped, &mut Pos, &mut Yaw)>,
    mut ps: ResMut<PlayerState>,
    city: Res<CityData>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    for (e, mut ped, mut pos, mut yaw) in q.iter_mut() {
        ped.attack_cd -= dt;
        ped.shoot_cd -= dt;
        let to_p = ps.pos - pos.0;
        let dist = vlen(to_p);

        match ped.kind {
            PedKind::Cop => {
                if (ps.wanted < 0.5 && dist > 30.0) || dist > 120.0 {
                    cmd.entity(e).despawn_related::<Children>().despawn();
                    continue;
                }
                if ps.dead.is_none() && ps.wanted >= 0.5 {
                    if dist > 1.2 {
                        let dir = vnorm(to_p);
                        pos.0 += dir * 6.3 * dt;
                        yaw.0 = angle_lerp(yaw.0, yaw_to(dir), (10.0 * dt).min(1.0));
                    }
                    if dist < 27.0 && ped.shoot_cd <= 0.0 {
                        ped.shoot_cd = 1.1 + rng.f() * 0.6;
                        let from = Vec3::new(pos.0.x, 1.2, pos.0.y);
                        let to = Vec3::new(ps.pos.x, 1.1, ps.pos.y);
                        let mut dir = to - from;
                        dir.x += rng.r(-1.5, 1.5);
                        dir.z += rng.r(-1.5, 1.5);
                        let l = vlen(Vec2::new(dir.x, dir.z)).max(0.1);
                        dir = dir * (55.0 / l);
                        spawn_bullet(&mut cmd, &meshes, &mats, from, dir, 9.0, false);
                    }
                }
                pos.0 = resolve_point(&city, pos.0, 0.45);
            }
            PedKind::Gang => {
                if ps.dead.is_none() {
                    if dist > 1.3 {
                        let dir = vnorm(to_p);
                        pos.0 += dir * 5.0 * dt;
                        yaw.0 = angle_lerp(yaw.0, yaw_to(dir), (10.0 * dt).min(1.0));
                    } else if ped.attack_cd <= 0.0 {
                        ped.attack_cd = 0.9;
                        ps.hp -= 9.0;
                    }
                }
                pos.0 = resolve_point(&city, pos.0, 0.45);
            }
            PedKind::Civilian => {
                let st = ped.state;
                match st {
                    PedState::Walk => {
                        let dir = ped.waypoint - pos.0;
                        let d = vlen(dir);
                        if d < 1.0 {
                            if rng.chance(0.5) {
                                ped.state = PedState::Idle;
                                ped.idle_t = rng.r(1.0, 4.0);
                            } else {
                                ped.waypoint = random_sidewalk_point(&mut rng);
                            }
                        } else {
                            let dirn = dir / d;
                            pos.0 += dirn * ped.speed * dt;
                            yaw.0 = angle_lerp(yaw.0, yaw_to(dirn), (8.0 * dt).min(1.0));
                        }
                    }
                    PedState::Idle => {
                        ped.idle_t -= dt;
                        if ped.idle_t <= 0.0 {
                            ped.state = PedState::Walk;
                            ped.waypoint = random_sidewalk_point(&mut rng);
                        }
                    }
                    PedState::Flee { from } => {
                        let dir = vnorm(pos.0 - from);
                        pos.0 += dir * 5.5 * dt;
                        yaw.0 = angle_lerp(yaw.0, yaw_to(dir), (12.0 * dt).min(1.0));
                        if vlen(pos.0 - from) > 26.0 {
                            ped.state = PedState::Walk;
                            ped.waypoint = random_sidewalk_point(&mut rng);
                        }
                    }
                    PedState::Chase => {
                        ped.state = PedState::Walk; // mieszkaniec nie goni
                    }
                }
                pos.0 = resolve_point(&city, pos.0, 0.4);
                pos.0.x = pos.0.x.clamp(1.5, CITY_W - 1.5);
                pos.0.y = pos.0.y.clamp(1.5, CITY_H - 1.5);
            }
        }
    }
}

// ------------------------------------------------------------------ przejezdzanie pieszych (faza 1: skan)
pub fn car_vs_peds_scan(
    q_cars: Query<(Entity, &Pos, &Yaw, &Velocity), With<Car>>,
    q_peds: Query<(Entity, &Ped, &Pos), With<Ped>>,
    ps: Res<PlayerState>,
    mut pending: ResMut<PendingPeds>,
) {
    pending.kills.clear();
    pending.pushes.clear();
    for (ce, cpos, cyaw, vel) in q_cars.iter() {
        let sp = vlen(vel.0);
        if sp < 5.0 {
            continue;
        }
        let by_player = ps.car == Some(ce);
        let f = forward(cyaw.0);
        for probe in [cpos.0 + f * 1.35, cpos.0 - f * 1.35] {
            for (pe, ped, ppos) in q_peds.iter() {
                if ped.hp <= 0.0 {
                    continue;
                }
                if vlen(ppos.0 - probe) < 1.35 {
                    if sp > 8.0 {
                        if !pending.kills.iter().any(|k| k.0 == pe) {
                            pending
                                .kills
                                .push((pe, ppos.0, ped.kind, ped.shirt.clone(), by_player));
                        }
                    } else if !pending.pushes.iter().any(|p| p.0 == pe) {
                        let away = vnorm(ppos.0 - cpos.0);
                        pending.pushes.push((pe, away * 0.6, cpos.0));
                    }
                }
            }
        }
    }
}

// faza 2: wykonanie (rozdzielone, zeby uniknac konfliktow zapytan)
pub fn car_vs_peds_apply(
    mut cmd: Commands,
    mut q_peds: Query<(Entity, &mut Ped, &mut Pos), With<Ped>>,
    mut pending: ResMut<PendingPeds>,
    mut ps: ResMut<PlayerState>,
    mut mission: ResMut<MissionState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
) {
    let kills: Vec<(Entity, Vec2, PedKind, Handle<StandardMaterial>, bool)> = pending.kills.drain(..).collect();
    for (pe, pos, kind, shirt, by_player) in kills {
        kill_ped(
            &mut cmd,
            &meshes,
            &mats,
            &mut rng,
            pos,
            kind,
            &shirt,
            by_player,
            &mut ps,
            &mut mission,
        );
        cmd.entity(pe).despawn_related::<Children>().despawn();
    }
    let pushes: Vec<(Entity, Vec2, Vec2)> = pending.pushes.drain(..).collect();
    for (pe, push, from) in pushes {
        if let Ok((_, mut ped, mut ppos)) = q_peds.get_mut(pe) {
            ppos.0 += push;
            if ped.kind == PedKind::Civilian {
                ped.state = PedState::Flee { from };
            }
        }
    }
}

// ------------------------------------------------------------------ sprzatanie zwlok i plam
pub fn corpse_cleanup(mut cmd: Commands, mut q: Query<(Entity, &mut Corpse)>, gt: Res<GameTime>) {
    for (e, mut c) in q.iter_mut() {
        c.t -= gt.dt;
        if c.t <= 0.0 {
            cmd.entity(e).despawn_related::<Children>().despawn();
        }
    }
}

pub fn decal_cleanup(mut cmd: Commands, mut q: Query<(Entity, &mut Decal)>, gt: Res<GameTime>) {
    for (e, mut d) in q.iter_mut() {
        d.t -= gt.dt;
        if d.t <= 0.0 {
            cmd.entity(e).despawn_related::<Children>().despawn();
        }
    }
}
