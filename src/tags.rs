//! Names over heads: everyone else's while you are online, now that some of
//! them are people, and never your own (Hajun, 2026-10-31: "remove the in
//! world player name for the player's own character"; until then yours was
//! always over you, online or not: it is on its plate top left, `hud`). The
//! AIs this device runs in the town have one too online: there they are
//! players like anyone else.
//!
//! Each tag is a line of text laid out once, at the top left of the screen,
//! and moved over its body's head without being laid out again, the way the
//! bubble over whoever you can talk to is (`talk`); and scaled by how far
//! the head is from the camera, as words standing in the world would be
//! (Hajun, 2026-10-31: "like a in the world text rather than a on screen
//! text so further away the text look small naturally and closer look
//! larger"): its full size [`FULL_AT`] metres from the camera and nearer,
//! and smaller beyond by the same share as anything else is. It is put
//! away while its body is on another island, behind the camera, off the
//! screen, further off than [`READ_RANGE`] or under House Builder's
//! results ([`HidesNames`]).
//!
//! Since 2026-11-18 a name is over every head at a table of the four games
//! too (`table`), but where the game is fought as Bridge Wars is
//! (`island::fights`: Bridge Wars, Bridge Race, Last Stand), whose names are
//! drawn over their health bars by the game, as they always were in Bridge
//! Wars; and any body marked [`Named`] has its name over it offline too, as
//! the computer's players do in a game of Knock Off played offline.
//!
//! **In the town, the title each person wears is on a plate right under
//! their name** (since 2026-12-03; Hajun: "in the main lobby, make it so
//! your in-map nametag, right below it has the same box color as the title
//! box in your profile page, with the selected title that is visible to
//! other players ... its like in a minecraft server, how the premium rank
//! title looks kind of vibe"): the plate of their profile, its colour and
//! its white words (`profile::colour`, `words`), as wide as its words, the
//! name stood on it and the two scaled as one. **Newcomer, or a season's
//! title** (since 2026-12-06, Hajun's: "S1 Grandmaster Bridge Wars", "S1
//! Top 2 Bridge Wars"; their rank as it is now, until then). Whose it is
//! and what it says is the server's word (`profile::Wearers`), Newcomer
//! for whoever it has said nothing of; so under people alone, never the
//! town's own or a plot's resident, nor in any game (mine), and, as with
//! the name, never over your own head. The speech bubble stands that much
//! higher over whoever has one ([`Plated`], `speech`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::Member;

use crate::builder::OnlinePlot;
use crate::hud;
use crate::island::{self, Venue};
use crate::lobby::Townsfolk;
use crate::net::Online;
use crate::passenger::Aboard;
use crate::profile::{self, Title, Wearers};
use crate::ui::{UiChanged, ui};
use crate::window;
use crate::{Player, ThirdPersonCamera, WalkCycle};

