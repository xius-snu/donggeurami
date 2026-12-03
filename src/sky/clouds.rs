//! The clouds: the picture they are drawn from, where each hangs in the sky
//! and what its corners are told, which `dome` makes one mesh of and
//! `clouds.wgsl` draws.
//!
//! **A cloud is one flat card facing the eye, with a picture of a whole
//! cloud on it** (since 2026-12-04). Hajun, of the clouds drawn flat the
//! day before, round lobes with a clean edge: "the clouds are so
//! unaethetic. i think one problem is that u are not connecting some
//! circles that should be "merged" ... so it just looks like pokadots in
//! some places, and the shape is too weird. and also clouds are not that
//! clear edge hape but kind of like smudged(?) with fady unsharpp edges.
//! also some part of the cloud is way too thin, some shape is way too
//! irregular and fat and ugly ... i dont think ai is a good designer for my
//! taste. i think u should try to research online if there is any some kind
//! of code that someone made for cloud ... like genshin impact style of
//! fluffy mushy regular sized natural shape clouds"; "also clouds should
//! not take up too much graphic or computing power too"; and "i actually
//! like the first version of the cloud you made ... the best out of the
//! ones you tried till now".
//!
//! What was found: that game's clouds have no code to be had, being
//! painted pictures on cards; the nearest thing made by someone and open is
//! a replica of them (votizlov/2d_clouds, MIT), whose way is **a picture of
//! a cloud with a soft edge, a second one of which way its surface faces at
//! every dot, and the light choosing between a few soft tones by that**.
//! That way is this one. Its pictures are of unknown making and none of
//! them, nor anyone else's, is in the game: ours are baked by
//! `clouds_bake.py`, beside this, out of **the first sky's own heaps**
//! (2026-12-02, the ones he liked best): a row of round puffs along a flat
//! foot, bigger toward the peak, more heaped on those, smaller ones budding
//! out of every one, all run into one another so that no circle stands
//! apart, pushed about and frayed by noise, held as a small volume of mist
//! and looked through once. `clouds.png` is twelve such heaps, seen from
//! the side, and eight puffs to be looked up at from under.
//!
//! **Each dot of the picture** is four numbers: red and green, which way
//! the cloud's surface faces there, across the card and up it; blue, how
//! much light reaches it from above through the cloud; alpha, how solid the
//! cloud is. The shader reads it once for each dot it draws and that is all
//! a cloud costs: a card is eight corners cut close round its cloud
//! ([`Cards::trim`]), thirty-five of them in all, where the flat clouds
//! were 621 lobes and the heaps of balls before them 39,100 corners.
//!
//! **Where they hang is the first sky's layout** ([`sky_of_clouds`]): nine
//! banks far off along the horizon with their feet in the haze, ten heaps
//! over the lower sky, six smaller ones higher up and nearer, each the
//! same heap at another size, which is what "regular sized" is; and of
//! what he asked for after it, what still stands: each ring drifting
//! twice as fast (2026-12-02: "i want the cloud to move a bit more"), and
//! ten puffs high overhead ("add some cloud above too"). The heart of that
//! day, turned off the day after ("i dont like the heart cloud, remove
//! it"), was a shape of the balls and then of the lobes, and went with
//! them: 38c82bf has it.
//!
//! **No more of the sky than before**: the balls of the first sky covered
//! 7,715 square degrees between them, as the eye sees them, 2,722 in the
//! one look of the camera's with the most in it, and how much is drawn
//! see-through is what the clouds cost; a test keeps these cards under
//! that, counting all of each card and not only the cloud on it.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType};
use bevy::math::{Vec2, Vec3};
use bevy::prelude::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::{dir_from_elev_azim, hash01, lerp};

/// The picture, compiled in (a `static`, as everything big compiled in is:
/// a `const` of a file's bytes is written into the phone's library again by
/// every part of it that names it).
static PICTURE: &[u8] = include_bytes!("clouds.png");

/// How the picture is laid out, which `clouds_bake.py` has too: slots of so
/// many dots, so many across and down; the first [`HEAPS`] hold a heap
/// each, and each slot after them two puffs side by side.
const CARD_WIDE: usize = 512;
const CARD_HIGH: usize = 256;
const ACROSS: usize = 4;
const DOWN: usize = 4;
const HEAPS: usize = 12;
const PUFFS: usize = 8;
/// A cloud is one wide; its card shows this much across.
const SPAN: f32 = 1.16;
/// How far up its card a heap's flat foot is, in the cloud's widths.
const FOOT: f32 = 0.085;

/// How many sizes of the picture the GPU has: itself and three smaller,
/// the smallest an eighth of it each way. A cloud is never drawn smaller
/// than that; and no further, because from a sixteenth on a dot at the
/// edge of one slot would be half its neighbour's.
const LEVELS: u32 = 4;

/// How many corners a card has, and how many dots clear of its cloud they
/// are cut.
const CORNERS: usize = 8;
const CLEAR: f32 = 3.0;

