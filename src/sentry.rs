//! Bridge Wars' sentries, as they look (since 2026-12-12; Hajun: "Sentry:
//! 6 Gold (see assets/sentry.glb - the material's hex color depends on
//! which team color the person who threw it is on - red: standcolordark:
//! #700000FF, isospherecolorbright: #DD424BFF, blue: standcolordark:
//! #0A0070FF, isospherecolorbright: #564FDDFF, green: standcolordark:
//! #027012FF, isospherecolorbright: #2DDD15FF, yellow: standcolordark:
//! #706600FF, isospherecolorbright: #D2DD0DFF) (similar ux as trap, where
//! u throw and it lands; after it lands, it stays there forever until its
//! broken - every 1.5s, 8 dmg - ignores invisible players, no knockback -
//! similar attack style as anchor's laser. it need to have a healthbar
//! above it, and it should have 50hp; can stack up to 3 times, and 10 of
//! each person's lie at once at most, a 11th taking the oldest's place; it
//! should always be visible, and takes damage from hit/fireball,etc, and
//! can be placed on bridge.)").
//!
//! A sentry is Hajun's model (`sentry.glb`), its stand and its ball in its
//! thrower's team's colours ([`paint`]), thrown along the arch a trap is
//! ([`Lob`]), turning and tipped as it goes, and standing upright where it
//! comes down, for everyone to see, with a bar over it of how much of it
//! is left ([`place_bars`]). What it shoots is drawn as an anchor's laser
//! is, from its ball (`arena::laser`).
//!
//! This is how they look. **Which sentries there are, whom they shoot and
//! how much is left of each are the rules'**
//! (`roundtown_net::bridge_wars::Sentries`): the server's online and this
//! device's own offline (`arena::sentries_offline`). Online each is an
//! entity the server sends the whole room ([`Sentry`]), sent again with
//! its health as that changes, from the moment it is thrown until it is
//! gone; whom one has shot it says apart (`Tell::Sentried`, heard by
//! `arena::laser`). A blow at one is asked of the server
//! (`arena::hit_sentries`).

use std::f32::consts::TAU;

use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::{Lob, SENTRY_HEALTH, SENTRY_RADIUS, SENTRY_TALL, caught};
use roundtown_net::{ARENA_TEAMS, Sentry, arena_team};

use crate::arena::{Fighting, InArena, bar_width, on_screen};
use crate::clock::TownClock;
use crate::island::{Islands, Venue, is_material};
use crate::ui::{UiChanged, ui};
use crate::{Player, ThirdPersonCamera};

/// Hajun's model, at the size he made it: 0.71 m across its foot and 0.98
/// m to the top of its ball (`bridge_wars::SENTRY_RADIUS`, `SENTRY_TALL`).
const MODEL: &str = "sentry.glb";
/// Its two materials that are drawn in its thrower's team's colours, by
/// their names in his model: the stand, dark, and the ball, bright.
const STAND: &str = "standcolordark";
const BALL: &str = "isospherecolorbright";
/// How many times a sentry turns about its upright on its way, and how far
/// it is tipped as it leaves the hand, in radians, righting itself as it
/// comes down. Mine.
const TURNS: f32 = 1.5;
const TIPPED: f32 = 0.6;
/// How fast one with nothing to stand on falls faster, in metres a second
/// a second, and how far it falls before it is taken away: a trap's
/// numbers (`snare`), which are a stick of dynamite's.
const FALL: f32 = 33.0;
const FALLEN: f32 = 35.0;
/// The bar over a sentry (Hajun: "it need to have a healthbar above it"):
/// how wide and how thick, and its rim, as shares of the short side of the
/// screen, between the bar over a body (6 by 0.8) and over an anchor (9 by
/// 1.1), a sentry being a thing of the team's; and how far clear of the
/// top of all of the sentry there is on the screen it is drawn, in pixels.
/// Mine.
const BAR_WIDTH: f32 = 5.0;
const BAR_HEIGHT: f32 = 0.8;
const BAR_RIM: f32 = 0.15;
const BAR_GAP: f32 = 4.0;