/// How far off a name can still be read, in metres: 25 until 2026-10-31,
/// when Hajun asked for three times as far.
const READ_RANGE: f32 = 75.0;
/// How big a name is laid out, as a share of the short side of the screen:
/// as big as it is ever shown, so that it is only ever scaled down, which
/// keeps it sharp. 6 for an hour on 2026-10-31, until Hajun found the names
/// "too big, especially your own name", and asked for less than half: 2.8;
/// then, with their own gone, "slightly bigger", 3.2; then, 2026-11-01,
/// "slightly increase" again.
pub(crate) const TAG_TEXT: f32 = 3.6;
/// How far from the camera, in metres, a name is shown at the size it is
/// laid out: further off it is smaller by the same share, as the body under
/// it is. 8 m; 4 m was tried first, and a name 15 m off could not be read.
const FULL_AT: f32 = 8.0;
/// How high over a body's feet its name sits, in metres: just over its head,
/// which is 1.71 m up. 2.0, where the House Builder's bubble is, until
/// Hajun asked for "slightly lower, closer to the head" (2026-10-31). The
/// chat bubble's point stands over this same point, over the name (`talk`).
pub(crate) const OVER_HEAD: f32 = 1.85;
/// How far down the screen a name has to be to be shown in a game of House
/// Builder, as a share of its short side: below the time and what it is
/// for, as the House Builder's bubble is. Over a house, the names of those
/// behind it came up among them. In the town nothing is up there to be in
/// the way of.
const BELOW_THE_TOP: f32 = 18.0;
/// Names are under everything else on the screen.
const TAG_LAYER: i32 = -1;
/// The plate under a name with its title on it, as shares of the short
/// side of the screen as it is laid out (and scaled with the name): its
/// words, the room round them, the gap between the name and it, and how
/// round its corners are (the profile's plate's, `profile`). Mine: about
/// two thirds of the name's size, to be read under it and not over it.
const PLATE_TEXT: f32 = 2.3;
const PLATE_PAD: (f32, f32) = (1.0, 0.3);
const PLATE_GAP: f32 = 0.3;
const PLATE_ROUNDED: f32 = 0.5;
/// How high a name's line is, in metres, seen from [`FULL_AT`]: about a
/// third of a metre (`speech`).
const NAME_HIGH: f32 = 0.33;
/// How much higher a name stands for the plate under it, in metres, seen
/// from [`FULL_AT`]: the plate and its gap, by a name's line there
/// ([`NAME_HIGH`]), which whatever stands over a name goes up by too
/// ([`Plated`]).
const PLATE_RISE: f32 = (PLATE_TEXT * 1.2 + 2.0 * PLATE_PAD.1 + PLATE_GAP) / (TAG_TEXT * 1.2) * NAME_HIGH;

/// A name on the screen, and the body it is over: the name's words, and
/// the plate of its title under them if it has one, one under the other.
#[derive(Component)]
struct Nametag(Entity);

/// The words of a name, in its tag.
#[derive(Component)]
struct TagName(Entity);

/// On a tag: the title on the plate under its name, or none.
#[derive(Component, Default)]
struct Titled(Option<Title>);

/// The plate under a name, in its tag.
#[derive(Component)]
struct TitlePlate;

/// A body with a title's plate under its name: whatever stands over the
/// name stands [`PLATE_RISE`] higher (`speech`).
#[derive(Component)]
pub(crate) struct Plated;

/// Something on the screen that no name is shown under: House Builder's
/// results, which a name behind would show through, among their own names.
#[derive(Component)]
pub(crate) struct HidesNames;

/// A body with its name over it.
#[derive(Component)]
pub(crate) struct Tagged;

/// A body to have its name over it whether you are online or not (since
/// 2026-11-18): one of the computer's players at a table played offline
/// (`table`), whose names nobody would see otherwise, as offline nobody
/// else's are.
#[derive(Component)]
pub(crate) struct Named;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (tag, rename, untag, recolour, title, place_tags)
            .chain()
            .after(crate::follow_camera),
    );
}

/// Gives every name the file's colour again as the file changes on desktop
/// (`ui::reread`).
fn recolour(changed: Res<UiChanged>, mut tags: Query<(&mut TextColor, &mut TextShadow), With<TagName>>) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let colours = ui().colours;
    for (mut colour, mut shadow) in &mut tags {
        colour.0 = colours.text;
        shadow.color = colours.text_shadow.with_alpha(colours.text_shadow.alpha() * colours.text.alpha());
    }
}

/// A name that has changed, as someone's does when they sign up (yours in
/// `signup`, anyone else's in `net::redress`), changes over their head.
fn rename(
    renamed: Query<(Entity, &Name), (With<Tagged>, Changed<Name>)>,
    mut tags: Query<(&TagName, &mut Text)>,
) {
    for (body, name) in &renamed {
        for (tag, mut text) in &mut tags {
            if tag.0 == body && text.0 != name.as_str() {
                text.0 = name.to_string();
            }
        }
    }
}

