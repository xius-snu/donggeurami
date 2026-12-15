//! A Graveyard as this device draws it (since 2026-12-13; the `minions`
//! lane's): its ring, purple, lying where it was let go for everyone in the
//! game to see (Hajun: "the circular radius should be purplish design like
//! clash of clans graveyard spell effect that everyone can see, that fades
//! a bit after all 4 zombie spawn"), spreading out as it is put down, whole
//! until the fourth zombie is up, half for two seconds after, and gone
//! (`roundtown_net::bridge_wars::black::graveyard::ring_strength`).
//!
//! Which rings lie is the server's online (`Graveyards`, on its game's own
//! entity) and this device's own game's offline ([`Rings`], which
//! `arena/black/walkers.rs` keeps); each is drawn by its age on the town's
//! clock, so that one sent late is drawn as far on as it is. The zombies
//! themselves are bodies (`arena::units`), painted as sudden death's are
//! (`arena/black/graveyard.rs`); what it does offline is
//! `arena/black/graveyard.rs`'s, online `server/src/arena/black/
//! graveyard.rs`'s. Its picture is `hud/black.rs`'s, its words and colours
//! `ui.ron`'s `black.graveyard`.
//!
//! **Since 2026-12-15 its zombies go a minute after the throw**
//! (`graveyard::GHOULS_GO`), and flicker for their last five seconds on
//! every device, their bars with them ([`drawn`]: Hajun, offered it
//! against a timer over each head, "ye just do flicker then"), by each
//! one's end as the server sends it (`UnitSeen::ends`) against the town's
//! clock: `island::show_where_i_am` draws a body by it, `arena::place_tags`
//! its bar.

use std::collections::HashMap;

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::UnitSeen;
use roundtown_net::bridge_wars::black::graveyard::{FLICKER_SECS, GRAVEYARD_RADIUS, Graveyards, RING_LASTS, ring_spread, ring_strength};

use crate::Player;
use crate::clock::TownClock;
use crate::island::Venue;
use crate::range;
use crate::ui::ui;

/// How high over the ground under its middle the ring lies, in metres
/// (mine): clear of the ground's own small bumps, seen from overhead.
const RING_OVER: f32 = 0.06;

/// How often a zombie flickers in its last [`FLICKER_SECS`], in times a
/// second, as they begin and as they end, quickening between (mine, as a
/// thing about to go blinks in many games: slow enough at first to be
/// seen for a flicker, fast at the last); and how much of each time it is
/// drawn.
const FLICKER_FROM: f32 = 2.5;
const FLICKER_TO: f32 = 8.0;
const FLICKER_DRAWN: f32 = 0.6;

/// Whether a unit seen as `seen` is drawn at `now` by the town's clock
/// (the server's online, this device's own offline): always, but in the
/// last [`FLICKER_SECS`] before its end, if it has one (a Graveyard's
/// zombie, since 2026-12-15, `UnitSeen::ends`), when it flickers
/// ([`flickers_on`]).
pub(crate) fn drawn(seen: &UnitSeen, now: f64) -> bool {
    seen.ends.is_none_or(|ends| flickers_on((ends - now) as f32))
}

/// Whether something with `left` seconds before it goes is drawn: always
/// with more than [`FLICKER_SECS`] left, and then on and off, first
/// [`FLICKER_FROM`] times a second and last [`FLICKER_TO`], drawn the first
/// [`FLICKER_DRAWN`] of each time, so that it is drawn as it begins to.
fn flickers_on(left: f32) -> bool {
    if left > FLICKER_SECS {
        return true;
    }
    let into = (FLICKER_SECS - left).max(0.0);
    let times = FLICKER_FROM * into + (FLICKER_TO - FLICKER_FROM) * into * into / (2.0 * FLICKER_SECS);
    times.fract() < FLICKER_DRAWN
}

/// The rings of this device's own game, offline: each by its thrower's
/// seat, its middle, and when it was put down by the town's clock. Kept by
/// `arena/black/walkers.rs`; none online, where the server says.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Rings(pub(crate) Vec<(u8, Vec3, f64)>);

/// A ring drawn: which (its thrower's seat and when it was put down, to the
/// bit), its two sheets' own looks, and how strong and how far spread it
/// was last drawn.
#[derive(Component)]
struct RingOf {
    key: (u8, u64),
    fill: Handle<StandardMaterial>,
    outline: Handle<StandardMaterial>,
    drawn: (f32, f32),
}

/// The ring's two sheets, made once: its fill and its outline.
#[derive(Resource)]
struct Sheets {
    fill: Handle<Mesh>,
    outline: Handle<Mesh>,
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Rings>().add_systems(Startup, make_sheets).add_systems(Update, draw);
}

fn make_sheets(mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    let (fill, outline, _) = range::disc(GRAVEYARD_RADIUS);
    commands.insert_resource(Sheets {
        fill: meshes.add(fill),
        outline: meshes.add(outline),
    });
}

