// GTA 5: Rust City - proceduralne miasto: jezdnie, kwartaly, budynki, parki, szpital, budki telefoniczne, zaparkowane auta
use bevy::prelude::*;
use std::f32::consts::PI;
use crate::util::*;
use crate::state::*;
use crate::cars::{spawn_car, CarKind};

#[derive(Resource, Default)]
pub struct CityData {
    pub blds: Vec<Bld>, // AABB budynkow (do kolizji i pociskow)
    pub hospital: Vec2,
}

#[derive(Component)]
pub struct PhoneBeam; // slup swiatla nad dzwoniaca budka

#[derive(Resource)]
pub struct PhoneRes {
    pub pos: [Vec2; 3],
    pub beams: [Entity; 3],
    pub ringing: Option<usize>,
    pub ring_t: f32,
    pub cooldown: f32,
}

// wypycha punkt z budynkow (do spawnu postaci i wychodzenia z auta)
pub fn resolve_point(city: &CityData, p: Vec2, r: f32) -> Vec2 {
    let mut p = p;
    for _ in 0..3 {
        let mut pushed = false;
        for b in city.blds.iter() {
            if let Some(push) = circle_bld(p, r, b) {
                p += push;
                pushed = true;
            }
        }
        if !pushed {
            break;
        }
    }
    p
}

pub fn is_park(i: i32, j: i32) -> bool {
    (i + j * 3) % 7 == 4
}

