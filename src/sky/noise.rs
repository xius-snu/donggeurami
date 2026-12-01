//! The one picture the sky's shaders read (`dome.wgsl`, `clouds.wgsl`): four
//! sheets of soft noise, one to a channel, each of which repeats without a
//! seam, so that it can be laid across the sky and slid along for ever. It
//! is worked out as the game starts ([`picture`]), a quarter of a megabyte
//! with its smaller copies, rather than kept as a file.
//!
//! Red is broad billows, for the wisps of high cloud and the ragged edges of
//! the clouds; green is finer, laid over red at another size so that the two
//! never line up; blue is long streaks; alpha is the broadest of all, the
//! glow of the Milky Way.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// How many dots across and down the picture is.
pub(super) const SIZE: usize = 256;

/// Each channel: how many lumps across the picture its broadest wave has, how
/// many finer waves are laid over that, each twice as fine and half as
/// strong, and how much each lump is stretched along the picture (the
/// streaks).
const SHEETS: [(u32, u32, u32); 4] = [(4, 5, 1), (8, 4, 1), (3, 4, 4), (2, 4, 1)];

/// The picture, with every smaller copy of itself the GPU reads it from far
/// off by, so that it never glitters where the sky is seen along its edge.
pub(super) fn picture() -> Image {
    let base = sheets();
    let mut data = Vec::with_capacity(SIZE * SIZE * 4 * 4 / 3 + 4);
    let mut level = base;
    let mut side = SIZE;
    let mut levels = 0;
    loop {
        data.extend_from_slice(&level);
        levels += 1;
        if side == 1 {
            break;
        }
        level = halved(&level, side);
        side /= 2;
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        // As the numbers are: nothing here is a colour.
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// The four sheets at full size, a byte to each channel of each dot.
fn sheets() -> Vec<u8> {
    let mut data = vec![0u8; SIZE * SIZE * 4];
    for (channel, &(lumps, waves, stretch)) in SHEETS.iter().enumerate() {
        let mut sheet = vec![0.0f32; SIZE * SIZE];
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let (u, v) = (x as f32 / SIZE as f32, y as f32 / SIZE as f32);
                let mut sum = 0.0;
                let mut strength = 1.0;
                let mut across = lumps;
                for wave in 0..waves {
                    // Stretched along `u`: fewer lumps that way.
                    let along = (across / stretch).max(1);
                    sum += strength * lump(u * along as f32, v * across as f32, along, across, channel as u32 * 31 + wave);
                    strength *= 0.5;
                    across *= 2;
                }
                sheet[y * SIZE + x] = sum;
                least = least.min(sum);
                most = most.max(sum);
            }
        }
        // All the way from black to white, so that none of a byte is lost.
        let span = (most - least).max(1e-6);
        for (dot, value) in sheet.iter().enumerate() {
            data[dot * 4 + channel] = (((value - least) / span) * 255.0).round() as u8;
        }
    }
    data
}

/// Smooth noise at (`x`, `y`), which repeats every `wide` along `x` and every
/// `tall` along `y`: Perlin's, a slope at every whole point, eased between.
fn lump(x: f32, y: f32, wide: u32, tall: u32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let slope = |ix: i64, iy: i64, dx: f32, dy: f32| {
        let (ix, iy) = (ix.rem_euclid(i64::from(wide)) as u32, iy.rem_euclid(i64::from(tall)) as u32);
        let turn = hash(ix, iy, seed) * std::f32::consts::TAU;
        turn.cos() * dx + turn.sin() * dy
    };
    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (sx, sy) = (ease(fx), ease(fy));
    let top = slope(x0, y0, fx, fy) + sx * (slope(x0 + 1, y0, fx - 1.0, fy) - slope(x0, y0, fx, fy));
    let bottom = slope(x0, y0 + 1, fx, fy - 1.0)
        + sx * (slope(x0 + 1, y0 + 1, fx - 1.0, fy - 1.0) - slope(x0, y0 + 1, fx, fy - 1.0));
    top + sy * (bottom - top)
}

/// A number from 0 to 1 that looks nothing like its three, and is the same
/// for them every time.
fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut n = x.wrapping_mul(0x9E37_79B9) ^ y.wrapping_mul(0x85EB_CA6B) ^ seed.wrapping_mul(0xC2B2_AE35);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7FEB_352D);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846C_A68B);
    n ^= n >> 16;
    (n >> 8) as f32 / 16_777_216.0
}

/// `level`, `side` dots across, at half the size: each dot the average of
/// the four it stands for.
fn halved(level: &[u8], side: usize) -> Vec<u8> {
    let half = side / 2;
    let mut out = vec![0u8; half * half * 4];
    for y in 0..half {
        for x in 0..half {
            for channel in 0..4 {
                let at = |dx: usize, dy: usize| u32::from(level[((y * 2 + dy) * side + x * 2 + dx) * 4 + channel]);
                out[(y * half + x) * 4 + channel] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_has_every_smaller_copy_of_itself() {
        let image = picture();
        let levels = image.texture_descriptor.mip_level_count;
        assert_eq!(levels, 9, "256 down to 1");
        let dots: usize = (0..levels).map(|level| (SIZE >> level) * (SIZE >> level)).sum();
        assert_eq!(image.data.as_ref().map(Vec::len), Some(dots * 4));
    }

    #[test]
    fn every_sheet_goes_from_black_to_white_and_meets_itself_at_its_edges() {
        let data = sheets();
        for channel in 0..4 {
            let values: Vec<u8> = data.iter().skip(channel).step_by(4).copied().collect();
            assert_eq!(values.iter().min(), Some(&0), "channel {channel}");
            assert_eq!(values.iter().max(), Some(&255), "channel {channel}");
            // Across each edge it changes no more than it does anywhere
            // else from one dot to the next.
            let at = |x: usize, y: usize| i32::from(values[y * SIZE + x]);
            let most = (0..SIZE)
                .flat_map(|y| (0..SIZE - 1).map(move |x| (x, y)))
                .map(|(x, y)| (at(x, y) - at(x + 1, y)).abs())
                .max()
                .unwrap();
            for line in 0..SIZE {
                assert!((at(SIZE - 1, line) - at(0, line)).abs() <= most + 1, "channel {channel}, row {line}");
                assert!((at(line, SIZE - 1) - at(line, 0)).abs() <= most + 12, "channel {channel}, column {line}");
            }
        }
    }
}
