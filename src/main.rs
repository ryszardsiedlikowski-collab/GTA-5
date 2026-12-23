// GTA 5: Rust City - fanowski homage GTA w 3D (Bevy).
// Miasto, kradziez aut, policja z 5 gwiazdkami, misje z budek telefonicznych.
mod cars;
mod city;
mod missions;
mod peds;
mod player;
mod state;
mod util;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use cars::*;
use city::{setup_world, PhoneRes};
use missions::{mission_system, MissionState};
use peds::*;
use player::*;
use state::*;
use util::*;

#[derive(Component)]
pub struct UiCell {
    pub role: Role,
}

pub enum Role {
    Star(usize),
    HealthFg,
    MapBlock { center: Vec2 },
    MapDot(MapTarget),
    MapPlayer,
}

pub enum MapTarget {
    Police(usize),
    Gang(usize),
    Phone(usize),
    Mission,
    Bribe(usize),
}

#[derive(Resource)]
pub struct HudRes {
    pub money: Entity,
    pub hint: Entity,
    pub ammo: Entity,
    pub timer: Entity,
    pub mission: Entity,
    pub prompt: Entity,
    pub msgs: [Entity; 4],
    pub big: Entity,
}

const STAR_FILLED: Color = Color::srgb(1.0, 0.84, 0.0);
const STAR_EMPTY: Color = Color::srgb(0.13, 0.13, 0.15);
const MAP_SCALE: f32 = 1.4; // piksele UI na metr swiata
const MAP_W: f32 = 240.0;
const MAP_H: f32 = 180.0;

fn map_xy(world: Vec2, player: Vec2) -> (f32, f32) {
    (
        MAP_W / 2.0 + (world.x - player.x) * MAP_SCALE,
        MAP_H / 2.0 + (world.y - player.y) * MAP_SCALE,
    )
}