pub fn setup_world(
    mut cmd: Commands,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
) {
    let mut city = CityData::default();
    city.hospital = HOSPITAL_SPAWN;

    // ziemia (asfalt na calym obszarze - jezdnie to przerwy miedzy kwartalami)
    cmd.spawn((
        Mesh3d(meshes.plane.clone()),
        MeshMaterial3d(mats.ground.clone()),
        Transform::from_xyz(CITY_W / 2.0, -0.08, CITY_H / 2.0),
    ));

    // kwartaly: plyta chodnika + budynki / park / szpital
    for i in 0..GRID_W {
        for j in 0..GRID_H {
            let c = inter(i, j) + Vec2::splat(BLOCK / 2.0);
            let hospital = i == 1 && j == 1;
            let park = is_park(i, j);

            cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(if park { mats.grass.clone() } else { mats.slab.clone() }),
        Transform::from_xyz(c.x, 0.09, c.y)
                    .with_scale(Vec3::new(BLOCK - ROAD_W, 0.18, BLOCK - ROAD_W)),
    ));

            if hospital {
                cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.hosp.clone()),
        Transform::from_xyz(c.x, 6.2, c.y).with_scale(Vec3::new(26.0, 12.0, 20.0)),
    ));
                // czerwony krzyz na dachu
                cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.cross.clone()),
        Transform::from_xyz(c.x, 12.6, c.y).with_scale(Vec3::new(7.0, 0.7, 2.0)),
    ));
                cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.cross.clone()),
        Transform::from_xyz(c.x, 12.6, c.y).with_scale(Vec3::new(2.0, 0.7, 7.0)),
    ));
                city.blds.push(Bld {
                    min: Vec2::new(c.x - 13.0, c.y - 10.0),
                    max: Vec2::new(c.x + 13.0, c.y + 10.0),
                    h: 12.0,
                });
            } else if park {
                for _ in 0..rng.ri(5, 8) {
                    let tp = c + Vec2::new(rng.r(-13.0, 13.0), rng.r(-13.0, 13.0));
                    let th = rng.r(2.0, 3.2);
                    cmd.spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.trunk.clone()),
        Transform::from_xyz(tp.x, th / 2.0 + 0.18, tp.y)
                            .with_scale(Vec3::new(0.36, th, 0.36)),
    ));
                    cmd.spawn((
        Mesh3d(meshes.sphere.clone()),
        MeshMaterial3d(mats.leaf.clone()),
        Transform::from_xyz(tp.x, th + 1.1, tp.y)
                            .with_scale(Vec3::splat(rng.r(2.8, 4.2))),
    ));
                    city.blds.push(Bld {
                        min: tp - Vec2::splat(0.5),
                        max: tp + Vec2::splat(0.5),
                        h: 3.0,
                    });
                }
            } else {
                if rng.chance(0.45) {
                    for half in 0..2 {
                        let w = rng.r(10.0, 12.5);
                        let d = rng.r(18.0, 26.0);
                        let h = rng.r(8.0, 26.0);
                        let bc = c + Vec2::new((half as f32 - 0.5) * 13.5, 0.0)
                            + Vec2::new(rng.r(-1.0, 1.0), rng.r(-1.5, 1.5));
                        spawn_building(&mut cmd, &meshes, &mats, &mut rng, &mut city, bc, w, d, h);
                    }
                } else {
                    let w = rng.r(16.0, 26.0);
                    let d = rng.r(16.0, 26.0);
                    let h = rng.r(10.0, 40.0);
                    let bc = c + Vec2::new(rng.r(-2.0, 2.0), rng.r(-2.0, 2.0));
                    spawn_building(&mut cmd, &meshes, &mats, &mut rng, &mut city, bc, w, d, h);
                }
            }
        }
    }

    // przerywane linie srodkowe na jezdniach
    for i in 0..=GRID_W {
        let x = i as f32 * BLOCK;
        let mut z = 4.0;
        while z < CITY_H - 4.0 {
            if ((z / BLOCK).round() * BLOCK - z).abs() > 11.0 {
                cmd.spawn((
        Mesh3d(meshes.dash_v.clone()),
        MeshMaterial3d(mats.line.clone()),
        Transform::from_xyz(x, 0.015, z),
    ));
            }
            z += 8.0;
        }
    }
    for j in 0..=GRID_H {
        let z = j as f32 * BLOCK;
        let mut x = 4.0;
        while x < CITY_W - 4.0 {
            if ((x / BLOCK).round() * BLOCK - x).abs() > 11.0 {
                cmd.spawn((
        Mesh3d(meshes.dash_h.clone()),
        MeshMaterial3d(mats.line.clone()),
        Transform::from_xyz(x, 0.015, z),
    ));
            }
            x += 8.0;
        }
    }

    // budki telefoniczne (zrodla misji) + niebieskie slupy swiatla
    let phone_cells = [(8i32, 1i32), (1, 6), (5, 4)];
    let mut pos = [Vec2::ZERO; 3];
    let mut beams = [Entity::PLACEHOLDER; 3];
    for (k, (i, j)) in phone_cells.iter().enumerate() {
        let p = inter(*i, *j) + Vec2::new(9.5, 9.5);
        pos[k] = p;
        cmd.spawn((
        Transform::from_xyz(p.x, 0.18, p.y),
        Visibility::default(),
    ))
        .with_children(|b| {
            b.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.phone.clone()),
        Transform::from_xyz(0.0, 1.3, 0.0).with_scale(Vec3::new(1.1, 2.6, 1.1)),
    ));
        });
        beams[k] = cmd
            .spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.beacon_blue.clone()),
        Transform::from_xyz(p.x, 15.0, p.y).with_scale(Vec3::new(3.0, 30.0, 3.0)),
    ))
            .insert(PhoneBeam)
            .id();
    }

    // zaparkowane auta: 2 przy szpitalu (na start) + losowe przy kraweznikach
    spawn_car(&mut cmd, &meshes, &mats, &mut rng, Vec2::new(62.0, 89.5), 0.0, CarKind::Sedan);
    spawn_car(&mut cmd, &meshes, &mats, &mut rng, Vec2::new(68.0, 89.5), 0.0, CarKind::Sports);
    for _ in 0..14 {
        if rng.chance(0.5) {
            let i = rng.ri(0, GRID_W);
            let j = rng.ri(0, GRID_H - 1);
            let x = i as f32 * BLOCK + if rng.chance(0.5) { 6.6 } else { -6.6 };
            let z = j as f32 * BLOCK + rng.r(14.0, 34.0);
            let yaw = if rng.chance(0.5) { Dir::N.yaw() } else { Dir::S.yaw() };
            let kind = pick_kind(&mut rng);
            spawn_car(&mut cmd, &meshes, &mats, &mut rng, Vec2::new(x, z), yaw, kind);
        } else {
            let j = rng.ri(0, GRID_H);
            let i = rng.ri(0, GRID_W - 1);
            let z = j as f32 * BLOCK + if rng.chance(0.5) { 6.6 } else { -6.6 };
            let x = i as f32 * BLOCK + rng.r(14.0, 34.0);
            let yaw = if rng.chance(0.5) { 0.0 } else { PI };
            let kind = pick_kind(&mut rng);
            spawn_car(&mut cmd, &meshes, &mats, &mut rng, Vec2::new(x, z), yaw, kind);
        }
    }

    // statyczne pickupy: lapowki, apteczki, amunicja
    let mut spots = PickupSpots::default();
    for cell in [(3, 3), (7, 2), (2, 6), (8, 6)] {
        let p = inter(cell.0, cell.1) + Vec2::new(10.0, 10.0);
        spots.spots.push((p, PickupKind::Bribe, None));
        let idx = spots.spots.len() - 1;
        spawn_pickup(&mut cmd, &meshes, &mats, p, PickupKind::Bribe, 0, None, Some(idx));
    }
    for cell in [(1, 2), (9, 7)] {
        let p = inter(cell.0, cell.1) + Vec2::new(10.0, 10.0);
        spots.spots.push((p, PickupKind::Health, None));
        let idx = spots.spots.len() - 1;
        spawn_pickup(&mut cmd, &meshes, &mats, p, PickupKind::Health, 50, None, Some(idx));
    }
    for cell in [(4, 5), (6, 1), (2, 4)] {
        let p = inter(cell.0, cell.1) + Vec2::new(24.0, 24.0);
        spots.spots.push((p, PickupKind::Ammo, None));
        let idx = spots.spots.len() - 1;
        spawn_pickup(&mut cmd, &meshes, &mats, p, PickupKind::Ammo, 60, None, Some(idx));
    }

    cmd.insert_resource(spots);
    cmd.insert_resource(PhoneRes {
        pos,
        beams,
        ringing: None,
        ring_t: 0.0,
        cooldown: 4.0,
    });
    cmd.insert_resource(city);
}

