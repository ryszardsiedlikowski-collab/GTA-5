// GTA 5: Rust City - gracz: ruch pieszo, kradziez aut, strzelanie, pociski, pickupy, smierc i kamera
use bevy::prelude::*;
use crate::util::*;
use crate::state::*;
use crate::city::{resolve_point, CityData};
use crate::cars::{Car, CarHp, PoliceCar, TrafficCar};
use crate::peds::{spawn_ped, Ped, PedKind, PedState, kill_ped};
use crate::missions::MissionState;

#[derive(Component)]
pub struct PlayerRoot;

#[derive(Component)]
pub struct MainCam;

// ------------------------------------------------------------------ ruch pieszo
pub fn player_foot_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut ps: ResMut<PlayerState>,
    city: Res<CityData>,
    q_cars: Query<(Entity, &Pos, &Yaw, &Velocity), With<Car>>,
    cam: Res<CamState>,
    gt: Res<GameTime>,
) {
    if !ps.on_foot || ps.dead.is_some() {
        return;
    }
    let dt = gt.dt;
    let f = forward(cam.yaw);
    let right = Vec2::new(-f.y, f.x);
    let mut mv = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        mv += f;
    }
    if keys.pressed(KeyCode::KeyS) {
        mv -= f;
    }
    if keys.pressed(KeyCode::KeyD) {
        mv += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        mv -= right;
    }
    let sprint = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let speed = if sprint { 9.5 } else { 6.0 };
    if vlen(mv) > 1e-4 {
        let mn = vnorm(mv);
        ps.pos += mn * speed * dt;
        ps.vel = mn * speed;
        ps.yaw = angle_lerp(ps.yaw, yaw_to(mn), (12.0 * dt).min(1.0));
    } else {
        ps.vel = Vec2::ZERO;
    }
    // budynki
    ps.pos = resolve_point(&city, ps.pos, 0.45);

    // auta: odpychanie + obrazenia przy najezdzaniu + wykrywanie "press E"
    let mut nearest = f32::MAX;
    for (_ce, cpos, cyaw, vel) in q_cars.iter() {
        let f2 = forward(cyaw.0);
        for probe in [cpos.0 + f2 * 1.35, cpos.0 - f2 * 1.35] {
            let d = vlen(ps.pos - probe);
            if d < 1.35 {
                let n = vnorm(ps.pos - probe);
                ps.pos += n * (1.35 - d);
                let sp = vlen(vel.0);
                if sp > 5.0 && ps.invuln <= 0.0 {
                    ps.hp -= (sp - 4.0) * 2.5 * dt;
                }
            }
        }
        let dc = vlen(cpos.0 - ps.pos);
        if dc < nearest {
            nearest = dc;
        }
    }
    ps.near_car = nearest < 3.8;

    ps.pos.x = ps.pos.x.clamp(1.5, CITY_W - 1.5);
    ps.pos.y = ps.pos.y.clamp(1.5, CITY_H - 1.5);
}