/// A name for everyone else online: those the server sent, and the town's
/// AIs; and online or not, for whoever is [`Named`]. Never for you.
#[allow(clippy::type_complexity)]
fn tag(
    online: Res<Online>,
    bodies: Query<
        (Entity, &Name, Has<Named>),
        (
            Without<Tagged>,
            Without<Player>,
            With<WalkCycle>,
            Or<(With<Remote>, With<Townsfolk>, With<Named>)>,
        ),
    >,
    mut commands: Commands,
) {
    for (body, name, named) in &bodies {
        if !online.is() && !named {
            continue;
        }
        commands.entity(body).insert(Tagged);
        commands.spawn((
            Nametag(body),
            Titled::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            UiTransform::default(),
            GlobalZIndex(TAG_LAYER),
            Visibility::Hidden,
            Pickable::IGNORE,
            children![(TagName(body), hud::words(name.as_str(), TAG_TEXT, ui().colours.text))],
        ));
    }
}

/// The title `member` is seen in on `venue`, you being `here`: a person's,
/// in the town, the two of you there and you online, what the server said
/// they wear, Newcomer if it said nothing of them (`profile::Wearers`);
/// and none anywhere else, nor for the computer's.
fn title_of(member: &Member, venue: Venue, here: Venue, online: bool, wearers: &Wearers) -> Option<Title> {
    (online && here == Venue::Town && venue == Venue::Town && !member.ai).then(|| wearers.of(member.id))
}

/// Keeps the plate under each name as the title its body wears: put up,
/// changed and taken away only as that changes, and made again as the file
/// changes on desktop.
#[allow(clippy::type_complexity)]
fn title(
    (online, wearers, changed): (Res<Online>, Res<Wearers>, Res<UiChanged>),
    me: Query<&Venue, With<Player>>,
    bodies: Query<(&Member, &Venue, Has<Plated>), (With<Tagged>, With<Remote>)>,
    mut tags: Query<(Entity, &Nametag, &mut Titled, &Children)>,
    plates: Query<(), With<TitlePlate>>,
    mut commands: Commands,
) {
    let Ok(&here) = me.single() else {
        return;
    };
    let redraw = changed.is_changed() && !changed.is_added();
    for (tag, &Nametag(body), mut titled, parts) in &mut tags {
        let known = bodies.get(body).ok();
        let wanted = known.and_then(|(member, &venue, _)| title_of(member, venue, here, online.is(), &wearers));
        if titled.0 == wanted && !redraw {
            continue;
        }
        titled.0 = wanted;
        for part in parts.iter().filter(|&part| plates.contains(part)) {
            commands.entity(part).despawn();
        }
        if let Some(title) = wanted {
            commands.spawn((ChildOf(tag), plate(title)));
        }
        // (Only a body that is still there: its tag goes with it.)
        match (known, wanted.is_some()) {
            (Some((.., false)), true) => {
                commands.entity(body).insert(Plated);
            }
            (Some((.., true)), false) => {
                commands.entity(body).remove::<Plated>();
            }
            _ => {}
        }
    }
}

/// The plate of `title` under a name: the plate of the profile, its
/// colour and its words in the profile's own, as wide as its words.
fn plate(title: Title) -> impl Bundle {
    (
        TitlePlate,
        Node {
            padding: UiRect::axes(Val::VMin(PLATE_PAD.0), Val::VMin(PLATE_PAD.1)),
            margin: UiRect::top(Val::VMin(PLATE_GAP)),
            border_radius: BorderRadius::all(Val::VMin(PLATE_ROUNDED)),
            ..default()
        },
        BackgroundColor(profile::colour(title)),
        Pickable::IGNORE,
        children![window::words(profile::words(title), PLATE_TEXT, ui().colours.profile.title_words)],
    )
}