/// How many times round the sky in an hour each ring of clouds drifts, the
/// nearer the quicker: a whole number each, the frame's time going back to
/// nothing every hour (`clouds.wgsl`). Twice what the first sky's were (1,
/// 2 and 3; Hajun, 2026-12-02: "i want the cloud to move a bit more"): the
/// far ones cross the screen in eight minutes, the near in under three.
const FAR_DRIFT: f32 = 2.0;
const LOWER_DRIFT: f32 = 4.0;
const HIGH_DRIFT: f32 = 6.0;
const OVERHEAD_DRIFT: f32 = 5.0;

/// The clouds high overhead: how far round the sky each is and how high,
/// in degrees, and how wide. (Hajun, 2026-12-02: "it seems there is not
/// much cloud directly above the sky, so add some cloud above too".)
const OVERHEAD: [(f32, f32, f32); 10] = [
    (40.0, 77.0, 19.0),
    (84.0, 66.0, 24.0),
    (124.0, 56.0, 30.0),
    (166.0, 71.0, 22.0),
    (204.0, 55.0, 32.0),
    (240.0, 67.0, 25.0),
    (278.0, 78.0, 20.0),
    (306.0, 58.0, 30.0),
    (338.0, 69.0, 22.0),
    (4.0, 84.0, 16.0),
];

// ------------------------------------------------------------ the picture

/// What a picture is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// A heap on a flat foot, seen from the side.
    Heap,
    /// A puff with no foot, seen from underneath: what hangs high overhead,
    /// where a heap would be looked up at from under its foot.
    Puff,
}

/// Where one picture is in the whole of them: its top left dot, and how
/// many dots wide and high it is.
#[derive(Clone, Copy, Debug)]
struct Slot {
    left: usize,
    top: usize,
    wide: usize,
    high: usize,
}

impl Kind {
    /// How many pictures there are of it.
    #[cfg(test)]
    fn pictures(self) -> usize {
        match self {
            Kind::Heap => HEAPS,
            Kind::Puff => PUFFS,
        }
    }

    /// Where the `picture`th of it is.
    fn slot(self, picture: usize) -> Slot {
        match self {
            Kind::Heap => Slot {
                left: picture % ACROSS * CARD_WIDE,
                top: picture / ACROSS * CARD_HIGH,
                wide: CARD_WIDE,
                high: CARD_HIGH,
            },
            Kind::Puff => {
                let slot = HEAPS + picture / 2;
                Slot {
                    left: slot % ACROSS * CARD_WIDE + picture % 2 * (CARD_WIDE / 2),
                    top: slot / ACROSS * CARD_HIGH,
                    wide: CARD_WIDE / 2,
                    high: CARD_HIGH,
                }
            }
        }
    }
}

/// The picture, opened: four bytes to a dot, row by row from the top.
pub(super) struct Cards {
    wide: usize,
    high: usize,
    dots: Vec<u8>,
}

impl Cards {
    /// Opens the picture compiled in.
    pub(super) fn open() -> Self {
        let image = Image::from_buffer(
            PICTURE,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            // As the numbers are: nothing in it is a colour.
            false,
            ImageSampler::Default,
            RenderAssetUsages::RENDER_WORLD,
        )
        .expect("the clouds' picture is a PNG");
        let (wide, high) = (image.width() as usize, image.height() as usize);
        let plain = image.texture_descriptor.format == TextureFormat::Rgba8Unorm;
        let dots = image.data.expect("the clouds' picture has its bytes");
        assert!(
            plain && wide == ACROSS * CARD_WIDE && high == DOWN * CARD_HIGH && dots.len() == wide * high * 4,
            "the clouds' picture is not as `clouds_bake.py` makes it: {wide} by {high}"
        );
        Self { wide, high, dots }
    }

    /// How solid the picture is at a dot of a slot.
    fn solid(&self, slot: Slot, x: usize, y: usize) -> u8 {
        self.dots[((slot.top + y) * self.wide + slot.left + x) * 4 + 3]
    }

    /// The eight corners that hold all there is of the cloud in a slot, in
    /// the slot's own dots, across from its left and down from its top:
    /// how far the cloud reaches each of eight ways, and a little
    /// ([`CLEAR`]). Half a card is empty sky round its cloud, and every dot
    /// of a card costs what a dot of cloud does.
    fn trim(&self, slot: Slot) -> [Vec2; CORNERS] {
        let ways: [Vec2; CORNERS] = std::array::from_fn(|side| Vec2::from_angle(side as f32 * TAU / CORNERS as f32));
        let mut reach = [f32::NEG_INFINITY; CORNERS];
        for y in 0..slot.high {
            // (The first and the last of a row are all of it that can be
            // the furthest any way.)
            let Some(first) = (0..slot.wide).find(|&x| self.solid(slot, x, y) > 0) else {
                continue;
            };
            let last = (0..slot.wide).rev().find(|&x| self.solid(slot, x, y) > 0).unwrap_or(first);
            for x in [first, last] {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                for (reach, way) in reach.iter_mut().zip(ways) {
                    *reach = reach.max(at.dot(way));
                }
            }
        }
        let within = Vec2::new(slot.wide as f32, slot.high as f32);
        std::array::from_fn(|side| {
            // Where this side and the next meet.
            let (a, b) = (ways[side], ways[(side + 1) % CORNERS]);
            let (reach_a, reach_b) = (reach[side] + CLEAR, reach[(side + 1) % CORNERS] + CLEAR);
            let meet = Vec2::new(reach_a * b.y - reach_b * a.y, a.x * reach_b - b.x * reach_a) / a.perp_dot(b);
            meet.clamp(Vec2::ZERO, within)
        })
    }

