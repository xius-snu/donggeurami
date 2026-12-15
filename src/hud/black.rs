//! The pictures of the Black Market's nine things (since 2026-12-13), on
//! their stall's cards and on the buttons they are used from: each drawn
//! here, in a function of its own, as the rest of [`super::Picture`]'s
//! are, white on clear for its card and its button to tint
//! (`market::look_of`). Each is what the brief for them asks, drawn as
//! simply as it will read on a button: the shapes are mine.

use bevy::prelude::*;

use super::{box_distance, circle_distance, drawn, line_distance, polygon_distance};

/// `at` as a shape turned by `angle` (radians, a turn to the left the
/// greater) sees it: turned back by as much.
fn turned(at: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    Vec2::new(at.x * cos + at.y * sin, -at.x * sin + at.y * cos)
}

/// How far `at` is from the edge of an ellipse round `middle` reaching
/// `reach` across and up: near enough, for one this flat.
fn ellipse_distance(at: Vec2, middle: Vec2, reach: Vec2) -> f32 {
    (((at - middle) / reach).length() - 1.0) * reach.min_element()
}

/// Ground Slam: a fist coming down, knuckles first (four round knuckles at
/// its foot, short cuts up between them, the thumb's band across it, the
/// wrist over it, a cuff round that), with a line of its speed either
/// side, onto a ring on the ground seen aslant, cracked where it lands.
pub(super) fn slam() -> Image {
    drawn(|at| {
        let ring = ellipse_distance(at, Vec2::new(0.0, -0.66), Vec2::new(0.84, 0.24)).abs() - 0.06;
        let cracks = [
            (Vec2::new(-0.05, -0.66), Vec2::new(-0.32, -0.58)),
            (Vec2::new(-0.32, -0.58), Vec2::new(-0.48, -0.7)),
            (Vec2::new(0.06, -0.66), Vec2::new(0.3, -0.76)),
            (Vec2::new(0.3, -0.76), Vec2::new(0.52, -0.68)),
            (Vec2::new(0.0, -0.68), Vec2::new(0.08, -0.84)),
        ]
        .into_iter()
        .map(|(from, to)| line_distance(at, from, to) - 0.04)
        .fold(f32::INFINITY, f32::min);
        let ground = ring.min(cracks);
        let knuckles = [-0.27, -0.09, 0.09, 0.27]
            .into_iter()
            .map(|x| circle_distance(at, Vec2::new(x, -0.28), 0.105))
            .fold(f32::INFINITY, f32::min);
        let mut fist = (box_distance(at - Vec2::new(0.0, 0.02), Vec2::new(0.34, 0.24)) - 0.06).min(knuckles);
        for x in [-0.18, 0.0, 0.18] {
            fist = fist.max(-box_distance(at - Vec2::new(x, -0.36), Vec2::new(0.022, 0.1)));
        }
        let fist = fist.max(-box_distance(at - Vec2::new(-0.04, 0.02), Vec2::new(0.28, 0.028)));
        let wrist = box_distance(at - Vec2::new(0.0, 0.52), Vec2::new(0.22, 0.22)) - 0.02;
        let cuff = box_distance(at - Vec2::new(0.0, 0.3), Vec2::new(0.5, 0.035));
        let hand = fist.min(wrist.max(-cuff));
        let speed = line_distance(at, Vec2::new(-0.66, -0.05), Vec2::new(-0.66, 0.6))
            .min(line_distance(at, Vec2::new(0.66, -0.05), Vec2::new(0.66, 0.6)))
            - 0.04;
        hand.min(ground).min(speed)
    })
}

