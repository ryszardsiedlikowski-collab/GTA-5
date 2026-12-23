// GTA 5: Rust City - wspolny stan gry: komponenty, zasoby, biblioteki materialow/meshy, spawnery efektow
use bevy::prelude::*;
use crate::util::*;

// ------------------------------------------------------------------ komponenty
#[derive(Component)]
pub struct Pos(pub Vec2); // pozycja w plaszczyznie XZ (transform jest z tego synchronizowany)

#[derive(Component)]
pub struct Yaw(pub f32);

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub grav: f32,
    pub grow: f32,
}

#[derive(Component)]
pub struct Bullet {
    pub vel: Vec3,
    pub life: f32,
    pub dmg: f32,
    pub by_player: bool,
}

#[derive(Component)]
pub struct LightFlash {
    pub t: f32,
}

#[derive(Component)]
pub struct Corpse {
    pub t: f32,
}

#[derive(Component)]
pub struct Decal {
    pub t: f32,
}

#[derive(Component)]
pub struct Wreck {
    pub t: f32, // czas do usuniecia wrecka z planszy
}

#[derive(Clone, Copy, PartialEq)]
pub enum PickupKind {
    Money,
    Health,
    Bribe,
    Ammo,
}

#[derive(Component)]
pub struct Pickup {
    pub kind: PickupKind,
    pub amount: i32,
    pub life: Option<f32>, // Some -> znika po czasie (upuszczone pieniadze)
    pub spot: Option<usize>, // miejsce respawnu (statyczne pickupy)
}

#[derive(Component)]
pub struct Siren {
    pub red: bool,
}

// ------------------------------------------------------------------ zasoby
#[derive(Resource)]
pub struct PlayerState {
    pub on_foot: bool,
    pub car: Option<Entity>,
    pub pos: Vec2,
    pub yaw: f32,
    pub vel: Vec2,
    pub hp: f32,
    pub money: i32,
    pub ammo: i32,
    pub wanted: f32, // 0..5 gwiazdek
    pub fire_cd: f32,
    pub invuln: f32,
    pub hide_t: f32, // czas bez kontaktu z policja (do zanikania gwiazdek)
    pub dead: Option<f32>, // Some -> ekran WASTED
    pub near_car: bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState {
            on_foot: true,
            car: None,
            pos: HOSPITAL_SPAWN,
            yaw: 0.0,
            vel: Vec2::ZERO,
            hp: 100.0,
            money: 500,
            ammo: 48,
            wanted: 0.0,
            fire_cd: 0.0,
            invuln: 0.0,
            hide_t: 0.0,
            dead: None,
            near_car: false,
        }
    }
}

#[derive(Resource)]
pub struct CamState {
    pub yaw: f32,
    pub pos: Vec3,
    pub shake: f32,
}

impl Default for CamState {
    fn default() -> Self {
        CamState {
            yaw: -std::f32::consts::FRAC_PI_2,
            pos: Vec3::new(HOSPITAL_SPAWN.x, 5.4, HOSPITAL_SPAWN.y - 9.5),
            shake: 0.0,
        }
    }
}

#[derive(Resource)]
pub struct GameTime {
    pub t: f32,
    pub dt: f32,
}

impl Default for GameTime {
    fn default() -> Self {
        GameTime { t: 0.0, dt: 0.016 }
    }
}

#[derive(Resource)]
pub struct SirenPhase(pub f32);

#[derive(Resource)]
pub struct SpawnTimers {
    pub traffic_cd: f32,
    pub cop_cd: f32,
    pub ped_cd: f32,
}

#[derive(Resource)]
pub struct Msgs {
    pub items: Vec<(String, f32, Color)>, // tekst, pozostaly czas, kolor
}

impl Msgs {
    pub fn push(&mut self, text: &str, color: Color) {
        self.items.push((text.to_string(), 4.0, color));
        if self.items.len() > 4 {
            self.items.remove(0);
        }
    }
}

#[derive(Resource, Default)]
pub struct PickupSpots {
    pub spots: Vec<(Vec2, PickupKind, Option<f32>)>, // pozycja, typ, timer respawnu
}

#[derive(Resource, Default)]
pub struct Obstacles {
    pub peds: Vec<Vec2>, // snapshot pozycji pieszych (do omijania przez ruch uliczny)
}

#[derive(Resource, Default)]
pub struct PendingPeds {
    pub kills: Vec<(Entity, Vec2, crate::peds::PedKind, Handle<StandardMaterial>, bool)>,
    pub pushes: Vec<(Entity, Vec2, Vec2)>, // (ped, wektor odsuniecia, punkt zagrozenia)
}