// ------------------------------------------------------------------ wejscie/wyjscie z auta (E)
pub fn enter_exit_system(
    mut cmd: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut ps: ResMut<PlayerState>,
    q_cars: Query<
        (
            Entity,
            &Pos,
            &Yaw,
            &Velocity,
            Option<&TrafficCar>,
            Option<&PoliceCar>,
        ),
        With<Car>,
    >,
    mut q_peds: Query<&mut Ped, With<Ped>>,
    city: Res<CityData>,
    mut msgs: ResMut<Msgs>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
) {
    if !keys.just_pressed(KeyCode::KeyE) || ps.dead.is_some() {
        return;
    }
    if ps.on_foot {
        // znajdz najblizsze auto
        let mut best: Option<Entity> = None;
        let mut bd = 3.8;
        for (ce, cpos, _, _, _, _) in q_cars.iter() {
            let d = vlen(cpos.0 - ps.pos);
            if d < bd {
                bd = d;
                best = Some(ce);
            }
        }
        if let Some(ce) = best {
            if let Ok((_, cpos, cyaw, _, is_traffic, is_police)) = q_cars.get(ce) {
                if is_traffic.is_some() {
                    cmd.entity(ce).remove::<TrafficCar>();
                    ps.wanted = (ps.wanted + 0.5).min(5.0);
                    msgs.push("You jacked a car! The cops are watching...", Color::srgb(1.0, 0.9, 0.3));
                    // kierowca ucieka
                    let f = forward(cyaw.0);
                    let right = Vec2::new(-f.y, f.x);
                    let ped_pos = resolve_point(&city, cpos.0 + right * 1.9, 0.4);
                    let pe = spawn_ped(&mut cmd, &meshes, &mats, &mut rng, ped_pos, PedKind::Civilian);
                    if let Ok(mut ped) = q_peds.get_mut(pe) {
                        ped.state = PedState::Flee { from: cpos.0 };
                    }
                }
                if is_police.is_some() {
                    cmd.entity(ce).remove::<PoliceCar>();
                    ps.wanted = (ps.wanted + 2.0).min(5.0);
                    msgs.push("You stole a POLICE car! +2 stars", Color::srgb(1.0, 0.3, 0.3));
                }
            }
            ps.car = Some(ce);
            ps.on_foot = false;
            ps.vel = Vec2::ZERO;
        }
    } else {
        let Some(ce) = ps.car else { return };
        if let Ok((_, cpos, cyaw, vel, _, _)) = q_cars.get(ce) {
            let sp = vlen(vel.0);
            if sp > 30.0 {
                msgs.push("Too fast to jump out! (slow down)", Color::srgb(1.0, 0.9, 0.3));
                return;
            }
            let f = forward(cyaw.0);
            let left = Vec2::new(f.y, -f.x);
            let exit = resolve_point(&city, cpos.0 + left * 2.2, 0.5);
            ps.pos = exit;
            ps.yaw = cyaw.0;
            ps.on_foot = true;
            ps.car = None;
            ps.vel = Vec2::ZERO;
            if sp > 10.0 {
                ps.hp -= (sp - 10.0) * 1.5;
                msgs.push("Ouch!", Color::srgb(1.0, 0.5, 0.2));
            }
        } else {
            ps.car = None;
            ps.on_foot = true;
        }
    }
}

// ------------------------------------------------------------------ strzelanie
pub fn shooting_system(
    mut cmd: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut ps: ResMut<PlayerState>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut q_peds: Query<(&mut Ped, &Pos), With<Ped>>,
    gt: Res<GameTime>,
    mut cam: ResMut<CamState>,
) {
    ps.fire_cd -= gt.dt;
    if !keys.pressed(KeyCode::Space) || ps.dead.is_some() || ps.fire_cd > 0.0 || ps.ammo <= 0 {
        return;
    }
    ps.fire_cd = 0.22;
    ps.ammo -= 1;
    let mut dir = forward(ps.yaw);
    let jitter = rng.r(-0.03, 0.03);
    let (s, c) = (jitter.sin(), jitter.cos());
    dir = Vec2::new(dir.x * c - dir.y * s, dir.x * s + dir.y * c);
    let from = Vec3::new(ps.pos.x + dir.x * 1.1, 1.2, ps.pos.y + dir.y * 1.1);
    let vel = Vec3::new(dir.x * 70.0, 0.0, dir.y * 70.0);
    spawn_bullet(&mut cmd, &meshes, &mats, from, vel, 34.0, true);
    spawn_particle(
        &mut cmd,
        &meshes,
        &mats,
        from,
        Vec3::new(dir.x * 3.0, 0.5, dir.y * 3.0),
        0.08,
        0.35,
        &mats.spark,
        0.0,
        0.0,
    );
    cam.shake = (cam.shake + 0.06).min(0.4);
    // panika wsrod mieszkanicow
    for (mut ped, ppos) in q_peds.iter_mut() {
        if ped.kind == PedKind::Civilian && vlen(ppos.0 - ps.pos) < 22.0 {
            ped.state = PedState::Flee { from: ps.pos };
        }
    }
}