/// RC Bomb: a small car from its side, a window in its cabin, its two
/// wheels clear of its body, and its aerial up from its back with the
/// light on its tip (Hajun's `rcbombcar.blend` has an aerial and a red
/// light that blinks on it).
pub(super) fn rc() -> Image {
    drawn(|at| {
        let body = box_distance(at - Vec2::new(0.0, -0.28), Vec2::new(0.74, 0.17)) - 0.07;
        let cabin = polygon_distance(
            at,
            &[Vec2::new(-0.44, -0.14), Vec2::new(0.28, -0.14), Vec2::new(0.14, 0.2), Vec2::new(-0.34, 0.2)],
        ) - 0.03;
        let window = polygon_distance(
            at,
            &[Vec2::new(-0.3, -0.06), Vec2::new(0.17, -0.06), Vec2::new(0.08, 0.12), Vec2::new(-0.24, 0.12)],
        );
        let mut car = body.min(cabin).max(-window);
        let mut wheels = f32::INFINITY;
        for x in [-0.44, 0.44] {
            let middle = Vec2::new(x, -0.5);
            wheels = wheels.min(circle_distance(at, middle, 0.2).max(-circle_distance(at, middle, 0.07)));
            car = car.max(-circle_distance(at, middle, 0.27));
        }
        let aerial = line_distance(at, Vec2::new(0.5, -0.12), Vec2::new(0.72, 0.66)) - 0.03;
        let light = circle_distance(at, Vec2::new(0.73, 0.74), 0.1);
        car.min(wheels).min(aerial).min(light)
    })
}

/// Sleep Dart: a dart flying up to the right, its point, its barrel, its
/// shaft and its flights.
pub(super) fn dart() -> Image {
    drawn(|at| {
        let at = turned(at, 35f32.to_radians());
        let point = polygon_distance(at, &[Vec2::new(0.42, 0.1), Vec2::new(0.98, 0.0), Vec2::new(0.42, -0.1)]);
        let barrel = box_distance(at - Vec2::new(0.22, 0.0), Vec2::new(0.22, 0.1)) - 0.035;
        let shaft = box_distance(at - Vec2::new(-0.25, 0.0), Vec2::new(0.3, 0.04));
        let flights = polygon_distance(
            at,
            &[
                Vec2::new(-0.38, 0.0),
                Vec2::new(-0.8, 0.38),
                Vec2::new(-0.98, 0.38),
                Vec2::new(-0.8, 0.0),
                Vec2::new(-0.98, -0.38),
                Vec2::new(-0.8, -0.38),
            ],
        );
        point.min(barrel).min(shaft).min(flights) - 0.01
    })
}

/// EMP: a pulse going out, a ring broken at its four diagonals round a
/// whole one, and a bolt of lightning in the middle.
pub(super) fn emp() -> Image {
    drawn(|at| {
        let gaps = (0..4)
            .map(|quarter| {
                let across = turned(at, std::f32::consts::FRAC_PI_4 + quarter as f32 * std::f32::consts::FRAC_PI_2);
                box_distance(across - Vec2::new(0.84, 0.0), Vec2::new(0.2, 0.09))
            })
            .fold(f32::INFINITY, f32::min);
        let outer = ((at.length() - 0.84).abs() - 0.065).max(-gaps);
        let inner = (at.length() - 0.62).abs() - 0.04;
        let bolt = polygon_distance(
            at,
            &[
                Vec2::new(0.12, 0.48),
                Vec2::new(-0.24, -0.04),
                Vec2::new(-0.02, -0.04),
                Vec2::new(-0.12, -0.48),
                Vec2::new(0.24, 0.06),
                Vec2::new(0.02, 0.06),
            ],
        ) - 0.02;
        outer.min(inner).min(bolt)
    })
}

/// Graveyard: a gravestone, round at its top, a cross cut through it,
/// standing on its mound.
pub(super) fn graveyard() -> Image {
    drawn(|at| {
        let stone = box_distance(at - Vec2::new(0.0, -0.18), Vec2::new(0.46, 0.52)).min(circle_distance(at, Vec2::new(0.0, 0.34), 0.46)) - 0.02;
        let cross = box_distance(at - Vec2::new(0.0, 0.12), Vec2::new(0.065, 0.3))
            .min(box_distance(at - Vec2::new(0.0, 0.22), Vec2::new(0.21, 0.065)));
        let clear = ellipse_distance(at, Vec2::new(0.0, -0.84), Vec2::new(0.96, 0.22));
        let mound = ellipse_distance(at, Vec2::new(0.0, -0.86), Vec2::new(0.9, 0.16));
        stone.max(-cross).max(-clear).min(mound)
    })
}