fn main() {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "GTA 5 - Rust City (fan demo)".to_string(),
                resolution: WindowResolution::new(1600, 900),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.52, 0.72, 0.92)))
        .insert_resource(Rng::new(seed))
        .insert_resource(PlayerState::default())
        .insert_resource(CamState::default())
        .insert_resource(GameTime::default())
        .insert_resource(SirenPhase(0.0))
        .insert_resource(SpawnTimers {
            traffic_cd: 0.0,
            cop_cd: 0.0,
            ped_cd: 0.0,
        })
        .insert_resource(Msgs { items: vec![] })
        .insert_resource(PickupSpots::default())
        .insert_resource(Obstacles::default())
        .insert_resource(PendingPeds::default())
        .insert_resource(MissionState::default())
        .add_systems(
            Startup,
            (setup_assets, setup_world, setup_player, setup_camera, setup_hud).chain(),
        )
        .add_systems(
            Update,
            (
                (
                    game_time_system,
                    ped_snapshot,
                    player_foot_system,
                    enter_exit_system,
                    shooting_system,
                    player_drive_system,
                    traffic_system,
                    police_system,
                    car_building_system,
                    car_car_system,
                    car_vs_peds_scan,
                    car_hp_system,
                )
                    .chain(),
                (
                    car_vs_peds_apply,
                    ped_manager,
                    ped_update,
                    bullets_system,
                    pickups_system,
                    player_damage_system,
                    wanted_system,
                    mission_system,
                    traffic_manager,
                    police_manager,
                    siren_flash_system,
                    wreck_cleanup,
                    light_cleanup,
                    decal_cleanup,
                    corpse_cleanup,
                )
                    .chain(),
                (
                    sync_transforms,
                    player_visual_sync,
                    particles_system,
                    camera_system,
                    hud_system,
                    exit_system,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
}

// ------------------------------------------------------------------ startup
fn setup_assets(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mesh_lib = MeshLib {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        plane: meshes.add(Plane3d::new(Vec3::Y, Vec2::new(350.0, 350.0))),
        cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        capsule: meshes.add(Capsule3d::new(0.35, 0.9)),
        dash_v: meshes.add(Cuboid::new(0.35, 0.03, 3.0)),
        dash_h: meshes.add(Cuboid::new(3.0, 0.03, 0.35)),
    };

    let mat_lib = MatLib {
        ground: mat(&mut mats, 0.16, 0.16, 0.17),
        slab: mat(&mut mats, 0.42, 0.42, 0.45),
        grass: mat(&mut mats, 0.22, 0.4, 0.2),
        line: mat(&mut mats, 0.75, 0.72, 0.55),
        bld: vec![
            mat(&mut mats, 0.55, 0.36, 0.3),
            mat(&mut mats, 0.6, 0.55, 0.48),
            mat(&mut mats, 0.35, 0.38, 0.45),
            mat(&mut mats, 0.45, 0.4, 0.34),
            mat(&mut mats, 0.52, 0.48, 0.55),
            mat(&mut mats, 0.38, 0.3, 0.28),
            mat(&mut mats, 0.62, 0.6, 0.52),
        ],
        window: mat(&mut mats, 0.1, 0.14, 0.2),
        trim: mat(&mut mats, 0.25, 0.25, 0.28),
        trunk: mat(&mut mats, 0.35, 0.25, 0.18),
        leaf: mat(&mut mats, 0.16, 0.38, 0.15),
        hosp: mat(&mut mats, 0.92, 0.92, 0.95),
        cross: emat(&mut mats, 0.9, 0.1, 0.1),
        phone: mat(&mut mats, 0.15, 0.25, 0.45),
        beacon_blue: mats.add(StandardMaterial {
            base_color: Color::srgba(0.35, 0.65, 1.0, 0.45),
            emissive: Color::srgb(0.2, 0.5, 1.0).into(),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        beacon: mats.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.85, 0.25, 0.35),
            emissive: Color::srgb(1.0, 0.8, 0.2).into(),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        car_body: vec![
            mat(&mut mats, 0.75, 0.12, 0.12),
            mat(&mut mats, 0.15, 0.35, 0.65),
            mat(&mut mats, 0.85, 0.82, 0.78),
            mat(&mut mats, 0.2, 0.55, 0.3),
            mat(&mut mats, 0.25, 0.25, 0.28),
            mat(&mut mats, 0.7, 0.45, 0.1),
        ],
        taxi: mat(&mut mats, 0.95, 0.75, 0.05),
        van: mat(&mut mats, 0.65, 0.62, 0.55),
        sports: mat(&mut mats, 0.9, 0.15, 0.25),
        police_w: mat(&mut mats, 0.92, 0.92, 0.95),
        police_b: mat(&mut mats, 0.08, 0.08, 0.1),
        glass: mat(&mut mats, 0.15, 0.2, 0.28),
        wheel: mat(&mut mats, 0.08, 0.08, 0.08),
        lamp: emat(&mut mats, 1.0, 0.95, 0.75),
        tail: emat(&mut mats, 0.9, 0.1, 0.1),
        siren_r: emat(&mut mats, 1.0, 0.05, 0.05),
        siren_b: emat(&mut mats, 0.05, 0.2, 1.0),
        skin: vec![mat(&mut mats, 0.85, 0.65, 0.5), mat(&mut mats, 0.65, 0.45, 0.32), mat(&mut mats, 0.45, 0.3, 0.22)],
        shirt: vec![
            mat(&mut mats, 0.7, 0.2, 0.2),
            mat(&mut mats, 0.2, 0.5, 0.7),
            mat(&mut mats, 0.8, 0.7, 0.25),
            mat(&mut mats, 0.4, 0.65, 0.35),
            mat(&mut mats, 0.6, 0.3, 0.6),
            mat(&mut mats, 0.9, 0.85, 0.8),
            mat(&mut mats, 0.3, 0.35, 0.45),
        ],
        cop: mat(&mut mats, 0.1, 0.2, 0.45),
        gang: mat(&mut mats, 0.75, 0.1, 0.1),
        jacket: mat(&mut mats, 0.1, 0.55, 0.55),
        blood: mat(&mut mats, 0.45, 0.03, 0.03),
        scorch: mat(&mut mats, 0.05, 0.05, 0.05),
        wreck: mat(&mut mats, 0.1, 0.1, 0.1),
        bullet: emat(&mut mats, 1.0, 0.9, 0.3),
        smoke: mat(&mut mats, 0.35, 0.35, 0.38),
        fire: emat(&mut mats, 1.0, 0.45, 0.05),
        spark: emat(&mut mats, 1.0, 0.85, 0.2),
        pk_money: emat(&mut mats, 0.1, 0.9, 0.2),
        pk_health: emat(&mut mats, 0.9, 0.15, 0.15),
        pk_bribe: emat(&mut mats, 1.0, 0.85, 0.1),
        pk_ammo: mat(&mut mats, 0.55, 0.55, 0.6),
    };

    cmd.insert_resource(mesh_lib);
    cmd.insert_resource(mat_lib);
}

fn mat(mats: &mut Assets<StandardMaterial>, r: f32, g: f32, b: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(r, g, b),
        ..default()
    })
}

fn emat(mats: &mut Assets<StandardMaterial>, r: f32, g: f32, b: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(r, g, b),
        emissive: Color::srgb(r, g, b).into(),
        ..default()
    })
}