// ------------------------------------------------------------------ pociski
pub fn bullets_system(
    mut cmd: Commands,
    mut q_b: Query<(Entity, &mut Transform, &mut Bullet)>,
    mut q_peds: Query<(Entity, &mut Ped, &Pos), With<Ped>>,
    mut q_cars: Query<(Entity, &Pos, &Yaw, &mut CarHp), With<Car>>,
    mut ps: ResMut<PlayerState>,
    city: Res<CityData>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    mut mission: ResMut<MissionState>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    for (e, mut t, mut b) in q_b.iter_mut() {
        b.life -= dt;
        if b.life <= 0.0 {
            cmd.entity(e).despawn();
            continue;
        }
        t.translation += b.vel * dt;
        let p = Vec2::new(t.translation.x, t.translation.z);
        let mut dead = false;

        // budynki
        for bld in city.blds.iter() {
            if point_in_bld(p, bld) && t.translation.y < bld.h {
                for _ in 0..3 {
                    spawn_particle(
                        &mut cmd,
                        &meshes,
                        &mats,
                        Vec3::new(p.x, t.translation.y, p.y),
                        Vec3::new(rng.r(-2.0, 2.0), rng.r(0.0, 2.0), rng.r(-2.0, 2.0)),
                        0.25,
                        0.12,
                        &mats.spark,
                        8.0,
                        0.0,
                    );
                }
                dead = true;
                break;
            }
        }
        if dead {
            cmd.entity(e).despawn();
            continue;
        }

        // piesi
        for (pe, mut ped, ppos) in q_peds.iter_mut() {
            if ped.hp <= 0.0 {
                continue;
            }
            if vlen(ppos.0 - p) < 0.6 && t.translation.y < 2.1 {
                ped.hp -= b.dmg;
                for _ in 0..3 {
                    spawn_particle(
                        &mut cmd,
                        &meshes,
                        &mats,
                        Vec3::new(p.x, 1.2, p.y),
                        Vec3::new(rng.r(-1.5, 1.5), rng.r(0.5, 2.0), rng.r(-1.5, 1.5)),
                        0.4,
                        0.12,
                        &mats.blood,
                        6.0,
                        0.0,
                    );
                }
                if ped.hp <= 0.0 {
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
                        b.by_player,
                        &mut ps,
                        &mut mission,
                    );
                    cmd.entity(pe).despawn_related::<Children>().despawn();
                }
                dead = true;
                break;
            }
        }
        if dead {
            cmd.entity(e).despawn();
            continue;
        }

        // auta
        for (ce, cpos, cyaw, mut chp) in q_cars.iter_mut() {
            let f = forward(cyaw.0);
            let mut hit = false;
            for probe in [cpos.0 + f * 1.35, cpos.0 - f * 1.35] {
                if vlen(probe - p) < 1.1 {
                    hit = true;
                }
            }
            if hit {
                chp.hp -= b.dmg;
                if b.by_player {
                    chp.by_player = true;
                }
                for _ in 0..2 {
                    spawn_particle(
                        &mut cmd,
                        &meshes,
                        &mats,
                        Vec3::new(p.x, 0.9, p.y),
                        Vec3::new(rng.r(-2.0, 2.0), rng.r(0.5, 2.0), rng.r(-2.0, 2.0)),
                        0.2,
                        0.12,
                        &mats.spark,
                        8.0,
                        0.0,
                    );
                }
                let _ = ce;
                dead = true;
                break;
            }
        }
        if dead {
            cmd.entity(e).despawn();
            continue;
        }

        // gracz (tylko na pieszo - w aucie pocisk trafia auto)
        if !b.by_player
            && ps.dead.is_none()
            && ps.invuln <= 0.0
            && ps.on_foot
            && vlen(ps.pos - p) < 0.7
            && t.translation.y < 2.2
        {
            ps.hp -= b.dmg;
            dead = true;
        }
        if dead {
            cmd.entity(e).despawn();
        }
    }
}