/// Takes a name away with its body, and every one once you are offline, but
/// those of whoever is [`Named`].
fn untag(
    online: Res<Online>,
    tags: Query<(Entity, &Nametag)>,
    bodies: Query<Has<Named>, With<Tagged>>,
    mut commands: Commands,
) {
    for (tag, &Nametag(body)) in &tags {
        let named = bodies.get(body).ok();
        let gone = named.is_none();
        if gone || (!online.is() && named != Some(true)) {
            commands.entity(tag).despawn();
            if !gone {
                commands.entity(body).remove::<Tagged>();
            }
        }
    }
}

/// How big a name is shown, as a share of the size it is laid out, with its
/// head `from` metres from the camera.
fn scale_at(from: f32) -> f32 {
    (FULL_AT / from.max(0.1)).min(1.0)
}

/// How far up the screen a name is put from over its body's head, in the
/// window's logical pixels: nothing, but for someone riding in a car
/// someone else drives (`passenger::Aboard`, since 2026-12-03), whose body
/// is where the driver's is, and whose name stands over the driver's and
/// over those of the passengers who got in before, by as much as those
/// are high on the screen. `seen` is every name there is: the body it is
/// over, the car that body rides in and its place among that car's
/// passengers, and how high the name is seen.
fn stacked(aboard: Option<&Aboard>, seen: &[(Entity, Option<Aboard>, f32)]) -> f32 {
    let Some(mine) = aboard else {
        return 0.0;
    };
    seen.iter()
        .filter(|(body, theirs, _)| *body == mine.car || theirs.is_some_and(|theirs| theirs.car == mine.car && theirs.place < mine.place))
        .map(|(.., high)| high)
        .sum()
}

/// How high the names over the car `driver`'s body drives stand, one over
/// another, in the window's logical pixels: its driver's and its
/// passengers', of `seen` (as [`stacked`] has it). What stands over a car's
/// names stands over them all (`passenger`).
fn stack_high(driver: Entity, seen: &[(Entity, Option<Aboard>, f32)]) -> f32 {
    seen.iter()
        .filter(|(body, theirs, _)| *body == driver || theirs.is_some_and(|theirs| theirs.car == driver))
        .map(|(.., high)| high)
        .sum()
}

/// The names there are over bodies, for what stands over the names of a
/// car to go by (`passenger`'s bubble, and what anyone in a car says,
/// `speech`).
#[derive(SystemParam)]
pub(crate) struct Stacks<'w, 's> {
    tags: Query<'w, 's, (&'static Nametag, &'static ComputedNode)>,
    bodies: Query<'w, 's, (&'static Transform, Option<&'static crate::rest::Resting>, Has<Plated>), With<Tagged>>,
    aboard: Query<'w, 's, &'static Aboard>,
}

impl Stacks<'_, '_> {
    /// How high the names over the car `driver`'s body drives stand, one
    /// over another, in the window's logical pixels as they are seen with
    /// the camera at `eye` ([`stack_high`]). Nothing, with none of them
    /// drawn here.
    pub(crate) fn high(&self, driver: Entity, eye: Vec3) -> f32 {
        stack_high(driver, &self.seen(eye))
    }

    /// Every name there is here: whose, the car they ride in if they ride
    /// in someone's, and how high it is on the screen with the camera at
    /// `eye`, its plate with it, in the window's logical pixels.
    fn seen(&self, eye: Vec3) -> Vec<(Entity, Option<Aboard>, f32)> {
        self.tags
            .iter()
            .filter_map(|(tag, node)| {
                let (body, resting, _) = self.bodies.get(tag.0).ok()?;
                let head = body.translation + Vec3::Y * (OVER_HEAD - crate::rest::lower(resting));
                let high = node.size().y * node.inverse_scale_factor() * scale_at(eye.distance(head));
                Some((tag.0, self.aboard.get(tag.0).ok().copied(), high))
            })
            .collect()
    }