fn setup_player(mut cmd: Commands, meshes: Res<MeshLib>, mats: Res<MatLib>) {
    let p = PlayerState::default();
    cmd.spawn((
        Transform::from_xyz(p.pos.x, 0.0, p.pos.y),
        Visibility::default(),
    ))
    .insert(PlayerRoot)
    .with_children(|c| {
        c.spawn((
        Mesh3d(meshes.capsule.clone()),
        MeshMaterial3d(mats.jacket.clone()),
        Transform::from_xyz(0.0, 0.98, 0.0),
    ));
        c.spawn((
        Mesh3d(meshes.sphere.clone()),
        MeshMaterial3d(mats.skin[0].clone()),
        Transform::from_xyz(0.0, 1.86, 0.0).with_scale(Vec3::splat(0.48)),
    ));
    });
}

fn setup_camera(mut cmd: Commands) {
    let mut t = Transform::from_xyz(HOSPITAL_SPAWN.x, 5.4, HOSPITAL_SPAWN.y - 9.5);
    t.look_at(Vec3::new(HOSPITAL_SPAWN.x, 1.6, HOSPITAL_SPAWN.y), Vec3::Y);
    cmd.spawn((
        Camera3d::default(),
        t,
        IsDefaultUiCamera,
        AmbientLight {
            color: Color::srgb(0.95, 0.97, 1.0),
            brightness: 150.0,
            ..default()
        },
    ))
    .insert(MainCam);

    let mut sun = Transform::from_xyz(60.0, 90.0, 40.0);
    sun.look_at(Vec3::ZERO, Vec3::Y);
    cmd.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            illuminance: 18000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        sun,
    ));
}

// ------------------------------------------------------------------ HUD
fn hud_text(
    cmd: &mut Commands,
    val: &str,
    size: f32,
    color: Color,
    left: f32,
    top: f32,
    center: bool,
) -> Entity {
    let node = if center {
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(top),
            width: Val::Px(1600.0),
            ..default()
        }
    } else {
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            ..default()
        }
    };
    cmd.spawn((
        Text::new(val.to_string()),
        TextFont {
            font_size: FontSize::from(size),
            ..default()
        },
        TextColor(color),
        if center {
            TextLayout::justify(Justify::Center)
        } else {
            TextLayout::default()
        },
        node,
    ))
    .id()
}

fn hud_cell(
    cmd: &mut Commands,
    color: Color,
    w: f32,
    h: f32,
    left: f32,
    top: f32,
    role: Role,
) -> Entity {
    cmd.spawn((
        cell_style(w, h, left, top),
        BackgroundColor(color),
        UiCell { role },
    ))
    .id()
}