/// A sentry as it is drawn: its way through the air and how far along it
/// is ([`Lob`]); who threw it, by seat; whose word it goes by
/// ([`Source`]); whether whoever runs the game has taken it away; what has
/// become of it ([`Stands`]); how much is left of it; the part of it that
/// is its model, once it has one, and whether that is in its team's
/// colours yet; and its bar.
#[derive(Component)]
pub(crate) struct Turret {
    lob: Lob,
    seat: usize,
    source: Source,
    gone: bool,
    stands: Stands,
    health: f32,
    model: Option<Entity>,
    painted: bool,
    bar: Option<Entity>,
}

/// Whose word a sentry drawn here goes by: the game this device runs,
/// where it is the sentry of this number (`bridge_wars::Placed::id`); or
/// the server, whose entity for it this is, thrown at this time by the
/// server's clock, which is the town's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Source {
    Own(u32),
    Served { entity: Entity, born: f64 },
}

/// What has become of a sentry: still in the air; standing where it came
/// down; or falling, this fast, with nothing to stand on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stands {
    Flying,
    Standing,
    Falling(f32),
}

impl Turret {
    /// Which of the sentries of the game this device runs it is, if it is
    /// one of those and the game still has it.
    pub(crate) fn own(&self) -> Option<u32> {
        match self.source {
            Source::Own(id) if !self.gone => Some(id),
            _ => None,
        }
    }

    /// The server's entity for it, if it is one of the server's and the
    /// server still has it.
    pub(crate) fn served(&self) -> Option<Entity> {
        match self.source {
            Source::Served { entity, .. } if !self.gone => Some(entity),
            _ => None,
        }
    }

    /// It is this far along, in seconds since it was thrown, with this
    /// much left of it: the word of the game this device runs.
    pub(crate) fn follow(&mut self, age: f32, health: f32) {
        if self.lob.age != age {
            self.lob.age = age;
        }
        if self.health != health {
            self.health = health;
        }
    }

    /// Whoever runs the game has it no longer: it has been broken, has
    /// fallen with what it stood on, came down on nothing, or made way for
    /// its thrower's eleventh. What is drawn of it is gone, or falls
    /// ([`fly`]).
    pub(crate) fn let_go(&mut self) {
        if !self.gone {
            self.gone = true;
        }
    }

    /// Who threw it, by seat.
    pub(crate) fn seat(&self) -> usize {
        self.seat
    }

    /// Where it stands, or will: its foot.
    pub(crate) fn at(&self) -> Vec3 {
        self.lob.to
    }

    /// Whether it stands where it came down, for whoever runs the game.
    pub(crate) fn standing(&self) -> bool {
        self.stands == Stands::Standing && !self.gone
    }
}

/// The part of a [`Turret`] that is its model: what turns and tips as it
/// flies. A part of its own, because the sentry itself is shown and
/// hidden with the island it is on (`island::show_where_i_am`), every
/// frame.
#[derive(Component)]
struct Model;

/// The bar over a sentry: whose; and its fill.
#[derive(Component)]
struct SentryBar(Entity);
#[derive(Component)]
struct SentryFill;

/// The model, and each team's copy of its stand's material and its ball's,
/// in that team's colours, made as the first of the team's comes.
#[derive(Resource)]
struct Look {
    model: Handle<WorldAsset>,
    paints: [[Option<Handle<StandardMaterial>>; 2]; ARENA_TEAMS],
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, load).add_systems(
        Update,
        (
            (follow_server, fit_out, fly, paint).chain(),
            place_bars.after(crate::follow_camera),
            recolour,
        ),
    );
}

fn load(assets: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(Look {
        model: assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL)),
        paints: Default::default(),
    });
}