    /// How high the other names over the car `body` is in stand, its
    /// driver's and its passengers', in the window's logical pixels as
    /// they are seen with the camera at `eye` ([`others_high`]): whatever
    /// `body` says stands that much further up the screen (`speech`).
    /// Nothing for someone on their feet, or alone in their car, which is
    /// nearly everyone.
    pub(crate) fn others(&self, body: Entity, eye: Vec3) -> f32 {
        if self.aboard.is_empty() {
            return 0.0;
        }
        let car = self.aboard.get(body).map_or(body, |aboard| aboard.car);
        others_high(body, car, &self.seen(eye))
    }

    /// Whether `body` has a name over it here (yours never has), and how
    /// much higher whatever stands over that name stands for the plate
    /// under it, in metres seen from [`FULL_AT`] ([`PLATE_RISE`]).
    pub(crate) fn named(&self, body: Entity) -> Option<f32> {
        let (.., plated) = self.bodies.get(body).ok()?;
        Some(if plated { PLATE_RISE } else { 0.0 })
    }

    /// Everyone with a name over the car `driver`'s body drives: its
    /// driver, and whoever rides in it.
    pub(crate) fn of_car(&self, driver: Entity) -> impl Iterator<Item = Entity> + '_ {
        self.tags
            .iter()
            .map(|(tag, _)| tag.0)
            .filter(move |&body| body == driver || self.aboard.get(body).is_ok_and(|aboard| aboard.car == driver))
    }
}

/// [`Stacks::others`] for `body`, in the car `car`'s body drives (its own,
/// if it drives or walks), given every name seen here as [`stack_high`]
/// has them: how high the names of everyone else in that car are.
fn others_high(body: Entity, car: Entity, seen: &[(Entity, Option<Aboard>, f32)]) -> f32 {
    seen.iter()
        .filter(|(other, theirs, _)| *other != body && (*other == car || theirs.is_some_and(|theirs| theirs.car == car)))
        .map(|(.., high)| high)
        .sum()
}

/// The place in the world that is seen `px` of the window's logical pixels
/// up the screen from `head`, as far off as `head` is: where what stands
/// over a name has its foot, a name being so many pixels high however
/// near the camera is (`talk`, `passenger`). Nowhere, with `head` out of
/// the camera's sight.
pub(crate) fn up_the_screen(camera: &Camera, eye: &GlobalTransform, head: Vec3, px: f32) -> Option<Vec3> {
    let foot = camera.world_to_viewport(eye, head).ok()?;
    let ray = camera.viewport_to_world(eye, foot - Vec2::Y * px).ok()?;
    let ahead = eye.forward();
    let (far, along) = ((head - ray.origin).dot(*ahead), ray.direction.dot(*ahead));
    (along > 1e-4 && far > 0.0).then(|| ray.origin + *ray.direction * (far / along))
}