/// Knight: a knight's great helm from the front, its visor a T cut
/// through it, and the holes it breathes through either side.
pub(super) fn knight() -> Image {
    drawn(|at| {
        let dome = circle_distance(at, Vec2::new(0.0, 0.06), 0.66);
        let lower = box_distance(at - Vec2::new(0.0, -0.3), Vec2::new(0.62, 0.44)) - 0.04;
        let visor = box_distance(at - Vec2::new(0.0, 0.06), Vec2::new(0.48, 0.065))
            .min(box_distance(at - Vec2::new(0.0, -0.2), Vec2::new(0.065, 0.26)));
        let holes = [0.26, 0.4, -0.26, -0.4]
            .into_iter()
            .flat_map(|x| [-0.34, -0.5].map(|y| Vec2::new(x, y)))
            .map(|hole| circle_distance(at, hole, 0.045))
            .fold(f32::INFINITY, f32::min);
        dome.min(lower).max(-visor).max(-holes)
    })
}

/// Giant Potion: a round flask, bigger in its picture than the potions'
/// (`Picture::Flask`), with an arrow up cut through it.
pub(super) fn giant() -> Image {
    drawn(|at| {
        let body = circle_distance(at, Vec2::new(0.0, -0.24), 0.72);
        let neck = box_distance(at - Vec2::new(0.0, 0.58), Vec2::new(0.17, 0.22));
        let lip = box_distance(at - Vec2::new(0.0, 0.86), Vec2::new(0.3, 0.07)) - 0.02;
        let arrow = polygon_distance(
            at,
            &[
                Vec2::new(0.0, 0.3),
                Vec2::new(0.34, -0.06),
                Vec2::new(0.13, -0.06),
                Vec2::new(0.13, -0.62),
                Vec2::new(-0.13, -0.62),
                Vec2::new(-0.13, -0.06),
                Vec2::new(-0.34, -0.06),
            ],
        );
        body.min(neck).min(lip).max(-arrow)
    })
}

/// Lucky Box: a box with its lid on, a question mark cut through its
/// front.
pub(super) fn lucky() -> Image {
    drawn(|at| {
        let body = box_distance(at - Vec2::new(0.0, -0.22), Vec2::new(0.66, 0.55)) - 0.04;
        let lid = box_distance(at - Vec2::new(0.0, 0.52), Vec2::new(0.78, 0.12)) - 0.03;
        // The question mark: a ring with its lower left away, a stem down
        // from where it ends, and the dot.
        let (middle, radius, half) = (0.02, 0.19, 0.07);
        let hook = ((at - Vec2::new(0.0, middle)).length() - radius).abs() - half;
        let hook = hook.max(-(at.x.max(at.y - middle)));
        let stem = box_distance(at - Vec2::new(0.0, middle - radius - 0.07), Vec2::new(half, 0.09));
        let dot = circle_distance(at, Vec2::new(0.0, middle - radius - 0.33), 0.08);
        body.min(lid).max(-hook.min(stem).min(dot))
    })
}