// ------------------------------------------------------------------ pickupy
pub fn pickups_system(
    mut cmd: Commands,
    mut q: Query<(Entity, &mut Transform, &mut Pickup)>,
    mut spots: ResMut<PickupSpots>,
    mut ps: ResMut<PlayerState>,
    mut msgs: ResMut<Msgs>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    // respawny na statycznych miejscach
    let mut respawn: Vec<(usize, Vec2, PickupKind)> = vec![];
    for (i, (pos, kind, timer)) in spots.spots.iter_mut().enumerate() {
        if let Some(t) = timer {
            *t -= dt;
            if *t <= 0.0 {
                *timer = None;
                respawn.push((i, *pos, *kind));
            }
        }
    }
    for (i, pos, kind) in respawn {
        let amount = match kind {
            PickupKind::Health => 50,
            PickupKind::Ammo => 60,
            _ => 0,
        };
        spawn_pickup(&mut cmd, &meshes, &mats, pos, kind, amount, None, Some(i));
    }

    for (e, mut t, mut pk) in q.iter_mut() {
        // animacja: obrot + pulsowanie
        t.rotate_y(2.0 * dt);
        t.translation.y = 0.8 + (gt.t * 2.0 + t.translation.x * 0.7).sin() * 0.15;
        // znikanie upuszczonych pieniedzy
        if let Some(l) = pk.life.as_mut() {
            *l -= dt;
            if *l <= 0.0 {
                cmd.entity(e).despawn_related::<Children>().despawn();
                continue;
            }
        }
        // podnoszenie
        let dist = vlen(Vec2::new(t.translation.x, t.translation.z) - ps.pos);
        if dist < 1.9 && ps.dead.is_none() {
            match pk.kind {
                PickupKind::Money => {
                    ps.money += pk.amount;
                    msgs.push(&format!("Picked up ${}", pk.amount), Color::srgb(0.5, 0.9, 0.3));
                }
                PickupKind::Health => {
                    ps.hp = (ps.hp + 50.0).min(100.0);
                    msgs.push("Health restored", Color::srgb(0.4, 1.0, 0.4));
                }
                PickupKind::Bribe => {
                    ps.wanted = (ps.wanted - 1.0).max(0.0);
                    msgs.push("Bribe: -1 wanted star", Color::srgb(1.0, 0.85, 0.2));
                }
                PickupKind::Ammo => {
                    ps.ammo += 60;
                    msgs.push("Ammo +60", Color::srgb(0.9, 0.9, 0.9));
                }
            }
            if let Some(s) = pk.spot {
                if let Some((_, _, tm)) = spots.spots.get_mut(s) {
                    *tm = Some(45.0);
                }
            }
            cmd.entity(e).despawn_related::<Children>().despawn();
        }
    }
}

// ------------------------------------------------------------------ smierc i odrodzenie
pub fn player_damage_system(
    mut ps: ResMut<PlayerState>,
    mut msgs: ResMut<Msgs>,
    gt: Res<GameTime>,
) {
    ps.invuln = (ps.invuln - gt.dt).max(0.0);
    if let Some(t) = ps.dead.as_mut() {
        *t += gt.dt;
        if *t > 3.0 {
            ps.dead = None;
            ps.pos = HOSPITAL_SPAWN;
            ps.hp = 100.0;
            ps.wanted = 0.0;
            ps.invuln = 3.0;
            ps.money = (ps.money - 200).max(0);
            ps.on_foot = true;
            ps.car = None;
            ps.vel = Vec2::ZERO;
            msgs.push("You woke up at the hospital. They took $200.", Color::srgb(0.9, 0.9, 0.9));
        }
    } else if ps.hp <= 0.0 {
        ps.hp = 0.0;
        ps.dead = Some(0.0);
        ps.wanted = 0.0;
        msgs.push("WASTED", Color::srgb(1.0, 0.2, 0.2));
    }
}