    /// The picture as the GPU has it, with its smaller sizes ([`LEVELS`]),
    /// which a cloud small on the screen is read from so that its edge does
    /// not glitter as it drifts.
    pub(super) fn picture(self) -> Image {
        let mut data = Vec::with_capacity(self.dots.len() * 4 / 3 + 16);
        let (mut wide, mut high) = (self.wide, self.high);
        let mut level = self.dots;
        for size in 0..LEVELS {
            data.extend_from_slice(&level);
            if size + 1 < LEVELS {
                level = halved(&level, wide, high);
                (wide, high) = (wide / 2, high / 2);
            }
        }
        let mut image = Image::new_uninit(
            Extent3d {
                width: self.wide as u32,
                height: self.high as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            // As the numbers are: nothing here is a colour.
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = LEVELS;
        image.data = Some(data);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            ..Default::default()
        });
        image
    }
}

/// A picture at half its size each way: each dot the four it is made of,
/// its first three numbers weighed by how solid each of the four is, so
/// that the empty sky beside a cloud's edge, which has no numbers of its
/// own, does not darken the edge as the cloud gets smaller.
fn halved(level: &[u8], wide: usize, high: usize) -> Vec<u8> {
    let (half_wide, half_high) = (wide / 2, high / 2);
    let mut out = Vec::with_capacity(half_wide * half_high * 4);
    for y in 0..half_high {
        for x in 0..half_wide {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(right, down)| ((y * 2 + down) * wide + x * 2 + right) * 4);
            let solid: u32 = four.iter().map(|&at| u32::from(level[at + 3])).sum();
            for channel in 0..3 {
                let value = if solid > 0 {
                    let weighed: u32 = four.iter().map(|&at| u32::from(level[at + channel]) * u32::from(level[at + 3])).sum();
                    (weighed + solid / 2) / solid
                } else {
                    (four.iter().map(|&at| u32::from(level[at + channel])).sum::<u32>() + 2) / 4
                };
                out.push(value as u8);
            }
            out.push(((solid + 2) / 4) as u8);
        }
    }
    out
}

// ------------------------------------------------------- the sky of them

/// A cloud: which picture, and where it hangs.
#[derive(Clone, Copy, Debug)]
struct Cloud {
    kind: Kind,
    /// Which of its kind's pictures, and whether the other way round.
    picture: usize,
    mirrored: bool,
    /// Where it hangs at the start of an hour: how far round the sky and
    /// how high, in radians (a heap's foot, the middle of a puff), and how
    /// far off.
    azimuth: f32,
    elevation: f32,
    distance: f32,
    /// How wide it is.
    width: f32,
    /// How far round on itself it is turned, in radians: a puff, which has
    /// no way up. A heap stands upright.
    spin: f32,
    /// How many times round the sky it drifts in an hour: a whole number.
    drift: f32,
    /// How brightly it is lit beside the rest, about 1.
    bright: f32,
    /// How far off it is, from 0 to 1: how much of the low sky's colour it
    /// takes.
    far: f32,
}

/// Every cloud in the sky, as the first sky of 2026-12-02 had them, to the
/// number: banks far off along the horizon, their feet in the haze; heaps
/// over the lower sky; a few smaller ones higher up, nearer; each ring
/// drifting the same way, the nearer the quicker. And puffs high overhead,
/// which that sky had none of.
fn sky_of_clouds() -> Vec<Cloud> {
    // How many, how wide, how high in degrees, how far off, how fast, how
    // bright and how far gone into the sky's colour.
    type Ring = (u32, (f32, f32), (f32, f32), (f32, f32), f32, (f32, f32), (f32, f32));
    const RINGS: [Ring; 3] = [
        (9, (52.0, 84.0), (2.6, 6.0), (128.0, 138.0), FAR_DRIFT, (0.94, 1.0), (0.3, 0.46)),
        (10, (30.0, 50.0), (10.0, 26.0), (108.0, 120.0), LOWER_DRIFT, (0.95, 1.02), (0.1, 0.24)),
        (6, (20.0, 32.0), (29.0, 44.0), (90.0, 100.0), HIGH_DRIFT, (1.0, 1.0), (0.04, 0.04)),
    ];
    let mut all = Vec::new();
    let mut seed = 0u32;
    for (count, width, elevation, distance, drift, bright, far) in RINGS {
        for i in 0..count {
            seed += 1;
            all.push(Cloud {
                kind: Kind::Heap,
                // (One after another: no two of a ring are the same heap.)
                picture: seed as usize % HEAPS,
                mirrored: hash01(seed, 9) > 0.5,
                // Round the sky, none of a ring right behind another.
                azimuth: (i as f32 + hash01(seed, 1) * 0.7) / count as f32 * TAU,
                elevation: lerp(elevation.0, elevation.1, hash01(seed, 3)).to_radians(),
                distance: lerp(distance.0, distance.1, hash01(seed, 4)),
                width: lerp(width.0, width.1, hash01(seed, 2)),
                spin: 0.0,
                drift,
                bright: lerp(bright.0, bright.1, hash01(seed, 5)),
                far: lerp(far.0, far.1, hash01(seed, 6)),
            });
        }
    }
    for (i, (round, up, width)) in OVERHEAD.into_iter().enumerate() {
        let seed = 100 + i as u32;
        all.push(Cloud {
            kind: Kind::Puff,
            picture: i % PUFFS,
            mirrored: hash01(seed, 9) > 0.5,
            azimuth: (round + (hash01(seed, 1) - 0.5) * 16.0).to_radians().rem_euclid(TAU),
            elevation: (up + (hash01(seed, 3) - 0.5) * 4.0).to_radians(),
            distance: lerp(84.0, 90.0, hash01(seed, 4)),
            width,
            spin: hash01(seed, 7) * TAU,
            drift: OVERHEAD_DRIFT,
            bright: lerp(1.0, 1.04, hash01(seed, 5)),
            far: 0.0,
        });
    }
    all
}

