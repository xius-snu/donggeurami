//! What the settings' Graphics tab keeps (since 2026-12-02; Hajun, of the
//! sky's new look: "if there is something that you think would make graphic
//! rly well but it slightly impacts performance, then you can still add it
//! but put it as a on/off option on the graphics setting"): what is worth
//! having drawn and costs the phone more to draw, each to be turned off,
//! chosen on this device and kept on it (`graphics.json`, beside
//! `audio.json`, written only once something is pressed there).
//!
//! **Shadows**: the sun's by day and the moon's by night (`sky::cast_shadows`).
//! They were on until 2026-10-03, when Hajun asked to see how much cooler
//! the phone ran without them, and off for everyone since: two shadow maps
//! are the whole shadow-casting world drawn twice more every frame, the
//! costliest single thing the game ever drew (`RENDERING.md`, "Measuring
//! performance on the phone"). **On as the game comes since 2026-12-12**
//! (Hajun: "make it so default, shadow is "on" rather than off for new
//! app"): a device with no `graphics.json`, new or never pressed there,
//! has them; one that has the file keeps what it says.
//!
//! **Clouds**: the heaps of cloud in the sky (`sky::dome`), which of all
//! the new sky cost the most to draw (on the PC it was made on, about half
//! of what the whole sky does; `docs/rendering-and-frame-rate.md`). On as
//! the game comes, being most of what the sky is, and to be turned off on
//! a phone that runs warm: the sky is then its colours, the sun, the moon,
//! the wisps and the stars.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Where [`Graphics`] is kept, beside the profile.
const FILE: &str = "graphics.json";

/// What you have chosen to have drawn, in the settings' Graphics tab. Kept
/// on this device.
#[derive(Resource, Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Graphics {
    /// Whether the sun and the moon cast shadows.
    pub(crate) shadows: bool,
    /// Whether there are clouds in the sky.
    pub(crate) clouds: bool,
}

impl Default for Graphics {
    /// Shadows (since 2026-12-12, Hajun's; none from 2026-10-03 until
    /// then), and the sky whole.
    fn default() -> Self {
        Self {
            shadows: true,
            clouds: true,
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(chosen()).add_systems(Update, keep);
}

/// What was chosen, as the file has it; on desktop, with `RT_SHADOWS=1` or
/// `0`, shadows on or off for this run whatever the file says, for trying
/// things out.
fn chosen() -> Graphics {
    #[allow(unused_mut)]
    let mut graphics = load().unwrap_or_default();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Ok(said) = std::env::var("RT_SHADOWS") {
        graphics.shadows = !matches!(said.trim(), "" | "0" | "off");
    }
    graphics
}

/// What was chosen, as the file has it, if there is one that reads.
fn load() -> Option<Graphics> {
    let path = crate::map::data_file(FILE)?;
    let text = std::fs::read_to_string(&path).ok()?;
    match serde_json::from_str::<Graphics>(&text) {
        Ok(graphics) => Some(graphics),
        Err(error) => {
            warn!("{} does not read ({error}): begun afresh", path.display());
            None
        }
    }
}

/// Keeps what is chosen for the next run, as it is chosen: written beside
/// the file and renamed over it, as what you chose to hear is.
fn keep(graphics: Res<Graphics>) {
    if !graphics.is_changed() || graphics.is_added() {
        return;
    }
    let Some(path) = crate::map::data_file(FILE) else {
        return;
    };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_string(&*graphics).map_err(std::io::Error::other))
        .and_then(|text| {
            let partial = path.with_extension("json.new");
            std::fs::write(&partial, text)?;
            std::fs::rename(&partial, &path)
        });
    if let Err(error) = written {
        warn!("could not keep {}: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadows_and_the_clouds_are_on_as_the_game_comes_and_a_choice_kept_stays() {
        assert!(Graphics::default().shadows);
        assert!(Graphics::default().clouds);
        // A device that chose (or pressed anything there while shadows
        // came off) keeps what its file says.
        let kept = serde_json::from_str::<Graphics>(r#"{"shadows":false,"clouds":true}"#).unwrap();
        assert!(!kept.shadows && kept.clouds);
    }

    #[test]
    fn what_was_chosen_reads_back_and_a_file_short_of_anything_is_the_rest_as_they_begin() {
        let chosen = Graphics {
            shadows: true,
            clouds: false,
        };
        let text = serde_json::to_string(&chosen).unwrap();
        assert_eq!(serde_json::from_str::<Graphics>(&text).unwrap(), chosen);
        assert_eq!(serde_json::from_str::<Graphics>("{}").unwrap(), Graphics::default());
        // A file from before there were clouds to choose: they are on.
        let before = serde_json::from_str::<Graphics>(r#"{"shadows":true}"#).unwrap();
        assert!(before.shadows && before.clouds);
    }
}