/// Keeps each name over its body's head, wherever the camera goes, scaled by
/// how far off it is, and puts it away when it could not be read, or would
/// be under something that hides names. The names of those who ride in a
/// car stand one over another over it ([`stacked`]).
fn place_tags(
    me: Query<(&Transform, &Venue), With<Player>>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    bodies: Query<(&Transform, &Venue, Option<&crate::rest::Resting>, Option<&Aboard>), With<Tagged>>,
    windows: Query<&Window>,
    in_a_game: Res<OnlinePlot>,
    hiding: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<HidesNames>>,
    mut tags: Query<(&Nametag, &mut Visibility, &mut UiTransform, &ComputedNode)>,
) {
    let (Ok((you, &here)), Ok((camera, eye)), Ok(window)) =
        (me.single(), cameras.single(), windows.single())
    else {
        return;
    };
    // The camera has no parent, so its transform is its global one, and
    // `follow_camera` has just set it for this frame.
    let eye_at = eye.translation;
    let eye = GlobalTransform::from(*eye);
    let top = if in_a_game.0.is_some() {
        window.width().min(window.height()) * BELOW_THE_TOP / 100.0
    } else {
        0.0
    };
    // Where they are, in the window's logical pixels, as names are placed.
    let hidden: Vec<Rect> = hiding
        .iter()
        .filter(|(.., shown)| shown.get())
        .map(|(node, place, _)| {
            let scale = node.inverse_scale_factor();
            Rect::from_center_size(place.translation * scale, node.size() * scale)
        })
        .collect();
    // How high every name is seen, to stand those of a car's passengers
    // one over another by: gathered only while anyone rides, which is
    // seldom.
    let heights: Vec<(Entity, Option<Aboard>, f32)> = if bodies.iter().any(|(.., aboard)| aboard.is_some()) {
        tags.iter()
            .filter_map(|(tag, .., node)| {
                let (body, _, resting, aboard) = bodies.get(tag.0).ok()?;
                let head = body.translation + Vec3::Y * (OVER_HEAD - crate::rest::lower(resting));
                let high = node.size().y * node.inverse_scale_factor() * scale_at(eye_at.distance(head));
                Some((tag.0, aboard.copied(), high))
            })
            .collect()
    } else {
        Vec::new()
    };
    for (tag, mut shown, mut place, node) in &mut tags {
        // In a game of Bridge Wars everyone's name is over their health
        // bar, in their team's colour (`arena`), and not here; and so in
        // every game fought as it is (`island::fights`); and on Knock Off's
        // ice, whose camera is too far out for a name sized by distance to
        // be read, where each is drawn as big wherever it is, in its seat's
        // colour (`knock_off`).
        let head = bodies
            .get(tag.0)
            .ok()
            .filter(|&(body, &venue, ..)| {
                venue == here
                    && !island::fights(here)
                    && here != Venue::KnockOff
                    && body.translation.distance(you.translation) <= READ_RANGE
            })
            // Sat or lying on something, their head is lower over where
            // their body is (`rest`).
            .map(|(body, _, resting, _)| body.translation + Vec3::Y * (OVER_HEAD - crate::rest::lower(resting)));
        let lift = stacked(bodies.get(tag.0).ok().and_then(|(.., aboard)| aboard), &heights);
        let point = head
            .and_then(|head| camera.world_to_viewport(&eye, head).ok())
            .filter(|point| {
                point.x >= 0.0
                    && point.y >= 0.0
                    && point.x <= window.width()
                    && point.y <= window.height()
            });
        // Scaled about its middle to the size it is seen at, and centred
        // over the head, standing on it.
        let size = node.size() * node.inverse_scale_factor();
        let scale = head.map_or(1.0, |head| scale_at(eye_at.distance(head)));
        let seen = size * scale;
        let Some(corner) = point
            .map(|point| Vec2::new(point.x - size.x * 0.5, point.y - seen.y * 0.5 - size.y * 0.5 - lift))
            .filter(|corner| corner.y + (size.y - seen.y) * 0.5 >= top)
            .filter(|&corner| {
                let name = Rect::from_center_size(corner + size * 0.5, seen);
                hidden.iter().all(|hider| hider.intersect(name).is_empty())
            })
        else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        place.set_if_neq(UiTransform {
            translation: Val2::px(corner.x, corner.y),
            scale: Vec2::splat(scale),
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_a_car_s_passengers_stand_over_its_driver_s_in_the_order_they_got_in() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let (driver, first, second, other, walker) = (entity(1), entity(2), entity(3), entity(4), entity(5));
        let rides = |car: Entity, place: u8| Some(Aboard { car, place });
        // The driver's name with a title's plate under it, so higher than
        // the rest; two in that car; someone in another car; someone on
        // their feet.
        let seen = [
            (driver, None, 30.0),
            (second, rides(driver, 1), 14.0),
            (first, rides(driver, 0), 16.0),
            (other, rides(entity(9), 0), 14.0),
            (walker, None, 14.0),
        ];
        assert_eq!(stacked(None, &seen), 0.0);
        // The first to get in stands over the driver's, the second over
        // both.
        assert_eq!(stacked(rides(driver, 0).as_ref(), &seen), 30.0);
        assert_eq!(stacked(rides(driver, 1).as_ref(), &seen), 46.0);
        // In your own car your name is not over it: its passengers' begin
        // where it would have been.
        let mine = [(first, rides(driver, 0), 16.0), (second, rides(driver, 1), 14.0)];
        assert_eq!(stacked(rides(driver, 0).as_ref(), &mine), 0.0);
        assert_eq!(stacked(rides(driver, 1).as_ref(), &mine), 16.0);
        // Another car's passengers are nothing to this one's.
        assert_eq!(stacked(rides(entity(9), 0).as_ref(), &seen), 0.0);
        // What stands over a car's names stands over them all: its
        // driver's and both its passengers', and over a car with nobody
        // else in it, its driver's alone.
        assert_eq!(stack_high(driver, &seen), 60.0);
        assert_eq!(stack_high(entity(9), &seen), 14.0);
        assert_eq!(stack_high(walker, &seen), 14.0);
        assert_eq!(stack_high(driver, &mine), 30.0);

        // What someone in a car says stands over every name over that
        // car: further up the screen by as much as the names of the
        // others in it are high there (the driver's 30, the first
        // passenger's 16, the second's 14).
        assert_eq!(others_high(driver, driver, &seen), 30.0);
        assert_eq!(others_high(first, driver, &seen), 44.0);
        assert_eq!(others_high(second, driver, &seen), 46.0);
        // Riding in it yourself, whose name is not drawn: everyone's.
        assert_eq!(others_high(entity(99), driver, &seen), 60.0);
        // On your feet, or alone in a car: nothing, as it was.
        assert_eq!(others_high(walker, walker, &seen), 0.0);
        assert_eq!(others_high(other, entity(9), &seen), 0.0);
    }

    #[test]
    fn a_name_is_full_size_near_and_smaller_by_distance_beyond() {
        assert_eq!(scale_at(FULL_AT), 1.0);
        assert_eq!(scale_at(1.0), 1.0, "never larger than laid out");
        assert!((scale_at(FULL_AT * 2.0) - 0.5).abs() < 1e-6);
        assert!((scale_at(FULL_AT * 10.0) - 0.1).abs() < 1e-6);
        // Three times as far as before 2026-10-31.
        assert_eq!(READ_RANGE, 75.0);
    }

    #[test]
    fn a_title_is_under_a_person_s_name_in_the_town_alone_and_newcomer_until_the_server_says_another() {
        let person = Member {
            id: 7,
            name: "Mochi".into(),
            look: String::new(),
            ai: false,
        };
        let computer = Member { ai: true, ..person.clone() };
        let wearers = Wearers::default();
        // Hajun: "in the main lobby". Everyone a person there, Newcomer
        // with nothing said of them, as an app from before is.
        assert_eq!(title_of(&person, Venue::Town, Venue::Town, true, &wearers), Some(Title::Newcomer));
        // Not the computer's, not offline, and in no game: theirs or yours.
        assert_eq!(title_of(&computer, Venue::Town, Venue::Town, true, &wearers), None);
        assert_eq!(title_of(&person, Venue::Town, Venue::Town, false, &wearers), None);
        for game in [Venue::Arena(roundtown_net::ArenaMap::Town), Venue::Arena(roundtown_net::ArenaMap::Mars), Venue::KnockOff, Venue::Lobby, Venue::Plot(2), Venue::BlendIn, Venue::Home] {
            assert_eq!(title_of(&person, game, game, true, &wearers), None, "{game:?}");
            assert_eq!(title_of(&person, Venue::Town, game, true, &wearers), None, "{game:?}");
        }
        // The plate is smaller than the name over it, and what stands over
        // a name goes up by about a quarter of a metre for it.
        assert!(PLATE_TEXT < TAG_TEXT * 0.7);
        assert!((0.2..0.32).contains(&PLATE_RISE), "{PLATE_RISE}");
    }
}