/// Lifeline (the Life Grip until 2026-12-15): a hand reaching up and out
/// of a spiral, open, its fingers spread, on its arm.
pub(super) fn grip() -> Image {
    drawn(|at| {
        // The spiral, two turns out from its middle, down on the left.
        let middle = Vec2::new(-0.5, -0.5);
        let (from, grows) = (0.03, 0.36 / (4.0 * std::f32::consts::PI));
        let round = at - middle;
        let angle = round.y.atan2(round.x).rem_euclid(std::f32::consts::TAU);
        let spiral = (0..3)
            .map(|turn| angle + std::f32::consts::TAU * turn as f32)
            .filter(|angle| *angle <= 4.0 * std::f32::consts::PI)
            .map(|angle| (round.length() - (from + grows * angle)).abs())
            .fold(f32::INFINITY, f32::min)
            - 0.05;
        let end = middle + Vec2::new(from + grows * 4.0 * std::f32::consts::PI, 0.0);
        let arm = line_distance(at, end, Vec2::splat(0.3 - 0.2 * std::f32::consts::FRAC_1_SQRT_2)) - 0.08;
        // The hand, turned up and to the right, and a quarter bigger than
        // it is drawn: its palm, four fingers fanned out and its thumb.
        const BIGGER: f32 = 1.25;
        let hand = turned(at - Vec2::new(0.32, 0.32), -std::f32::consts::FRAC_PI_4) / BIGGER;
        let palm = box_distance(hand - Vec2::new(0.0, -0.02), Vec2::new(0.2, 0.18)) - 0.06;
        let fingers = [(-0.16, 0.26, 0.18), (-0.055, 0.31, 0.06), (0.055, 0.31, -0.06), (0.16, 0.27, -0.18)]
            .into_iter()
            .map(|(x, long, tilt)| {
                let finger = turned(hand - Vec2::new(x, 0.14), tilt);
                box_distance(finger - Vec2::new(0.0, long * 0.5), Vec2::new(0.03, long * 0.5)) - 0.022
            })
            .fold(f32::INFINITY, f32::min);
        let thumb = turned(hand - Vec2::new(-0.24, -0.02), (-55f32).to_radians());
        let thumb = box_distance(thumb - Vec2::new(0.0, 0.1), Vec2::new(0.035, 0.13)) - 0.022;
        let hand = palm.min(fingers).min(thumb) * BIGGER;
        spiral.min(arm).min(hand)
    })
}

/// A skull, what the Black Market is paid in (since 2026-12-15, Hajun's:
/// "ok go with the middle skull option", the shorter of three drawn for
/// him that day, the first "a bit too tall/long"): a head and a jaw run
/// into each other, two round eyes, a nose cut as a small triangle
/// pointing down, and three cuts up between the teeth; nearly as wide as
/// it is tall, filling its picture as the stones do theirs (its taller
/// side 0.86 of the way to the edge), for its row under them top left.
/// Not a thing on a button: in the row and on the stall's cards
/// (`market`), by [`super::item_picture`].
pub(super) fn skull() -> Image {
    drawn(skull_distance)
}

/// How far `at` is from the edge of [`skull`]'s shape, as `drawn` takes
/// it: the mock-up's shape, drawn in a space of its own, moved and made
/// bigger to fill the picture as it was fitted to the stones.
fn skull_distance(at: Vec2) -> f32 {
    /// Where the shape's middle is in its own space, and how much bigger
    /// it is drawn than it is there.
    const MIDDLE: Vec2 = Vec2::new(0.0, 0.015_625);
    const BIGGER: f32 = 1.156_454;
    /// Half the width of a cut between the teeth.
    const LINE: f32 = 0.045;
    // A smooth union, which runs the head into the jaw (Inigo Quilez's
    // polynomial `smin`).
    let joined = |a: f32, b: f32, k: f32| {
        let h = (k - (a - b).abs()).max(0.0) / k;
        a.min(b) - h * h * k * 0.25
    };
    let at = at / BIGGER + MIDDLE;
    let head = ellipse_distance(at, Vec2::new(0.0, 0.12), Vec2::new(0.72, 0.64));
    let jaw = box_distance(at - Vec2::new(0.0, -0.47), Vec2::new(0.43 - 0.12, 0.25 - 0.12)) - 0.12;
    let bone = joined(head, jaw, 0.30);
    let eyes = circle_distance(at, Vec2::new(-0.29, 0.02), 0.20).min(circle_distance(at, Vec2::new(0.29, 0.02), 0.20));
    let nose = polygon_distance(at, &[Vec2::new(-0.085, -0.17), Vec2::new(0.0, -0.33), Vec2::new(0.085, -0.17)]) - 0.012;
    let teeth = [-0.15, 0.0, 0.15]
        .into_iter()
        .map(|x| line_distance(at, Vec2::new(x, -0.50), Vec2::new(x, -1.5)))
        .fold(f32::INFINITY, f32::min);
    bone.max(-eyes).max(-nose).max(LINE - teeth) * BIGGER
}