fn pick_kind(rng: &mut Rng) -> CarKind {
    match rng.ri(0, 4) {
        0 => CarKind::Sedan,
        1 => CarKind::Taxi,
        2 => CarKind::Van,
        _ => CarKind::Sedan,
    }
}

fn spawn_building(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    rng: &mut Rng,
    city: &mut CityData,
    c: Vec2,
    w: f32,
    d: f32,
    h: f32,
) {
    let mat = mats.bld[rng.ri(0, mats.bld.len() as i32 - 1) as usize].clone();
    cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mat),
        Transform::from_xyz(c.x, h / 2.0 + 0.18, c.y).with_scale(Vec3::new(w, h, d)),
    ));
    // gzyms na dachu
    cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.trim.clone()),
        Transform::from_xyz(c.x, h + 0.35, c.y).with_scale(Vec3::new(w + 0.8, 0.6, d + 0.8)),
    ));
    // pasy okien (przod/tyl) dla wysokszych budynkow
    if h > 14.0 {
        let floors = (h / 6.0) as i32;
        for f in 1..=floors {
            let y = f as f32 * 5.5 + 0.18;
            if y > h - 2.0 {
                break;
            }
            for sz in [-1.0, 1.0] {
                cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.window.clone()),
        Transform::from_xyz(c.x, y, c.y + sz * (d / 2.0 + 0.06))
                        .with_scale(Vec3::new(w - 1.2, 1.1, 0.12)),
    ));
            }
        }
    }
    city.blds.push(Bld {
        min: Vec2::new(c.x - w / 2.0, c.y - d / 2.0),
        max: Vec2::new(c.x + w / 2.0, c.y + d / 2.0),
        h,
    });
}