// ------------------------------------------------------------------ gwiazdki poszukiwania
pub fn wanted_system(
    mut ps: ResMut<PlayerState>,
    q_pol: Query<&Pos, With<PoliceCar>>,
    q_cops: Query<(&Pos, &Ped)>,
    gt: Res<GameTime>,
) {
    let mut nearest = f32::MAX;
    for p in q_pol.iter() {
        nearest = nearest.min(vlen(p.0 - ps.pos));
    }
    for (p, ped) in q_cops.iter() {
        if ped.kind == PedKind::Cop {
            nearest = nearest.min(vlen(p.0 - ps.pos));
        }
    }
    if ps.wanted < 0.01 {
        ps.hide_t = 0.0;
        return;
    }
    if nearest > 70.0 {
        ps.hide_t += gt.dt;
        if ps.hide_t > 8.0 {
            ps.wanted = (ps.wanted - 0.15 * gt.dt).max(0.0);
        }
    } else {
        ps.hide_t = 0.0;
    }
}

// ------------------------------------------------------------------ kamera (za plecami, GTA III style)
pub fn camera_system(
    mut q: Query<&mut Transform, With<MainCam>>,
    ps: Res<PlayerState>,
    city: Res<CityData>,
    mut cam: ResMut<CamState>,
    mut rng: ResMut<Rng>,
    keys: Res<ButtonInput<KeyCode>>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;
    let mut rot = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) {
        rot += 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        rot -= 1.0;
    }
    if rot != 0.0 {
        cam.yaw += rot * 2.2 * dt;
    } else if !ps.on_foot {
        cam.yaw = angle_lerp(cam.yaw, ps.yaw, (2.0 * dt).min(1.0));
    }

    let f = forward(cam.yaw);
    let mut target = Vec3::new(ps.pos.x - f.x * 9.5, 5.4, ps.pos.y - f.y * 9.5);
    // nie wchodz kamerom w budynki - podnies sie
    for s in [0.4, 0.7, 1.0] {
        let sample = Vec2::new(ps.pos.x - f.x * 9.5 * s, ps.pos.y - f.y * 9.5 * s);
        for b in city.blds.iter() {
            if point_in_bld(sample, b) {
                target.y = target.y.max(b.h + 2.6);
            }
        }
    }
    let k = 1.0 - (-10.0 * dt).exp();
    cam.pos = cam.pos.lerp(target, k);

    cam.shake = (cam.shake - 2.8 * dt).max(0.0);
    let shake_off = Vec3::new(rng.f() - 0.5, (rng.f() - 0.5) * 0.6, rng.f() - 0.5) * (cam.shake * 1.6);
    let look = Vec3::new(ps.pos.x, 1.6, ps.pos.y);
    if let Some(mut t) = q.iter_mut().next() {
        t.translation = cam.pos + shake_off;
        t.look_at(look + shake_off * 0.4, Vec3::Y);
    }
}

// ------------------------------------------------------------------ widok gracza (synchronizacja z zasobu)
pub fn player_visual_sync(
    mut q: Query<(&mut Transform, &mut Visibility), With<PlayerRoot>>,
    ps: Res<PlayerState>,
) {
    if let Some((mut t, mut v)) = q.iter_mut().next() {
        t.translation = Vec3::new(ps.pos.x, 0.0, ps.pos.y);
        t.rotation = Quat::from_rotation_y(ps.yaw);
        *v = if ps.on_foot && ps.dead.is_none() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

// ------------------------------------------------------------------ czasteczki
pub fn particles_system(
    mut cmd: Commands,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
    gt: Res<GameTime>,
) {
    for (e, mut t, mut p) in q.iter_mut() {
        p.life -= gt.dt;
        if p.life <= 0.0 {
            cmd.entity(e).despawn();
            continue;
        }
        t.translation += p.vel * gt.dt;
        p.vel.y -= p.grav * gt.dt;
        if p.grow > 0.0 {
            t.scale += Vec3::splat(p.grow * gt.dt);
        }
    }
}
