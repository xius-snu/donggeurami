//! Water is drawn before every other see-through thing in the world (since
//! 2026-12-02; Hajun, of the bubble over a thing of his in his house: "the
//! ocean water through the window, it renders on top of the proximity
//! button of my furniture").
//!
//! Bevy draws what is see-through furthest first, and takes how far off a
//! thing is from one point of it, the middle of its mesh. The sea is one
//! sheet four kilometres across, and its middle is the middle of the world:
//! from a house at the edge of the town, looking out, that is behind the
//! camera, so the sea was taken for the nearest thing there is and drawn
//! last, over a bubble, someone's words or a sign's that stood in front of
//! it. (They are not written into the depth the frame keeps, being
//! see-through, so nothing else stopped it.) A pond is the same, from
//! beside its middle.
//!
//! So what carries [`DrawnFirst`], the sea and every part of a map that is
//! water, is taken to be further off than anything, the sky's own clouds and
//! stars apart (`dome`), whatever the camera's place: only in the order
//! things are drawn in. Nothing of how the water itself is drawn changes,
//! nor where it is hidden by what stands in it. (The material's own
//! `depth_bias` would have done the order too, and with it pushed the water
//! back in the frame's depth, a `StandardMaterial`'s being both; how far, a
//! phone's GPU decides.)

use bevy::core_pipeline::core_3d::{Transparent3d, TransparentSortingInfo3d};
use bevy::prelude::*;
use bevy::render::render_phase::{ViewSortedRenderPhases, sort_phase_system};
use bevy::render::sync_world::MainEntity;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};

/// Water lying in the world, the sea or a pond: of the see-through things
/// in the world, drawn first, whatever stands over it drawn after.
#[derive(Component, Clone, Copy, Default, Debug)]
pub(crate) struct DrawnFirst;

/// How much further off than it is such a thing is taken to be, in metres:
/// further than anything in the world, and nearer than the clouds and the
/// stars (`dome::CLOUDS_BEHIND`).
pub(super) const BEHIND: f32 = -5.0e5;

/// Everything that is [`DrawnFirst`], as the render world knows it.
#[derive(Resource, Default)]
struct First(Vec<MainEntity>);

pub(super) fn plugin(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .init_resource::<First>()
        .add_systems(ExtractSchedule, find)
        .add_systems(
            Render,
            put_first
                .in_set(RenderSystems::PhaseSort)
                .before(sort_phase_system::<Transparent3d>),
        );
}

fn find(mut first: ResMut<First>, waters: Extract<Query<Entity, With<DrawnFirst>>>) {
    first.0.clear();
    first.0.extend(waters.iter().map(MainEntity::from));
}

/// Has each of them sorted as [`BEHIND`] everything, just before the
/// see-through things are put in order. (Bevy keeps what it is to draw from
/// frame to frame and makes it again as a thing changes, so this is said
/// again every frame: a handful of things looked through, and a number
/// written.)
fn put_first(first: Res<First>, mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>) {
    if first.0.is_empty() {
        return;
    }
    for phase in phases.values_mut() {
        for item in phase.items.values_mut() {
            if let TransparentSortingInfo3d::Sorted { depth_bias, .. } = &mut item.sorting_info
                && *depth_bias != BEHIND
                && first.0.contains(&item.entity.1)
            {
                *depth_bias = BEHIND;
            }
        }
    }
}