// ------------------------------------------------------------ hanging it

/// The mesh's corners and faces, as `dome` hands them to Bevy.
pub(super) struct Built {
    pub(super) positions: Vec<[f32; 3]>,
    /// The way across the card's picture, in the world.
    pub(super) across: Vec<[f32; 3]>,
    /// The way up the card's picture, in the world; and which way out of
    /// the card the eye is, of the two ways square to those: 1 or -1 times
    /// the one across the other.
    pub(super) up: Vec<[f32; 4]>,
    /// Where on the picture the corner is.
    pub(super) uvs: Vec<[f32; 2]>,
    /// How brightly the cloud is lit beside the rest, about 1; how far off
    /// it is, from 0 to 1; how solid it is at most; and how many times
    /// round the sky an hour it drifts.
    pub(super) told: Vec<[f32; 4]>,
    pub(super) indices: Vec<u32>,
}

/// A cloud's card where it hangs in the sky, with what its corners are
/// told.
struct Hung {
    corners: [Vec3; CORNERS],
    uvs: [Vec2; CORNERS],
    across: Vec3,
    up: Vec3,
    eye_side: f32,
    told: [f32; 4],
    distance: f32,
}

/// Hangs `cloud`: its card flat to the eye, which is in the middle of the
/// sky always (a cloud only goes round it), a heap upright with its foot's
/// middle where the cloud is said to be, a puff with its own middle there.
fn hang(cloud: &Cloud, cards: &Cards) -> Hung {
    let slot = cloud.kind.slot(cloud.picture);
    let toward = dir_from_elev_azim(cloud.elevation, cloud.azimuth);
    // Level and square to the way to it, and up from that: the card's own
    // two ways, a puff's turned round on itself.
    let level = Vec3::Y.cross(toward).normalize();
    let upright = toward.cross(level);
    let (sin, cos) = cloud.spin.sin_cos();
    let (along, up) = (level * cos + upright * sin, upright * cos - level * sin);
    // A dot of the card in the world, and where up the card nothing is.
    let dot = cloud.width * SPAN / slot.wide as f32;
    let (base, sunk) = match cloud.kind {
        Kind::Heap => (slot.high as f32, FOOT * cloud.width),
        Kind::Puff => (slot.high as f32 * 0.5, 0.0),
    };
    let side = if cloud.mirrored { -1.0 } else { 1.0 };
    let trim = cards.trim(slot);
    let middle = toward * cloud.distance;
    Hung {
        corners: trim.map(|corner| {
            let x = (corner.x - slot.wide as f32 * 0.5) * dot * side;
            let y = (base - corner.y) * dot - sunk;
            middle + along * x + up * y
        }),
        uvs: trim.map(|corner| {
            Vec2::new(
                (slot.left as f32 + corner.x) / cards.wide as f32,
                (slot.top as f32 + corner.y) / cards.high as f32,
            )
        }),
        across: along * side,
        up,
        // (`level` across `upright` is the way to the cloud, away from the
        // eye.)
        eye_side: -side,
        told: [cloud.bright, cloud.far, 1.0, cloud.drift],
        distance: cloud.distance,
    }
}

/// Every cloud hung, the furthest first: round a camera in the middle of
/// them, that is the order to draw them in from anywhere.
fn hung_clouds(cards: &Cards) -> Vec<Hung> {
    let mut hung: Vec<Hung> = sky_of_clouds().iter().map(|cloud| hang(cloud, cards)).collect();
    hung.sort_by(|a, b| b.distance.total_cmp(&a.distance));
    hung
}