// ------------------------------------------------------------------ biblioteki assetow
#[derive(Resource)]
pub struct MeshLib {
    pub cube: Handle<Mesh>,
    pub plane: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub capsule: Handle<Mesh>,
    pub dash_v: Handle<Mesh>,
    pub dash_h: Handle<Mesh>,
}

#[derive(Resource)]
pub struct MatLib {
    pub ground: Handle<StandardMaterial>,
    pub slab: Handle<StandardMaterial>,
    pub grass: Handle<StandardMaterial>,
    pub line: Handle<StandardMaterial>,
    pub bld: Vec<Handle<StandardMaterial>>,
    pub window: Handle<StandardMaterial>,
    pub trim: Handle<StandardMaterial>,
    pub trunk: Handle<StandardMaterial>,
    pub leaf: Handle<StandardMaterial>,
    pub hosp: Handle<StandardMaterial>,
    pub cross: Handle<StandardMaterial>,
    pub phone: Handle<StandardMaterial>,
    pub beacon_blue: Handle<StandardMaterial>,
    pub beacon: Handle<StandardMaterial>,
    pub car_body: Vec<Handle<StandardMaterial>>,
    pub taxi: Handle<StandardMaterial>,
    pub van: Handle<StandardMaterial>,
    pub sports: Handle<StandardMaterial>,
    pub police_w: Handle<StandardMaterial>,
    pub police_b: Handle<StandardMaterial>,
    pub glass: Handle<StandardMaterial>,
    pub wheel: Handle<StandardMaterial>,
    pub lamp: Handle<StandardMaterial>,
    pub tail: Handle<StandardMaterial>,
    pub siren_r: Handle<StandardMaterial>,
    pub siren_b: Handle<StandardMaterial>,
    pub skin: Vec<Handle<StandardMaterial>>,
    pub shirt: Vec<Handle<StandardMaterial>>,
    pub cop: Handle<StandardMaterial>,
    pub gang: Handle<StandardMaterial>,
    pub jacket: Handle<StandardMaterial>,
    pub blood: Handle<StandardMaterial>,
    pub scorch: Handle<StandardMaterial>,
    pub wreck: Handle<StandardMaterial>,
    pub bullet: Handle<StandardMaterial>,
    pub smoke: Handle<StandardMaterial>,
    pub fire: Handle<StandardMaterial>,
    pub spark: Handle<StandardMaterial>,
    pub pk_money: Handle<StandardMaterial>,
    pub pk_health: Handle<StandardMaterial>,
    pub pk_bribe: Handle<StandardMaterial>,
    pub pk_ammo: Handle<StandardMaterial>,
}

// ------------------------------------------------------------------ spawnery efektow
pub fn spawn_particle(
    cmd: &mut Commands,
    meshes: &MeshLib,
    _mats: &MatLib,
    pos: Vec3,
    vel: Vec3,
    life: f32,
    size: f32,
    mat: &Handle<StandardMaterial>,
    grav: f32,
    grow: f32,
) {
    cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos).with_scale(Vec3::splat(size)),
    ))
    .insert(Particle { vel, life, grav, grow });
}

pub fn spawn_bullet(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    pos: Vec3,
    vel: Vec3,
    dmg: f32,
    by_player: bool,
) {
    let yaw = yaw_to(Vec2::new(vel.x, vel.z));
    cmd.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mats.bullet.clone()),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::new(0.7, 0.14, 0.14)),
    ))
    .insert(Bullet { vel, life: 1.2, dmg, by_player });
}

pub fn spawn_pickup(
    cmd: &mut Commands,
    meshes: &MeshLib,
    mats: &MatLib,
    pos: Vec2,
    kind: PickupKind,
    amount: i32,
    life: Option<f32>,
    spot: Option<usize>,
) {
    let (mat, s) = match kind {
        PickupKind::Money => (&mats.pk_money, 0.62),
        PickupKind::Health => (&mats.pk_health, 0.55),
        PickupKind::Bribe => (&mats.pk_bribe, 0.5),
        PickupKind::Ammo => (&mats.pk_ammo, 0.55),
    };
    cmd.spawn((
        Transform::from_xyz(pos.x, 0.8, pos.y),
        Visibility::default(),
    ))
    .insert(Pickup { kind, amount, life, spot })
    .with_children(|p| {
        p.spawn((
        Mesh3d(meshes.cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_scale(Vec3::splat(s)),
    ));
    });
}
