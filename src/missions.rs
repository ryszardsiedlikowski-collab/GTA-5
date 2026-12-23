// GTA 5: Rust City - misje z budek telefonicznych: dostawa, rampage, getaway
use bevy::prelude::*;
use crate::util::*;
use crate::state::*;
use crate::city::{resolve_point, CityData, PhoneRes, PhoneBeam};
use crate::peds::{spawn_ped, Ped, PedKind};

#[derive(Clone, Copy, PartialEq)]
pub enum MissionKind {
    Delivery,
    Rampage,
    Getaway,
}

pub struct ActiveMission {
    pub kind: MissionKind,
    pub time_left: f32,
    pub target: Vec2,
    pub need: i32,
    pub done: i32,
    pub reward: i32,
}

#[derive(Resource, Default)]
pub struct MissionState {
    pub active: Option<ActiveMission>,
    pub flash: Option<(String, f32, Color)>,
    pub beacon: Option<Entity>,
}

fn mission_cleanup(cmd: &mut Commands, ms: &mut MissionState, gang: Vec<Entity>) {
    for e in gang {
        cmd.entity(e).despawn_related::<Children>().despawn();
    }
    if let Some(b) = ms.beacon {
        cmd.entity(b).despawn_related::<Children>().despawn();
    }
    ms.beacon = None;
    ms.active = None;
}

pub fn mission_system(
    mut cmd: Commands,
    mut ms: ResMut<MissionState>,
    mut phone: ResMut<PhoneRes>,
    mut ps: ResMut<PlayerState>,
    city: Res<CityData>,
    meshes: Res<MeshLib>,
    mats: Res<MatLib>,
    mut rng: ResMut<Rng>,
    q_gang: Query<(Entity, &Ped), With<Ped>>,
    mut q_beam: Query<&mut Visibility, With<PhoneBeam>>,
    mut msgs: ResMut<Msgs>,
    gt: Res<GameTime>,
) {
    let dt = gt.dt;

    // widocznosc slupow swiatla nad budkami
    for i in 0..3 {
        let beam = phone.beams[i];
        let ringing = phone.ringing == Some(i);
        if let Ok(mut v) = q_beam.get_mut(beam) {
            *v = if ringing { Visibility::Visible } else { Visibility::Hidden };
        }
    }

    // telefon dzwoni -> przydzielenie misji
    if ms.active.is_none() {
        if phone.ringing.is_none() {
            phone.cooldown -= dt;
            if phone.cooldown <= 0.0 {
                phone.ringing = Some(rng.ri(0, 2) as usize);
                phone.ring_t = 15.0;
                msgs.push(
                    "A payphone is ringing! Look for the blue beam.",
                    Color::srgb(0.45, 0.8, 1.0),
                );
            }
        } else {
            phone.ring_t -= dt;
            let idx = phone.ringing.unwrap();
            if vlen(phone.pos[idx] - ps.pos) < 2.6 {
                // odbierz telefon = nowa misja
                phone.ringing = None;
                let kind = match rng.ri(0, 2) {
                    0 => MissionKind::Delivery,
                    1 => MissionKind::Rampage,
                    _ => MissionKind::Getaway,
                };
                let (am, text) = match kind {
                    MissionKind::Delivery => {
                        let mut target = ps.pos;
                        for _ in 0..40 {
                            let p = inter(rng.ri(0, GRID_W), rng.ri(0, GRID_H));
                            if vlen(p - ps.pos) > 150.0 {
                                target = p;
                                break;
                            }
                        }
                        (
                            ActiveMission {
                                kind,
                                time_left: 75.0,
                                target,
                                need: 1,
                                done: 0,
                                reward: 500,
                            },
                            "DELIVERY: bring any car to the yellow beacon. 75s. $500".to_string(),
                        )
                    }
                    MissionKind::Rampage => {
                        for _ in 0..12 {
                            let p = ps.pos + Vec2::new(rng.r(-28.0, 28.0), rng.r(-28.0, 28.0));
                            spawn_ped(&mut cmd, &meshes, &mats, &mut rng, resolve_point(&city, p, 0.45), PedKind::Gang);
                        }
                        (
                            ActiveMission {
                                kind,
                                time_left: 75.0,
                                target: Vec2::ZERO,
                                need: 12,
                                done: 0,
                                reward: 800,
                            },
                            "RAMPAGE: waste 12 gang members in 75s. They fight back! $800".to_string(),
                        )
                    }
                    MissionKind::Getaway => {
                        ps.wanted = 3.0;
                        (
                            ActiveMission {
                                kind,
                                time_left: 60.0,
                                target: Vec2::ZERO,
                                need: 1,
                                done: 0,
                                reward: 600,
                            },
                            "GETAWAY: shake the cops or survive 60 seconds! $600".to_string(),
                        )
                    }
                };
                if kind == MissionKind::Delivery {
                    let b = cmd
                        .spawn((
        Mesh3d(meshes.cyl.clone()),
        MeshMaterial3d(mats.beacon.clone()),
        Transform::from_xyz(am.target.x, 15.0, am.target.y)
                                .with_scale(Vec3::new(3.2, 30.0, 3.2)),
    ))
                        .id();
                    ms.beacon = Some(b);
                }
                ms.active = Some(am);
                msgs.push(&text, Color::srgb(1.0, 0.9, 0.3));
            } else if phone.ring_t <= 0.0 {
                phone.ringing = None;
                phone.cooldown = 8.0;
            }
        }
    }

    // przebieg aktywnej misji
    let mut outcome: Option<bool> = None;
    if let Some(am) = ms.active.as_mut() {
        am.time_left -= dt;
        match am.kind {
            MissionKind::Delivery => {
                if !ps.on_foot && vlen(ps.pos - am.target) < 7.0 && vlen(ps.vel) < 3.0 {
                    outcome = Some(true);
                }
            }
            MissionKind::Rampage => {
                if am.done >= am.need {
                    outcome = Some(true);
                }
            }
            MissionKind::Getaway => {
                if ps.wanted < 0.5 {
                    outcome = Some(true);
                }
            }
        }
        if outcome.is_none() && am.time_left <= 0.0 {
            outcome = Some(false);
        }
    }

    if let Some(ok) = outcome {
        let reward = ms.active.as_ref().map(|a| a.reward).unwrap_or(0);
        if ok {
            ps.money += reward;
            ms.flash = Some(("MISSION PASSED!".to_string(), 2.8, Color::srgb(0.3, 1.0, 0.3)));
            msgs.push(&format!("+${} earned", reward), Color::srgb(0.5, 0.9, 0.3));
        } else {
            ms.flash = Some(("MISSION FAILED".to_string(), 2.2, Color::srgb(1.0, 0.3, 0.3)));
        }
        let gang: Vec<Entity> = q_gang
            .iter()
            .filter(|(_, pd)| pd.kind == PedKind::Gang)
            .map(|(e, _)| e)
            .collect();
        mission_cleanup(&mut cmd, &mut ms, gang);
        phone.cooldown = 10.0;
    }

    // timer wielkiego napisu
    if let Some((_, t, _)) = ms.flash.as_mut() {
        *t -= dt;
        if *t <= 0.0 {
            ms.flash = None;
        }
    }
}