/// A sentry setting out on `lob`, thrown by whoever is in `seat`, on
/// `venue`, the fight's; by whose word it goes from here ([`Source`]).
/// Its model and its bar are put on it a frame later ([`fit_out`]).
/// [`InArena`], to go with the game.
pub(crate) fn throw(commands: &mut Commands, lob: Lob, seat: usize, source: Source, venue: Venue) -> Entity {
    commands
        .spawn((
            Turret {
                lob,
                seat,
                source,
                gone: false,
                stands: Stands::Flying,
                health: SENTRY_HEALTH,
                model: None,
                painted: false,
                bar: None,
            },
            InArena,
            venue,
            Name::new("Sentry"),
            Transform::from_translation(lob.at()),
            // Shown with the island it is on (`island::show_where_i_am`).
            Visibility::Hidden,
        ))
        .id()
}

/// Online, the sentries are the server's: each it sends is thrown here as
/// it comes, as far along as the town's clock says it is by now (a device
/// that comes into a game under way is sent the ones standing, which stand
/// there from the first frame), on the fight's venue
/// (`Fighting::served_on`; one sent before this device knew where the
/// fight was is moved there as soon as it does, `arena::settle`).
fn follow_server(
    fresh: Query<(Entity, &Sentry), (With<Remote>, Added<Sentry>)>,
    fighting: Res<Fighting>,
    clock: Res<TownClock>,
    me: Query<&Venue, With<Player>>,
    mut commands: Commands,
) {
    if fresh.is_empty() {
        return;
    }
    let venue = fighting.served_on(me.single().ok().copied());
    for (entity, sentry) in &fresh {
        let age = if clock.is_the_servers() { ((clock.now() - sentry.at) as f32).max(0.0) } else { 0.0 };
        let source = Source::Served { entity, born: sentry.at };
        let thrown = throw(&mut commands, sentry.lob(age), usize::from(sentry.seat), source, venue);
        fighting.settle_later(&mut commands, thrown);
    }
}