/// Every cloud, as one mesh's corners and faces.
pub(super) fn build(cards: &Cards) -> Built {
    let hung = hung_clouds(cards);
    let corners = hung.len() * CORNERS;
    let mut built = Built {
        positions: Vec::with_capacity(corners),
        across: Vec::with_capacity(corners),
        up: Vec::with_capacity(corners),
        uvs: Vec::with_capacity(corners),
        told: Vec::with_capacity(corners),
        indices: Vec::with_capacity(hung.len() * (CORNERS - 2) * 3),
    };
    for card in &hung {
        let first = built.positions.len() as u32;
        for (corner, uv) in card.corners.iter().zip(card.uvs) {
            built.positions.push(corner.to_array());
            built.across.push(card.across.to_array());
            built.up.push(card.up.extend(card.eye_side).to_array());
            built.uvs.push(uv.to_array());
            built.told.push(card.told);
        }
        // A fan from its first corner.
        for next in 1..CORNERS as u32 - 1 {
            built.indices.extend([first, first + next, first + next + 1]);
        }
    }
    built
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of the sky a triangle covers, seen from the middle of it,
    /// in square degrees.
    fn spread(a: Vec3, b: Vec3, c: Vec3) -> f32 {
        let (la, lb, lc) = (a.length(), b.length(), c.length());
        let over = a.dot(b.cross(c)).abs();
        let under = la * lb * lc + a.dot(b) * lc + a.dot(c) * lb + b.dot(c) * la;
        2.0 * over.atan2(under) * (180.0 / std::f32::consts::PI).powi(2)
    }

    /// A card's faces: each one's three corners.
    fn faces(card: &Hung) -> Vec<[Vec3; 3]> {
        (1..CORNERS - 1).map(|next| [card.corners[0], card.corners[next], card.corners[next + 1]]).collect()
    }

    #[test]
    fn the_picture_is_as_the_baker_makes_it() {
        let cards = Cards::open();
        assert_eq!((cards.wide, cards.high), (2048, 1024));
        assert_eq!(HEAPS + PUFFS.div_ceil(2), ACROSS * DOWN, "every slot of the picture is used");
        for kind in [Kind::Heap, Kind::Puff] {
            for picture in 0..kind.pictures() {
                let slot = kind.slot(picture);
                assert!(slot.left + slot.wide <= cards.wide && slot.top + slot.high <= cards.high);
                // A cloud in each: between a quarter and six tenths of its
                // slot, and solid in its middle.
                let all: u32 = (0..slot.high)
                    .flat_map(|y| (0..slot.wide).map(move |x| (x, y)))
                    .map(|(x, y)| u32::from(cards.solid(slot, x, y)))
                    .sum();
                let share = all as f32 / (slot.wide * slot.high * 255) as f32;
                assert!(share > 0.25 && share < 0.6, "{kind:?} {picture}: {share}");
                // And nothing of it at the slot's own edge, where the next
                // slot's begins.
                for x in 0..slot.wide {
                    assert_eq!((cards.solid(slot, x, 0), cards.solid(slot, x, slot.high - 1)), (0, 0), "{kind:?} {picture}");
                }
                for y in 0..slot.high {
                    assert_eq!((cards.solid(slot, 0, y), cards.solid(slot, slot.wide - 1, y)), (0, 0), "{kind:?} {picture}");
                }
            }
        }
        // No two slots hold the same dots.
        let puff = |picture: usize| Kind::Puff.slot(picture);
        assert_eq!((puff(0).left, puff(0).top), (0, 3 * CARD_HIGH));
        assert_eq!((puff(1).left, puff(1).top), (CARD_WIDE / 2, 3 * CARD_HIGH));
        assert_eq!((puff(7).left, puff(7).top), (3 * CARD_WIDE + CARD_WIDE / 2, 3 * CARD_HIGH));
        let heap = Kind::Heap.slot(11);
        assert_eq!((heap.left, heap.top), (3 * CARD_WIDE, 2 * CARD_HIGH));
    }

    #[test]
    fn a_heap_stands_on_a_flat_foot_and_a_puff_has_none() {
        // Hajun, 2026-12-04: "regular sized natural shape clouds"; and of
        // the ones before, "some part of the cloud is way too thin, some
        // shape is way too irregular and fat".
        let cards = Cards::open();
        // How wide the cloud is in a row of its slot, in dots, where it is
        // more there than not.
        let wide_at = |slot: Slot, y: usize| (0..slot.wide).filter(|&x| cards.solid(slot, x, y) > 127).count();
        for picture in 0..HEAPS {
            let slot = Kind::Heap.slot(picture);
            // The foot is where the baker says: so far up the card.
            let foot = slot.high as f32 - FOOT / SPAN * slot.wide as f32;
            let lowest = (0..slot.high).rev().find(|&y| wide_at(slot, y) > 0).expect("a cloud");
            assert!((lowest as f32 - foot).abs() < 16.0, "heap {picture}: its foot at {lowest}, for {foot}");
            // Widest low down, and wide there: a heap, not a ball or a
            // rag. And nowhere thin: each row of it a run of cloud.
            let widest = (0..slot.high).map(|y| wide_at(slot, y)).max().unwrap_or(0);
            let low = wide_at(slot, lowest - 24);
            assert!(widest as f32 > slot.wide as f32 * 0.7, "heap {picture}: {widest} wide");
            assert!(low as f32 > widest as f32 * 0.8, "heap {picture}: {low} wide at its foot, {widest} at its widest");
            // No higher than it is wide by half: none a tower.
            let highest = (0..slot.high).find(|&y| wide_at(slot, y) > 0).expect("a cloud");
            let tall = (lowest - highest) as f32 / widest as f32;
            assert!(tall > 0.22 && tall < 0.5, "heap {picture}: {tall} as high as it is wide");
        }
        for picture in 0..PUFFS {
            let slot = Kind::Puff.slot(picture);
            let rows: Vec<usize> = (0..slot.high).filter(|&y| wide_at(slot, y) > 0).collect();
            let (highest, lowest) = (rows[0], rows[rows.len() - 1]);
            let widest = (0..slot.high).map(|y| wide_at(slot, y)).max().unwrap_or(0);
            // About as high as it is wide, and round its slot's middle.
            let tall = (lowest - highest) as f32 / widest as f32;
            assert!(tall > 0.6 && tall < 1.6, "puff {picture}: {tall}");
            assert!(((highest + lowest) as f32 * 0.5 - slot.high as f32 * 0.5).abs() < 24.0, "puff {picture}");
        }
    }

    #[test]
    fn a_card_s_corners_hold_all_of_its_cloud_and_little_else() {
        let cards = Cards::open();
        for kind in [Kind::Heap, Kind::Puff] {
            for picture in 0..kind.pictures() {
                let slot = kind.slot(picture);
                let trim = cards.trim(slot);
                // Round it one way, with no dent: every corner to the same
                // side of the side before it.
                let mut area = 0.0;
                for side in 0..CORNERS {
                    let (a, b, c) = (trim[side], trim[(side + 1) % CORNERS], trim[(side + 2) % CORNERS]);
                    assert!((b - a).perp_dot(c - b) > -0.01, "{kind:?} {picture}: a dent at {side}");
                    area += a.perp_dot(b) * 0.5;
                    assert!(a.x >= 0.0 && a.y >= 0.0 && a.x <= slot.wide as f32 && a.y <= slot.high as f32);
                }
                // Every dot with any cloud in it is inside, with room.
                for y in 0..slot.high {
                    for x in 0..slot.wide {
                        if cards.solid(slot, x, y) == 0 {
                            continue;
                        }
                        let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                        for side in 0..CORNERS {
                            let (a, b) = (trim[side], trim[(side + 1) % CORNERS]);
                            if a.distance(b) > 0.01 {
                                let inside = (b - a).perp_dot(at - a) / a.distance(b);
                                assert!(inside > 0.5, "{kind:?} {picture}: ({x}, {y}) is {inside} inside side {side}");
                            }
                        }
                    }
                }
                // And the corners cut away a good part of the card.
                let share = area / (slot.wide * slot.high) as f32;
                assert!(share > 0.3 && share < 0.8, "{kind:?} {picture}: {share} of its slot");
            }
        }
    }

    #[test]
    fn a_smaller_size_of_the_picture_keeps_a_cloud_s_own_numbers_at_its_edge() {
        // One dot of cloud beside three of empty sky: the half-size dot is
        // a quarter as solid, and what it says of the cloud is that one
        // dot's, not a quarter of it.
        let level = [200, 90, 60, 255, 128, 128, 0, 0, 128, 128, 0, 0, 128, 128, 0, 0];
        assert_eq!(halved(&level, 2, 2), [200, 90, 60, 64]);
        // Two dots of it: theirs, by how solid each is.
        let level = [200, 100, 60, 255, 100, 200, 0, 85, 128, 128, 0, 0, 128, 128, 0, 0];
        assert_eq!(halved(&level, 2, 2), [175, 125, 45, 85]);
        // No cloud at all: empty still, and square to the eye.
        assert_eq!(halved(&[128, 128, 0, 0].repeat(4), 2, 2), [128, 128, 0, 0]);
        // The picture has four sizes, each half the one before.
        let image = Cards::open().picture();
        assert_eq!(image.texture_descriptor.mip_level_count, LEVELS);
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm, "numbers, not colours");
        let dots = 2048 * 1024 + 1024 * 512 + 512 * 256 + 256 * 128;
        assert_eq!(image.data.as_ref().map(Vec::len), Some(dots * 4));
        // (The smallest is an eighth each way, and a slot is a whole number
        // of its dots across and down: no dot of it is two slots'.)
        assert_eq!((CARD_WIDE / 2) % 8, 0);
        assert_eq!(CARD_HIGH % 8, 0);
    }

    #[test]
    fn the_clouds_hang_as_the_first_sky_s_did_with_puffs_overhead() {
        let clouds = sky_of_clouds();
        let ring = |drift: f32| clouds.iter().filter(|cloud| cloud.drift == drift).collect::<Vec<_>>();
        let (far, lower, high, overhead) = (ring(FAR_DRIFT), ring(LOWER_DRIFT), ring(HIGH_DRIFT), ring(OVERHEAD_DRIFT));
        assert_eq!((far.len(), lower.len(), high.len(), overhead.len()), (9, 10, 6, 10));
        assert_eq!(clouds.len(), 35);
        // The first sky's, to the number (2026-12-02, the one Hajun liked
        // best): where its first cloud hung, and its last.
        let first = far[0];
        assert!((first.width - lerp(52.0, 84.0, hash01(1, 2))).abs() < 1e-4);
        assert!((first.azimuth - hash01(1, 1) * 0.7 / 9.0 * TAU).abs() < 1e-5);
        assert!((first.elevation.to_degrees() - lerp(2.6, 6.0, hash01(1, 3))).abs() < 1e-3);
        let last = high[5];
        assert!((last.width - lerp(20.0, 32.0, hash01(25, 2))).abs() < 1e-4);
        assert!((last.distance - lerp(90.0, 100.0, hash01(25, 4))).abs() < 1e-3);
        for (clouds, widths, heights, far_off) in [
            (&far, (52.0, 84.0), (2.6, 6.0), (128.0, 138.0)),
            (&lower, (30.0, 50.0), (10.0, 26.0), (108.0, 120.0)),
            (&high, (20.0, 32.0), (29.0, 44.0), (90.0, 100.0)),
        ] {
            let mut pictures = Vec::new();
            for cloud in clouds.iter() {
                assert_eq!(cloud.kind, Kind::Heap);
                assert!(cloud.width >= widths.0 && cloud.width <= widths.1);
                let up = cloud.elevation.to_degrees();
                assert!(up >= heights.0 - 1e-3 && up <= heights.1 + 1e-3, "{up}");
                assert!(cloud.distance >= far_off.0 && cloud.distance <= far_off.1);
                // Upright, and no two of a ring the same heap.
                assert_eq!(cloud.spin, 0.0);
                assert!(cloud.picture < HEAPS && !pictures.contains(&cloud.picture));
                pictures.push(cloud.picture);
            }
            // Regular: the biggest of a ring is not twice its smallest.
            let most = clouds.iter().map(|cloud| cloud.width).fold(0.0, f32::max);
            let least = clouds.iter().map(|cloud| cloud.width).fold(f32::MAX, f32::min);
            assert!(most / least < 2.0, "{least} to {most}");
        }
        // Each ring twice as fast as the first sky's, the nearer the
        // quicker, and a whole number of times round in an hour.
        assert_eq!((FAR_DRIFT, LOWER_DRIFT, HIGH_DRIFT), (2.0, 4.0, 6.0));
        for cloud in &clouds {
            assert_eq!(cloud.drift.fract(), 0.0);
            assert!(cloud.drift >= 1.0);
        }
        // Overhead: puffs, which are looked up at from under, high enough
        // that they are, each a different way round, none far off.
        for cloud in &overhead {
            assert_eq!(cloud.kind, Kind::Puff);
            assert!(cloud.picture < PUFFS);
            assert!(cloud.elevation.to_degrees() > 50.0 && cloud.elevation.to_degrees() < 87.0);
            assert_eq!(cloud.far, 0.0);
        }
        // Every picture there is hangs somewhere.
        for kind in [Kind::Heap, Kind::Puff] {
            for picture in 0..kind.pictures() {
                assert!(clouds.iter().any(|cloud| cloud.kind == kind && cloud.picture == picture), "{kind:?} {picture}");
            }
        }
        // And some are the other way round.
        let mirrored = clouds.iter().filter(|cloud| cloud.mirrored).count();
        assert!(mirrored > 8 && mirrored < 27, "{mirrored}");
    }

    #[test]
    fn every_card_is_flat_to_the_eye_the_furthest_first() {
        let cards = Cards::open();
        let hung = hung_clouds(&cards);
        assert_eq!(hung.len(), 35);
        assert!(hung.windows(2).all(|pair| pair[0].distance >= pair[1].distance));
        for card in &hung {
            let middle = card.corners.iter().sum::<Vec3>() / CORNERS as f32;
            let toward = middle.normalize();
            // Its two ways are one long, square to each other and to the
            // way to it; and the eye is on the side it is said to be.
            assert!((card.across.length() - 1.0).abs() < 1e-4 && (card.up.length() - 1.0).abs() < 1e-4);
            assert!(card.across.dot(card.up).abs() < 1e-4);
            let out_of = card.across.cross(card.up) * card.eye_side;
            assert!(out_of.dot(toward) < -0.97, "{}", out_of.dot(toward));
            // Every corner in the one flat card, over the horizon and far
            // off.
            let flat = card.corners[0].dot(out_of);
            for corner in card.corners {
                assert!((corner.dot(out_of) - flat).abs() < 0.01);
                assert!(corner.y > 0.0, "{corner}");
                assert!(corner.length() > 60.0 && corner.length() < 170.0, "{}", corner.length());
            }
            // Where on the picture each corner is goes with where on the
            // card it is: across the picture is across the card, down the
            // picture is down it.
            let (wide, high) = (cards.wide as f32, cards.high as f32);
            for (a, b) in [(0, 3), (2, 6), (1, 5)] {
                let on_card = card.corners[b] - card.corners[a];
                let on_picture = (card.uvs[b] - card.uvs[a]) * Vec2::new(wide, high);
                let dot = on_card.length() / on_picture.length();
                let said = card.across * on_picture.x * dot - card.up * on_picture.y * dot;
                assert!(said.distance(on_card) < on_card.length() * 0.001, "{said} for {on_card}");
            }
            assert!(card.uvs.iter().all(|uv| (0.0..=1.0).contains(&uv.x) && (0.0..=1.0).contains(&uv.y)));
        }
        // A heap's card stands upright, its top over its foot.
        let built = build(&cards);
        assert_eq!(built.positions.len(), 35 * CORNERS);
        assert_eq!(built.indices.len(), 35 * (CORNERS - 2) * 3);
        assert!(built.indices.iter().all(|&corner| (corner as usize) < built.positions.len()));
        for told in &built.told {
            assert!(told[0] > 0.9 && told[0] < 1.1 && (0.0..=1.0).contains(&told[1]) && told[2] == 1.0);
        }
        for (up, told) in built.up.iter().zip(&built.told) {
            assert!(up[3] == 1.0 || up[3] == -1.0);
            if told[3] != OVERHEAD_DRIFT {
                assert!(up[1] > 0.6, "a heap's card leans back no further than it hangs high: {}", up[1]);
            }
        }
    }

    #[test]
    fn a_heap_s_foot_hangs_where_the_cloud_is_said_to_be() {
        let cards = Cards::open();
        let cloud = Cloud {
            kind: Kind::Heap,
            picture: 0,
            mirrored: false,
            azimuth: 0.7,
            elevation: 0.2,
            distance: 100.0,
            width: 40.0,
            spin: 0.0,
            drift: 2.0,
            bright: 1.0,
            far: 0.0,
        };
        let card = hang(&cloud, &cards);
        let toward = dir_from_elev_azim(0.2, 0.7);
        // Up the card from the way to the cloud, in the cloud's widths: its
        // lowest corner a little under the foot, its highest under half a
        // width over it; and it is about its own width across.
        let ups: Vec<f32> = card.corners.iter().map(|&corner| (corner - toward * 100.0).dot(card.up) / 40.0).collect();
        let (lowest, highest) = (ups.iter().copied().fold(f32::MAX, f32::min), ups.iter().copied().fold(f32::MIN, f32::max));
        assert!(lowest < 0.0 && lowest > -FOOT, "{lowest}");
        assert!(highest > 0.25 && highest < 0.5, "{highest}");
        let sides: Vec<f32> = card.corners.iter().map(|&corner| (corner - toward * 100.0).dot(card.across) / 40.0).collect();
        let (left, right) = (sides.iter().copied().fold(f32::MAX, f32::min), sides.iter().copied().fold(f32::MIN, f32::max));
        assert!(right - left > 0.9 && right - left < SPAN, "{}", right - left);
        // The other way round, it is the same card with its picture
        // turned over: the same places in the sky, across the picture the
        // other way, and the eye still in front of it.
        let other = hang(&Cloud { mirrored: true, ..cloud }, &cards);
        assert!(other.across.distance(-card.across) < 1e-5 && other.up.distance(card.up) < 1e-5);
        assert_eq!(other.eye_side, -card.eye_side);
        let out_of = |card: &Hung| card.across.cross(card.up) * card.eye_side;
        assert!(out_of(&other).distance(out_of(&card)) < 1e-5 && out_of(&card).distance(-toward) < 1e-4);
        for (a, b) in card.corners.iter().zip(other.corners) {
            let (a, b) = (*a - toward * 100.0, b - toward * 100.0);
            assert!((a.dot(card.across) + b.dot(card.across)).abs() < 1e-3 && (a.dot(card.up) - b.dot(card.up)).abs() < 1e-3);
        }
    }

    #[test]
    fn the_clouds_cover_no_more_of_the_sky_than_those_before_them() {
        // What is drawn see-through is what the clouds cost. The first sky
        // of 2026-12-02 (APK 76): 312 balls, 7,715 square degrees between
        // them as the eye sees them, and 2,722 in the one look with the
        // most in it, the camera's 98 degrees by 66. Here it is all of
        // every card that is counted, the cloud and the empty sky its
        // corners hold round it.
        let cards = Cards::open();
        let hung = hung_clouds(&cards);
        let faces: Vec<[Vec3; 3]> = hung.iter().flat_map(faces).collect();
        let all: f32 = faces.iter().map(|&[a, b, c]| spread(a, b, c)).sum();
        assert!(all < 7_715.0, "{all}");
        let (across, up) = (49.0f32.to_radians().tan(), 33.0f32.to_radians().tan());
        let mut most = 0.0f32;
        for pitch in (0..90).step_by(5) {
            for round in (0..360).step_by(5) {
                let (pitch, round) = ((pitch as f32).to_radians(), (round as f32).to_radians());
                let forward = dir_from_elev_azim(pitch, round);
                let right = Vec3::new(-round.sin(), 0.0, round.cos());
                let over = forward.cross(right);
                let over = if over.y < 0.0 { -over } else { over };
                let inside: f32 = faces
                    .iter()
                    .filter(|&&[a, b, c]| {
                        let way = (a + b + c).normalize();
                        let ahead = way.dot(forward);
                        ahead > 0.0 && (way.dot(right) / ahead).abs() < across && (way.dot(over) / ahead).abs() < up
                    })
                    .map(|&[a, b, c]| spread(a, b, c))
                    .sum();
                most = most.max(inside);
            }
        }
        assert!(most < 2_722.0, "{most}");
        // And they are clouds enough: not a third of that.
        assert!(all > 3_000.0, "{all}");
    }
}