// pomocniczy spawner komorki mapy (dzyla i w Dzieciach kontenera)
fn cell_style(w: f32, h: f32, left: f32, top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn setup_hud(mut cmd: Commands) {
    // teksty
    let money = hud_text(&mut cmd, "$500", 34.0, Color::srgb(0.5, 0.9, 0.2), 16.0, 10.0, false);
    let hint = hud_text(
        &mut cmd,
        "WASD move | SPACE shoot | E enter/exit car | SHIFT sprint/handbrake | ARROWS camera | ESC quit",
        15.0,
        Color::srgb(0.75, 0.78, 0.82),
        16.0,
        52.0,
        false,
    );
    let ammo = hud_text(&mut cmd, "PISTOL 48", 26.0, Color::srgb(0.95, 0.95, 0.95), 1380.0, 46.0, true);
    let timer = hud_text(&mut cmd, "", 40.0, Color::srgb(1.0, 0.9, 0.3), 0.0, 10.0, true);
    let mission = hud_text(&mut cmd, "", 24.0, Color::srgb(1.0, 0.9, 0.4), 0.0, 790.0, true);
    let prompt = hud_text(&mut cmd, "", 22.0, Color::srgb(1.0, 0.95, 0.6), 0.0, 830.0, true);
    let big = hud_text(&mut cmd, "", 90.0, Color::srgb(1.0, 0.2, 0.2), 0.0, 380.0, true);
    let mut msgs = [Entity::PLACEHOLDER; 4];
    for (i, e) in msgs.iter_mut().enumerate() {
        *e = hud_text(
            &mut cmd,
            "",
            22.0,
            Color::srgb(0.95, 0.95, 0.95),
            16.0,
            600.0 + i as f32 * 27.0,
            false,
        );
    }

    // gwiazdki poszukiwania (top-right)
    for i in 0..5 {
        hud_cell(
            &mut cmd,
            STAR_EMPTY,
            26.0,
            26.0,
            1600.0 - 146.0 + i as f32 * 32.0,
            12.0,
            Role::Star(i),
        );
    }

    // pasek zdrowia
    cmd.spawn((
        cell_style(224.0, 16.0, 16.0, 66.0),
        BackgroundColor(Color::srgb(0.1, 0.1, 0.12)),
    ));
    hud_cell(
        &mut cmd,
        Color::srgb(0.85, 0.15, 0.15),
        220.0,
        12.0,
        18.0,
        68.0,
        Role::HealthFg,
    );

    // minimapa (kontener + kwartaly + kropki)
    let mut map = cmd.spawn((
        cell_style(MAP_W, MAP_H, 16.0, 900.0 - 16.0 - MAP_H),
        BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.92)),
    ));
    map.with_children(|p| {
        let bs = (BLOCK - ROAD_W) * MAP_SCALE;
        for i in 0..GRID_W {
            for j in 0..GRID_H {
                let center = inter(i, j) + Vec2::splat(BLOCK / 2.0);
                let color = if i == 1 && j == 1 {
                    Color::srgb(0.85, 0.9, 0.95)
                } else if city::is_park(i, j) {
                    Color::srgb(0.2, 0.45, 0.2)
                } else {
                    Color::srgb(0.4, 0.42, 0.48)
                };
                p.spawn((
                    cell_style(bs, bs, MAP_W / 2.0 - bs / 2.0, MAP_H / 2.0 - bs / 2.0),
                    BackgroundColor(color),
                    UiCell {
                        role: Role::MapBlock { center },
                    },
                ));
            }
        }
        // kropki
        let dots: &[(Color, f32, Role)] = &[
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(0))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(1))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(2))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(3))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(4))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(5))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(6))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(7))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(8))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(9))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(10))),
            (Color::srgb(0.95, 0.15, 0.15), 7.0, Role::MapDot(MapTarget::Police(11))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(0))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(1))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(2))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(3))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(4))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(5))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(6))),
            (Color::srgb(1.0, 0.55, 0.1), 6.0, Role::MapDot(MapTarget::Gang(7))),
            (Color::srgb(0.2, 0.8, 0.3), 6.0, Role::MapDot(MapTarget::Phone(0))),
            (Color::srgb(0.2, 0.8, 0.3), 6.0, Role::MapDot(MapTarget::Phone(1))),
            (Color::srgb(0.2, 0.8, 0.3), 6.0, Role::MapDot(MapTarget::Phone(2))),
            (Color::srgb(1.0, 0.9, 0.2), 10.0, Role::MapDot(MapTarget::Mission)),
            (Color::srgb(0.95, 0.8, 0.15), 4.0, Role::MapDot(MapTarget::Bribe(0))),
            (Color::srgb(0.95, 0.8, 0.15), 4.0, Role::MapDot(MapTarget::Bribe(1))),
            (Color::srgb(0.95, 0.8, 0.15), 4.0, Role::MapDot(MapTarget::Bribe(2))),
            (Color::srgb(0.95, 0.8, 0.15), 4.0, Role::MapDot(MapTarget::Bribe(3))),
            (Color::srgb(1.0, 1.0, 1.0), 8.0, Role::MapPlayer),
        ];
        for (color, size, role) in dots.iter() {
            p.spawn((
                cell_style(*size, *size, 0.0, 0.0),
                BackgroundColor(*color),
                UiCell { role: clone_role(role) },
            ));
        }
    });

    cmd.insert_resource(HudRes {
        money,
        hint,
        ammo,
        timer,
        mission,
        prompt,
        msgs,
        big,
    });
}