/// Puts its model on each sentry, the frame after it is thrown, and its
/// bar, hidden until it stands ([`place_bars`]).
fn fit_out(look: Res<Look>, mut fresh: Query<(Entity, &mut Turret), Added<Turret>>, mut commands: Commands) {
    if fresh.is_empty() {
        return;
    }
    let colours = ui().colours.arena;
    for (entity, mut turret) in &mut fresh {
        let model = commands
            .spawn((
                Model,
                Name::new("Sentry, its model"),
                WorldAssetRoot(look.model.clone()),
                Transform::default(),
                Visibility::Inherited,
                ChildOf(entity),
            ))
            .id();
        turret.model = Some(model);
        let bar = commands
            .spawn((
                InArena,
                SentryBar(entity),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    width: Val::VMin(BAR_WIDTH),
                    height: Val::VMin(BAR_HEIGHT),
                    border: UiRect::all(Val::VMin(BAR_RIM)),
                    border_radius: BorderRadius::all(Val::VMin(0.4)),
                    ..default()
                },
                BackgroundColor(colours.hp_back),
                BorderColor::all(colours.hp_rim),
                UiTransform::default(),
                Visibility::Hidden,
                GlobalZIndex(-1),
                Pickable::IGNORE,
                children![(
                    SentryFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(Val::VMin(0.25)),
                        ..default()
                    },
                    BackgroundColor(colours.anchor_enemy),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        turret.bar = Some(bar);
    }
}

/// Moves every sentry on: along its arch, turning about its upright and
/// tipped, righting itself as it comes down to stand where it lands. How
/// far along one is, is its game's word: the town's clock, for the
/// server's, since the time the server threw it; the rules' own count, for
/// one of a game this device runs (`arena::sentries_offline`,
/// [`Turret::follow`]). How much is left of one of the server's is what
/// the server last sent of it.
///
/// One whoever runs the game has taken away ([`Turret::let_go`], or the
/// server's entity for it gone) is gone here at once if it has ground
/// under it on this device, and falls into the void if it has none, as a
/// trap does (`snare`). It stands or falls by the game's word alone.
fn fly(
    time: Res<Time>,
    clock: Res<TownClock>,
    islands: Res<Islands>,
    sources: Query<&Sentry>,
    mut turrets: Query<(Entity, &mut Turret, &Venue, &mut Transform), Without<Model>>,
    mut models: Query<&mut Transform, With<Model>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut turret, &venue, mut transform) in &mut turrets {
        if let Source::Served { entity: source, .. } = turret.source
            && !turret.gone
        {
            match sources.get(source) {
                Ok(sent) => {
                    if turret.health != sent.health {
                        turret.health = sent.health;
                    }
                }
                Err(_) => turret.gone = true,
            }
        }
        let age = match turret.source {
            _ if turret.gone => turret.lob.age + dt,
            Source::Served { born, .. } if clock.is_the_servers() => ((clock.now() - born) as f32).max(0.0),
            Source::Served { .. } => turret.lob.age + dt,
            Source::Own(_) => turret.lob.age,
        };
        if turret.lob.age != age {
            turret.lob.age = age;
        }
        let to = turret.lob.to;
        let island = islands.get(venue);
        let grounded = || {
            let ground = |spot: Vec2| island.and_then(|island| island.floor(spot, to.y + 1.0)).is_some_and(|floor| (floor - to.y).abs() < 1.0);
            caught(to.xz(), ground)
        };
        let mut at = transform.translation;
        let mut gone = false;
        match turret.stands {
            Stands::Flying => {
                at = turret.lob.at();
                if turret.lob.down() {
                    if !turret.gone {
                        turret.stands = Stands::Standing;
                    } else if grounded() {
                        gone = true;
                    } else {
                        // On down as fast as it was coming.
                        turret.stands = Stands::Falling(4.0 * turret.lob.apex() / turret.lob.secs());
                    }
                }
            }
            Stands::Standing => {
                at = to;
                if turret.gone {
                    if grounded() {
                        gone = true;
                    } else {
                        turret.stands = Stands::Falling(0.0);
                    }
                }
            }
            Stands::Falling(speed) => {
                at.y -= speed * dt;
                turret.stands = Stands::Falling(speed + FALL * dt);
                gone = at.y < to.y - FALLEN;
            }
        }
        if gone {
            if let Some(bar) = turret.bar {
                commands.entity(bar).try_despawn();
            }
            commands.entity(entity).despawn();
            continue;
        }
        if transform.translation != at {
            transform.translation = at;
        }
        let turn = match turret.stands {
            Stands::Flying => {
                let left = 1.0 - (turret.lob.age / turret.lob.secs()).clamp(0.0, 1.0);
                Quat::from_rotation_y(-left * TURNS * TAU) * Quat::from_rotation_x(left * TIPPED)
            }
            Stands::Standing => Quat::IDENTITY,
            // Over and over as it falls.
            Stands::Falling(speed) => Quat::from_rotation_x(speed * 0.6),
        };
        if let Some(mut model) = turret.model.and_then(|model| models.get_mut(model).ok())
            && model.rotation != turn
        {
            model.rotation = turn;
        }
    }
}

/// The colour of `team`'s sentries' stand (`ball` false) or ball (true),
/// out of the file: Hajun's.
fn colour_of(team: usize, ball: bool) -> Color {
    let colours = ui().colours.arena;
    if ball { colours.sentry_ball(team) } else { colours.sentry_stand(team) }
}

/// Puts each sentry's stand and ball in its thrower's team's colours: each
/// a copy of the model's own material, everything of it but its colour
/// kept (his model is red's to begin with), made once for each team and
/// shared by all of that team's. Not until its model is there, which
/// comes a frame or two after it.
fn paint(
    mut turrets: Query<&mut Turret>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for mut turret in &mut turrets {
        if turret.painted {
            continue;
        }
        let Some(model) = turret.model else {
            continue;
        };
        let team = usize::from(arena_team(turret.seat)) % ARENA_TEAMS;
        let mut painted = false;
        for part in children.iter_descendants(model) {
            let Ok((name, worn)) = parts.get(part) else {
                continue;
            };
            let ball = if is_material(&name.0, BALL) {
                true
            } else if is_material(&name.0, STAND) {
                false
            } else {
                continue;
            };
            let paint = look.paints[team][usize::from(ball)]
                .get_or_insert_with(|| {
                    let mut copy = materials.get(&worn.0).cloned().unwrap_or_default();
                    copy.base_color = colour_of(team, ball);
                    materials.add(copy)
                })
                .clone();
            if worn.0 != paint {
                commands.entity(part).insert(MeshMaterial3d(paint));
            }
            painted = true;
        }
        if painted {
            turret.painted = true;
        }
    }
}

/// Keeps each sentry's bar over it, filled as far as what is left of it,
/// in your team's colour or another's as an anchor's bar is
/// (`colours.arena.anchor_mine`, `anchor_enemy`), and put away while it is
/// in the air or falling, off the screen, or you are not where it is. One
/// whose sentry is gone goes too.
#[allow(clippy::type_complexity)]
fn place_bars(
    fighting: Res<Fighting>,
    me: Query<&Venue, With<Player>>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    turrets: Query<(&Turret, &Venue)>,
    mut bars: Query<(Entity, &SentryBar, &mut Visibility, &mut UiTransform, &ComputedNode, &Children)>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), With<SentryFill>>,
    mut commands: Commands,
) {
    if bars.is_empty() {
        return;
    }
    let (Ok((camera, eye)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let here = me.single().ok().copied();
    let my_team = fighting.seat.and_then(|seat| fighting.team_of(usize::from(seat)));
    let colours = ui().colours.arena;
    let sight = GlobalTransform::from(*eye);
    for (bar, of, mut shown, mut place, node, children) in &mut bars {
        let Ok((turret, venue)) = turrets.get(of.0) else {
            commands.entity(bar).try_despawn();
            continue;
        };
        // Over the top of all of the sentry there is on the screen, and
        // in the middle of it across: the box round it as the camera sees
        // it. Straight down from overhead, what is high on it is drawn
        // further out from the middle of the screen than its foot is, so
        // that under the middle of the screen its top is lower on the
        // screen than the far edge of its foot.
        let seen = (fighting.playing && turret.standing() && here == Some(*venue))
            .then(|| seen_box(camera, &sight, turret.at()))
            .flatten()
            .filter(|(_, _, _, foot)| on_screen(window, *foot));
        let Some((left, right, top, _)) = seen else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px((left + right) * 0.5 - size.x * 0.5, top - BAR_GAP - size.y),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
        let mine = my_team.is_some() && fighting.team_of(turret.seat()) == my_team;
        let tint = if mine { colours.anchor_mine } else { colours.anchor_enemy };
        let width = bar_width(turret.health / SENTRY_HEALTH);
        for child in children.iter() {
            if let Ok((mut fill, mut colour)) = fills.get_mut(child) {
                if fill.width != width {
                    fill.width = width;
                }
                colour.set_if_neq(BackgroundColor(tint));
            }
        }
    }
}

/// Where on the screen the box round a sentry standing at `foot` is seen
/// by `camera` from `sight`: its left and right edges, its top, and where
/// its foot is; none should any of it be behind the camera.
fn seen_box(camera: &Camera, sight: &GlobalTransform, foot: Vec3) -> Option<(f32, f32, f32, Vec2)> {
    let mut seen = (f32::MAX, f32::MIN, f32::MAX);
    for high in [0.0, SENTRY_TALL] {
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = foot + Vec3::new(x * SENTRY_RADIUS, high, z * SENTRY_RADIUS);
            let point = camera.world_to_viewport(sight, corner).ok()?;
            seen = (seen.0.min(point.x), seen.1.max(point.x), seen.2.min(point.y));
        }
    }
    Some((seen.0, seen.1, seen.2, camera.world_to_viewport(sight, foot).ok()?))
}

/// Takes each team's colours again as the file changes on desktop.
fn recolour(changed: Res<UiChanged>, look: Res<Look>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    for (team, paints) in look.paints.iter().enumerate() {
        for (which, paint) in paints.iter().enumerate() {
            let Some(paint) = paint else {
                continue;
            };
            let wanted = colour_of(team, which == 1);
            if materials.get(paint).is_some_and(|material| material.base_color != wanted)
                && let Some(mut material) = materials.get_mut(paint)
            {
                material.base_color = wanted;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_team_s_sentry_is_in_hajun_s_two_colours() {
        let hex = |colour: Color| {
            let srgba = colour.to_srgba();
            [srgba.red, srgba.green, srgba.blue, srgba.alpha].map(|share| format!("{:02X}", (share * 255.0).round() as u8)).concat()
        };
        // Hajun's, 2026-12-12, red, blue, green and yellow: the stand, and
        // the ball.
        let his = [
            ("700000FF", "DD424BFF"),
            ("0A0070FF", "564FDDFF"),
            ("027012FF", "2DDD15FF"),
            ("706600FF", "D2DD0DFF"),
        ];
        for (team, (stand, ball)) in his.into_iter().enumerate() {
            assert_eq!((hex(colour_of(team, false)), hex(colour_of(team, true))), (stand.to_string(), ball.to_string()), "team {team}");
        }
    }

    #[test]
    fn the_sentry_s_model_is_in_the_apk_as_big_as_the_rules_have_it_with_its_stand_and_ball_to_paint() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(
            root.join("assets").join(MODEL).exists(),
            "assets/{MODEL} is not here: Hajun's model, kept out of git until he says where it comes from (the repository being \
             public); without it a sentry is drawn as its bar and its shots alone"
        );
        let list = std::fs::read_to_string(root.join("mobile/android/app/assets-left-out.txt")).expect("the APK's list of what it leaves out");
        let left_out = list
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.trim_start_matches("<dir>").trim_start_matches("<file>"))
            .find(|pattern| match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
                (Some(end), _) => MODEL.ends_with(end),
                (_, Some(start)) => MODEL.starts_with(start),
                _ => *pattern == MODEL,
            });
        assert!(left_out.is_none(), "{MODEL} is left out of the APK by `{}`", left_out.unwrap_or_default());
        // The stand and the ball are there to be painted, and nothing else
        // is called as they are.
        let parts = crate::island::glb::read(MODEL);
        for name in [STAND, BALL] {
            let painted = parts.iter().filter(|part| part.material.as_deref().is_some_and(|material| is_material(material, name))).count();
            assert_eq!(painted, 1, "{name} in {MODEL}");
        }
        // It stands on its foot at its own middle, as wide and as tall as
        // the rules have it be hit and blasted (`SENTRY_RADIUS`,
        // `SENTRY_TALL`), and its ball is at the top of it, where its shots
        // leave from (`SENTRY_MUZZLE`).
        let points: Vec<Vec3> = parts.iter().flat_map(|part| part.triangles.iter().flatten().copied()).collect();
        let (low, high) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(*at), high.max(*at)));
        assert!(low.y.abs() < 0.02, "its foot at {}", low.y);
        assert!((high.y - SENTRY_TALL).abs() < 0.02, "its top at {}", high.y);
        let across = (high.x - low.x).max(high.z - low.z);
        assert!((across * 0.5 - SENTRY_RADIUS).abs() < 0.02, "{across} m across");
        assert!(((high.x + low.x) * 0.5).abs() < 0.02 && ((high.z + low.z) * 0.5).abs() < 0.02, "its middle at {low} to {high}");
        let ball: Vec<Vec3> = parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|material| is_material(material, BALL)))
            .flat_map(|part| part.triangles.iter().flatten().copied())
            .collect();
        let middle = ball.iter().map(|at| at.y).sum::<f32>() / ball.len() as f32;
        assert!((middle - roundtown_net::bridge_wars::SENTRY_MUZZLE).abs() < 0.04, "its ball at {middle}");
    }
}