/// Every ring lying drawn, online the server's and offline this device's
/// game's: each spawned as it comes, on the game's island with you, spread
/// and faded by its age, written only as that changes, and despawned as
/// it goes or once it has faded out.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    town: Res<TownClock>,
    offline: Res<Rings>,
    told: Query<&Graveyards, With<Remote>>,
    me: Query<&Venue, With<Player>>,
    sheets: Option<Res<Sheets>>,
    mut drawn: Query<(Entity, &mut RingOf, &mut Transform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Some(sheets) = sheets else {
        return;
    };
    let now = town.now();
    let lying: Vec<(u8, Vec3, f64)> = match told.iter().find(|rings| !rings.0.is_empty()) {
        Some(rings) => rings.0.iter().map(|&(seat, at, since)| (seat, Vec3::from_array(at), since)).collect(),
        None => offline.0.clone(),
    };
    let mut wanted: HashMap<(u8, u64), (Vec3, f32)> = lying
        .iter()
        .map(|&(seat, at, since)| ((seat, since.to_bits()), (at, (now - since) as f32)))
        .filter(|(_, (_, age))| *age < RING_LASTS)
        .collect();
    let colours = &ui().black.graveyard;
    for (entity, mut ring, mut place) in &mut drawn {
        let Some((_, age)) = wanted.remove(&ring.key) else {
            commands.entity(entity).despawn();
            continue;
        };
        let strength = ring_strength(age.max(0.0));
        let spread = ring_spread(age.max(0.0)).max(0.05);
        let scale = Vec3::new(spread, 1.0, spread);
        if place.scale != scale {
            place.scale = scale;
        }
        if (ring.drawn.0 - strength).abs() > 0.01 || ring.drawn.1 != spread {
            ring.drawn = (strength, spread);
            for (handle, colour) in [(&ring.fill, colours.ring_fill), (&ring.outline, colours.ring_outline)] {
                if let Some(mut material) = materials.get_mut(handle) {
                    material.base_color = range::bright(colour.with_alpha(colour.alpha() * strength));
                }
            }
        }
    }
    let Ok(&venue) = me.single() else {
        return;
    };
    for (key, (at, age)) in wanted {
        let strength = ring_strength(age.max(0.0));
        let spread = ring_spread(age.max(0.0)).max(0.05);
        let fill = materials.add(range::look(colours.ring_fill.with_alpha(colours.ring_fill.alpha() * strength)));
        let outline = materials.add(range::look(colours.ring_outline.with_alpha(colours.ring_outline.alpha() * strength)));
        commands
            .spawn((
                Name::new("Graveyard ring"),
                RingOf {
                    key,
                    fill: fill.clone(),
                    outline: outline.clone(),
                    drawn: (strength, spread),
                },
                Transform::from_translation(at + Vec3::Y * RING_OVER).with_scale(Vec3::new(spread, 1.0, spread)),
                Visibility::default(),
                venue,
            ))
            .with_children(|ring| {
                ring.spawn((Mesh3d(sheets.fill.clone()), MeshMaterial3d(fill), Transform::default(), NotShadowCaster, NotShadowReceiver));
                ring.spawn((
                    Mesh3d(sheets.outline.clone()),
                    MeshMaterial3d(outline),
                    Transform::from_xyz(0.0, 0.002, 0.0),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            });
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::units::UnitKind;

    use super::*;

    fn ghoul(ends: Option<f64>) -> UnitSeen {
        UnitSeen {
            id: 1,
            kind: UnitKind::Ghoul,
            owner: 0,
            health: 60.0,
            full: 60.0,
            down: None,
            unseen: false,
            giant: false,
            ends,
        }
    }

    #[test]
    fn a_zombie_is_drawn_till_its_last_five_seconds_and_then_flickers_quicker_and_quicker() {
        // One with no end, and one with more than five seconds left: drawn.
        assert!(drawn(&ghoul(None), 1_000.0));
        assert!(drawn(&ghoul(Some(1_060.0)), 1_000.0));
        assert!(drawn(&ghoul(Some(1_005.0)), 1_000.0), "drawn as its flicker begins");
        // In its last five seconds, by the hundredth of a second: hidden
        // some of the time and drawn some, every one of them, and changing
        // more often in the last second than in the first.
        let at = |left: f32| flickers_on(left);
        let changes = |from: f32, to: f32| {
            let steps = ((from - to) * 100.0).round() as usize;
            (0..steps).filter(|step| at(from - *step as f32 / 100.0) != at(from - (*step + 1) as f32 / 100.0)).count()
        };
        let hidden = (0..500).filter(|step| !at(5.0 - *step as f32 / 100.0)).count();
        assert!((120..=260).contains(&hidden), "hidden {hidden} hundredths of the 500");
        let (first, last) = (changes(5.0, 4.0), changes(1.0, 0.0));
        assert!(first >= 4 && last > first, "{first} changes in its first second, {last} in its last");
        assert!(last <= 20, "{last} changes in its last second: a flicker, not a shimmer");
    }
}