// Role nie jest Copy (zawiera Vec2? nie... ale jest duza) - kopiujemy recznie
fn clone_role(r: &Role) -> Role {
    match r {
        Role::Star(i) => Role::Star(*i),
        Role::HealthFg => Role::HealthFg,
        Role::MapBlock { center } => Role::MapBlock { center: *center },
        Role::MapDot(t) => match t {
            MapTarget::Police(i) => Role::MapDot(MapTarget::Police(*i)),
            MapTarget::Gang(i) => Role::MapDot(MapTarget::Gang(*i)),
            MapTarget::Phone(i) => Role::MapDot(MapTarget::Phone(*i)),
            MapTarget::Mission => Role::MapDot(MapTarget::Mission),
            MapTarget::Bribe(i) => Role::MapDot(MapTarget::Bribe(*i)),
        },
        Role::MapPlayer => Role::MapPlayer,
    }
}

// ------------------------------------------------------------------ aktualizacja HUD i minimapy
#[allow(clippy::type_complexity)]
fn hud_system(
    mut q_text: Query<(&mut Text, &mut TextColor)>,
    mut q_cell: Query<(&mut Node, &mut BackgroundColor, &UiCell)>,
    hud: Res<HudRes>,
    ps: Res<PlayerState>,
    mut msgs: ResMut<Msgs>,
    ms: Res<MissionState>,
    gt: Res<GameTime>,
    phone: Res<PhoneRes>,
    q_pol: Query<&Pos, With<PoliceCar>>,
    q_peds: Query<(&Pos, &Ped)>,
    pickups: Res<PickupSpots>,
) {
    // teksty
    if let Ok((mut t, _)) = q_text.get_mut(hud.money) {
        t.0 = format!("${}", ps.money);
    }
    if let Ok((mut t, _)) = q_text.get_mut(hud.ammo) {
        t.0 = format!("PISTOL {}", ps.ammo);
    }
    if let Ok((mut t, _)) = q_text.get_mut(hud.timer) {
        t.0 = match ms.active.as_ref() {
            Some(am) => format!("{}s", am.time_left.ceil().max(0.0) as i32),
            None => String::new(),
        };
    }
    if let Ok((mut t, _)) = q_text.get_mut(hud.mission) {
        t.0 = match ms.active.as_ref() {
            Some(am) => match am.kind {
                missions::MissionKind::Delivery => {
                    format!("DELIVERY - reach the beacon in a car | ${}", am.reward)
                }
                missions::MissionKind::Rampage => {
                    format!("RAMPAGE {}/{} | ${}", am.done, am.need, am.reward)
                }
                missions::MissionKind::Getaway => {
                    format!("GETAWAY - lose the cops or survive | ${}", am.reward)
                }
            },
            None => String::new(),
        };
    }
    if let Ok((mut t, _)) = q_text.get_mut(hud.prompt) {
        t.0 = if ps.near_car && ps.on_foot && ps.dead.is_none() {
            "Press E to enter the car".to_string()
        } else {
            String::new()
        };
    }
    if let Ok((mut t, mut c)) = q_text.get_mut(hud.big) {
        if ps.dead.is_some() {
            t.0 = "WASTED".to_string();
            c.0 = Color::srgb(1.0, 0.2, 0.2);
        } else if let Some((text, _, color)) = ms.flash.as_ref() {
            t.0 = text.clone();
            c.0 = *color;
        } else {
            t.0 = String::new();
        }
    }
    // wiadomosci
    for i in 0..4 {
        if let Ok((mut t, mut c)) = q_text.get_mut(hud.msgs[i]) {
            if i < msgs.items.len() {
                t.0 = msgs.items[i].0.clone();
                c.0 = msgs.items[i].2;
            } else {
                t.0 = String::new();
            }
        }
    }
    for it in msgs.items.iter_mut() {
        it.1 -= gt.dt;
    }
    msgs.items.retain(|it| it.1 > 0.0);

    // dane do minimapy
    let cops: Vec<Vec2> = q_pol.iter().map(|p| p.0).collect();
    let gang: Vec<Vec2> = q_peds
        .iter()
        .filter(|(_, pd)| pd.kind == PedKind::Gang)
        .map(|(p, _)| p.0)
        .collect();
    let filled = (ps.wanted.round() as i32).clamp(0, 5);
    let pulse = ((gt.t * 5.0).sin() + 1.0) * 0.5;

    for (mut style, mut bg, cell) in q_cell.iter_mut() {
        match &cell.role {
            Role::Star(i) => {
                bg.0 = if (*i as i32) < filled { STAR_FILLED } else { STAR_EMPTY };
                style.display = Display::Flex;
            }
            Role::HealthFg => {
                style.width = Val::Px(220.0 * (ps.hp / 100.0).clamp(0.0, 1.0));
                bg.0 = Color::srgb(0.85, 0.15, 0.15);
                style.display = Display::Flex;
            }
            Role::MapBlock { center } => {
                let (x, y) = map_xy(*center, ps.pos);
                let bs = (BLOCK - ROAD_W) * MAP_SCALE;
                style.left = Val::Px(x - bs / 2.0);
                style.top = Val::Px(y - bs / 2.0);
                style.display = if x > -50.0 && x < MAP_W + 50.0 && y > -50.0 && y < MAP_H + 50.0 {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            Role::MapDot(target) => {
                let (world, size, color, mut show) = match target {
                    MapTarget::Police(k) => (
                        cops.get(*k).copied(),
                        7.0,
                        Color::srgb(0.95, 0.15, 0.15),
                        *k < cops.len(),
                    ),
                    MapTarget::Gang(k) => (
                        gang.get(*k).copied(),
                        6.0,
                        Color::srgb(1.0, 0.55, 0.1),
                        *k < gang.len(),
                    ),
                    MapTarget::Phone(k) => {
                        let ringing = phone.ringing == Some(*k);
                        let c = if ringing {
                            Color::srgb(0.3 + pulse * 0.6, 0.9, 1.0)
                        } else {
                            Color::srgb(0.15, 0.5, 0.2)
                        };
                        (Some(phone.pos[*k]), 6.0, c, true)
                    }
                    MapTarget::Mission => {
                        let target_world = ms
                            .active
                            .as_ref()
                            .filter(|am| am.kind == missions::MissionKind::Delivery)
                            .map(|am| am.target);
                        (
                            target_world,
                            9.0 + pulse * 3.0,
                            Color::srgb(1.0, 0.9, 0.2),
                            target_world.is_some(),
                        )
                    }
                    MapTarget::Bribe(k) => {
                        let spot = pickups.spots.get(*k);
                        let taken = spot.map(|s| s.2.is_some()).unwrap_or(true);
                        (
                            spot.map(|s| s.0),
                            4.0,
                            Color::srgb(0.95, 0.8, 0.15),
                            !taken,
                        )
                    }
                };
                if let Some(w) = world {
                    let (x, y) = map_xy(w, ps.pos);
                    if show && x > 4.0 && x < MAP_W - 4.0 && y > 4.0 && y < MAP_H - 4.0 {
                        style.left = Val::Px(x - size / 2.0);
                        style.top = Val::Px(y - size / 2.0);
                        style.width = Val::Px(size);
                        style.height = Val::Px(size);
                        bg.0 = color;
                    } else {
                        show = false;
                    }
                } else {
                    show = false;
                }
                style.display = if show { Display::Flex } else { Display::None };
            }
            Role::MapPlayer => {
                style.left = Val::Px(MAP_W / 2.0 - 4.0);
                style.top = Val::Px(MAP_H / 2.0 - 4.0);
                bg.0 = Color::srgb(1.0, 1.0, 1.0);
                style.display = Display::Flex;
            }
        }
    }
}

// ------------------------------------------------------------------ pomocnicze systemy
fn game_time_system(time: Res<Time>, mut gt: ResMut<GameTime>) {
    let dt = time.delta().as_secs_f32().min(0.05);
    gt.t += dt;
    gt.dt = dt;
}

fn sync_transforms(mut q: Query<(&mut Transform, &Pos, &Yaw)>) {
    for (mut t, p, y) in q.iter_mut() {
        t.translation = Vec3::new(p.0.x, 0.0, p.0.y);
        t.rotation = Quat::from_rotation_y(y.0);
    }
}

fn exit_system(keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}
