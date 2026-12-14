//! What some devices' graphics drivers get wrong, and what the game does
//! about each; and, on the desktop, a way to draw as another device does.
//!
//! **Bevy does not draw the world the same way on every device.** It looks
//! at the GPU as the app starts and picks one of three ways of handing the
//! GPU what to draw (`GpuPreprocessingSupport`):
//!
//! - with the GPU working out every mesh's place and what is in sight, and
//!   drawing it all from lists it makes itself ("indirect"): the desktop;
//! - with the GPU working out every mesh's place, and each mesh drawn as
//!   it is asked for: every phone and iPad, whose camera has
//!   `NoIndirectDrawing` (`setup_world`; `RENDERING.md`: the Adreno 840
//!   draws nothing see-through the first way);
//! - with the processor working out every mesh's place: Bevy's own choice
//!   for the GPUs it knows to get the GPU's way wrong, Qualcomm's Adreno
//!   730 and older but the 720 (Samsung's Galaxy S22 and Tab S8, and the
//!   phones before them), ARM's Mali with a driver older than r48
//!   (`is_non_supported_android_device` in `bevy_render`), and anything
//!   drawn by OpenGL.
//!
//! So a device in the third group draws by a way the PC and Hajun's phone
//! never take. `RT_PREPROCESSING=cpu` makes the desktop take it, and
//! `RT_PREPROCESSING=gpu` the phones' (both desktop only): what looks right
//! in both is right in all three, as far as the game's own code goes.
//!
//! **What no way of drawing gets past is a driver that compiles a shader
//! wrong.** Hajun's Galaxy Tab S8 Ultra (Adreno 730) drew everyone as a
//! face in the air (2026-12-10, `tabs8playermodelbug.jpg`): the eyes and
//! the mouth, which hang rigid on the head's bone, and of the body that the
//! bones bend nothing. Qualcomm's Vulkan compiler, on the Adreno 506, 540,
//! 650 and 730 at least, reads the first column of a matrix right and the
//! other three wrong when the matrix comes out of a bare list of them in a
//! storage buffer, which is how Bevy 0.19's skinning shader reads its bones
//! (Bevy's issue 24926, of 2026-07-09: a Snapdragon 8 Gen 1's Adreno 730,
//! as the tablet's is, and on it "only a few stray pixels" of a body).
//! Bevy wrapped the list in a struct on 2026-12-08 (its pull request 26831,
//! for 0.20, seen right on that Adreno 730), and [`mend_skinning`] makes
//! that change to 0.19.1's shader as it loads, the same on every device.
//! **No shader of the game's own reads a matrix out of a list** (a test),
//! and none of Bevy 0.19.1's but that one does.
//!
//! Bevy's issue 26691 (open) is an Adreno 830, the Galaxy S25 Ultra's,
//! hanging now and then as it draws from the GPU's own lists (17 launches
//! in 87), and never with each mesh drawn as asked for (none in 30) nor in
//! the processor's way (none in 87): the phones draw the second way
//! already (`NoIndirectDrawing`, since 2026-09-21, for the Adreno 840's
//! see-through things).

use bevy::asset::AssetEventSystems;
use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::render::{RenderApp, RenderStartup};
use bevy::shader::{Shader, ShaderImport, Source};

/// Whether Bevy's skinning shader is mended as it loads ([`mend_skinning`]).
/// Off, the bodies the bones bend are drawn by Bevy 0.19.1's shader as it
/// is, which an Adreno 730 draws as nothing.
pub(crate) const MEND_SKINNING: bool = true;

/// What Bevy's skinning shader is imported by.
const SKINNING: &str = "bevy_pbr::skinning";

/// Put in the mended shader, so that it is known again and left alone.
const MENDED: &str = "// RoundTown: the joints read through a struct, which an Adreno compiles right (bevy 24926, 26831)";

/// Whether the desktop is to draw as a device Bevy keeps off the GPU's
/// working out of the meshes does (the Adreno 730 and older, old Malis):
/// `RT_PREPROCESSING=cpu`. Never on a phone, which takes what Bevy gives it.
pub(crate) fn cpu_preprocessing() -> bool {
    preprocessing_asked() == Some("cpu")
}

/// Whether the camera is to draw each mesh as it is asked for rather than
/// from lists the GPU makes (`NoIndirectDrawing`): always on a phone or an
/// iPad (`setup_world`), and on the desktop with `RT_PREPROCESSING=gpu`,
/// to draw as they do.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn direct_draws() -> bool {
    preprocessing_asked() == Some("gpu")
}

/// What `RT_PREPROCESSING` asks for, on the desktop.
fn preprocessing_asked() -> Option<&'static str> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Ok(asked) = std::env::var("RT_PREPROCESSING") {
        return match asked.trim() {
            "cpu" => Some("cpu"),
            "gpu" => Some("gpu"),
            _ => None,
        };
    }
    None
}

pub(crate) fn plugin(app: &mut App) {
    if MEND_SKINNING {
        app.add_systems(PostUpdate, mend_skinning.after(AssetEventSystems));
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    if cpu_preprocessing() {
        // Before Bevy's mesh renderer reads it, as the plugins finish, to
        // build the meshes' places on the processor; and again once Bevy
        // has looked at the GPU, for everything that asks it each frame.
        render.insert_resource(GpuPreprocessingSupport { max_supported_mode: GpuPreprocessingMode::None });
        render.add_systems(
            RenderStartup,
            cpu_only.after(bevy::render::init_gpu_resource::<GpuPreprocessingSupport>),
        );
    }
    render.add_systems(
        RenderStartup,
        say_how_it_is_drawn
            .after(bevy::render::init_gpu_resource::<GpuPreprocessingSupport>)
            .after(cpu_only),
    );
}

/// The desktop drawing as a device without the GPU's working out does.
fn cpu_only(mut support: ResMut<GpuPreprocessingSupport>) {
    support.max_supported_mode = GpuPreprocessingMode::None;
}

/// Says in the log, once, what draws the game and by which way: for a
/// device's log (`adb logcat`, an iPhone's `log.txt`) to say at once.
fn say_how_it_is_drawn(
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
    support: Res<GpuPreprocessingSupport>,
) {
    // A phone's camera draws each mesh as asked for (`setup_world`), and
    // so does the desktop's when asked to draw as a phone does.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let direct = true;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let direct = direct_draws();
    let way = match support.max_supported_mode {
        GpuPreprocessingMode::None => "the processor works out where every mesh is",
        GpuPreprocessingMode::PreprocessingOnly => "the GPU works out where every mesh is, each drawn as asked for",
        GpuPreprocessingMode::Culling if direct => "the GPU works out where every mesh is, each drawn as asked for",
        GpuPreprocessingMode::Culling => "the GPU works out where every mesh is and what is in sight, and draws from its own lists",
    };
    let bones = if bevy::render::storage_buffers_are_unsupported(&device.limits()) {
        "uniform buffers"
    } else if MEND_SKINNING {
        "a storage buffer, read through a struct"
    } else {
        "a storage buffer"
    };
    info!(
        "drawn by {} ({:?}, driver {} {}): {way}; the bones in {bones}",
        adapter.0.name, adapter.0.backend, adapter.0.driver, adapter.0.driver_info
    );
}

/// Bevy 0.19.1's skinning shader, mended as it loads: its bones read
/// through a struct rather than out of a bare list of matrices, which
/// Qualcomm's compiler reads wrong (the module's own words). What Bevy did
/// itself on 2026-12-08, for its 0.20 (`skinning.wesl` in its pull request
/// 26831); only on the shader as 0.19.1 has it, every other left as it is
/// with a warning in the log.
///
/// The shader is Bevy's own asset, changed where it is kept: Bevy's
/// pipelines are made again from it as they are when a shader is edited
/// while a game runs, every one that imports it, the shadows' among them.
/// It is mended the frame it loads, before the render world takes it, and
/// before anything bent by bones is drawn.
fn mend_skinning(mut events: MessageReader<AssetEvent<Shader>>, mut shaders: ResMut<Assets<Shader>>) {
    for event in events.read() {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = *event else {
            continue;
        };
        let Some(mended) = shaders.get(id).and_then(mended_shader) else {
            continue;
        };
        match shaders.insert(id, mended) {
            Ok(()) => info!("Bevy's skinning shader mended: its bones read through a struct"),
            Err(error) => warn!("Bevy's skinning shader could not be mended: {error}"),
        }
    }
}

/// The skinning shader mended, if `shader` is Bevy's as 0.19.1 has it.
fn mended_shader(shader: &Shader) -> Option<Shader> {
    if shader.import_path != ShaderImport::Custom(SKINNING.into()) {
        return None;
    }
    let Source::Wgsl(source) = &shader.source else {
        warn!("Bevy's skinning shader is not WGSL: left as it is, and an Adreno 730 may not draw a body");
        return None;
    };
    if source.contains(MENDED) {
        return None;
    }
    let Some(text) = mended(source) else {
        warn!("Bevy's skinning shader is not 0.19.1's: left as it is (see `drivers::mend_skinning`)");
        return None;
    };
    let fresh = Shader::from_wgsl(text, shader.path.clone());
    let mut mended = shader.clone();
    mended.source = fresh.source;
    mended.import_path = fresh.import_path;
    mended.imports = fresh.imports;
    Some(mended)
}

/// Bevy 0.19.1's `skinning.wgsl` with its two lists of bones each wrapped
/// in a struct, and read through it: the four changes of Bevy's pull
/// request 26831 (its comments aside). None if `source` is not the text
/// they were made to (every one of the lines they change, as often as
/// 0.19.1 has it).
fn mended(source: &str) -> Option<String> {
    const BONES: &str = "@group(2) @binding(1) var<storage> joint_matrices: array<mat4x4<f32>>;";
    const LAST_FRAME_S: &str = "@group(2) @binding(6) var<storage> prev_joint_matrices: array<mat4x4<f32>>;";
    // Of `joint_matrices` and `prev_joint_matrices` alike, four times each.
    const READ: &str = "joint_matrices[skin_index + indexes.";
    if source.contains(MENDED)
        || source.matches(BONES).count() != 1
        || source.matches(LAST_FRAME_S).count() != 1
        || source.matches(READ).count() != 8
    {
        return None;
    }
    let wrapped = format!(
        "{MENDED}\nstruct Joints {{\n    data: array<mat4x4<f32>>,\n}}\n@group(2) @binding(1) var<storage> joint_matrices: Joints;"
    );
    Some(
        source
            .replace(BONES, &wrapped)
            .replace(LAST_FRAME_S, "@group(2) @binding(6) var<storage> prev_joint_matrices: Joints;")
            .replace(READ, "joint_matrices.data[skin_index + indexes."),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of Bevy 0.19.1's `skinning.wgsl` (`bevy_pbr`, MIT or
    /// Apache-2.0) that the mending changes, with enough round them to
    /// read as the file does.
    const BEVYS: &str = "#ifdef SKINNED

#ifdef SKINS_USE_UNIFORM_BUFFERS
@group(2) @binding(1) var<uniform> joint_matrices: SkinnedMesh;
#else   // SKINS_USE_UNIFORM_BUFFERS
@group(2) @binding(1) var<storage> joint_matrices: array<mat4x4<f32>>;
#endif  // SKINS_USE_UNIFORM_BUFFERS

#ifdef SKINS_USE_UNIFORM_BUFFERS
@group(2) @binding(6) var<uniform> prev_joint_matrices: SkinnedMesh;
#else   // SKINS_USE_UNIFORM_BUFFERS
@group(2) @binding(6) var<storage> prev_joint_matrices: array<mat4x4<f32>>;
#endif  // SKINS_USE_UNIFORM_BUFFERS

fn skin_model(
    indexes: vec4<u32>,
    weights: vec4<f32>,
    instance_index: u32,
) -> mat4x4<f32> {
#ifdef SKINS_USE_UNIFORM_BUFFERS
    return weights.x * joint_matrices.data[indexes.x]
        + weights.y * joint_matrices.data[indexes.y]
        + weights.z * joint_matrices.data[indexes.z]
        + weights.w * joint_matrices.data[indexes.w];
#else   // SKINS_USE_UNIFORM_BUFFERS
    var skin_index = mesh[instance_index].current_skin_index;
    return weights.x * joint_matrices[skin_index + indexes.x]
        + weights.y * joint_matrices[skin_index + indexes.y]
        + weights.z * joint_matrices[skin_index + indexes.z]
        + weights.w * joint_matrices[skin_index + indexes.w];
#endif  // SKINS_USE_UNIFORM_BUFFERS
}

fn skin_prev_model(
    indexes: vec4<u32>,
    weights: vec4<f32>,
    instance_index: u32,
) -> mat4x4<f32> {
#ifdef SKINS_USE_UNIFORM_BUFFERS
    return weights.x * prev_joint_matrices.data[indexes.x]
        + weights.y * prev_joint_matrices.data[indexes.y]
        + weights.z * prev_joint_matrices.data[indexes.z]
        + weights.w * prev_joint_matrices.data[indexes.w];
#else   // SKINS_USE_UNIFORM_BUFFERS
    let skin_index = mesh[instance_index].current_skin_index;
    return weights.x * prev_joint_matrices[skin_index + indexes.x]
        + weights.y * prev_joint_matrices[skin_index + indexes.y]
        + weights.z * prev_joint_matrices[skin_index + indexes.z]
        + weights.w * prev_joint_matrices[skin_index + indexes.w];
#endif  // SKINS_USE_UNIFORM_BUFFERS
}

#endif
";

    #[test]
    fn the_bones_are_read_through_a_struct_as_bevy_s_pull_request_26831_has_it() {
        let mended = mended(BEVYS).expect("0.19.1's text");
        // No bare list of matrices is left to read out of, of either frame.
        assert!(!mended.contains("array<mat4x4<f32>>;"), "{mended}");
        assert_eq!(mended.matches("struct Joints {\n    data: array<mat4x4<f32>>,\n}").count(), 1);
        assert!(mended.contains("@group(2) @binding(1) var<storage> joint_matrices: Joints;"));
        assert!(mended.contains("@group(2) @binding(6) var<storage> prev_joint_matrices: Joints;"));
        assert_eq!(mended.matches("joint_matrices.data[skin_index + indexes.").count(), 8);
        assert_eq!(mended.matches("prev_joint_matrices.data[skin_index + indexes.").count(), 4);
        assert!(!mended.contains("joint_matrices[skin_index"));
        // The struct is declared where it is used, the storage buffers'
        // branch, before the first use; the uniform buffers' as it was.
        let declared = mended.find("struct Joints").unwrap();
        let storage = mended.find("#else   // SKINS_USE_UNIFORM_BUFFERS\n").unwrap();
        assert!(storage < declared && declared < mended.find("prev_joint_matrices: Joints").unwrap());
        assert!(mended.contains("@group(2) @binding(1) var<uniform> joint_matrices: SkinnedMesh;"));
        assert_eq!(mended.matches("joint_matrices.data[indexes.").count(), 8);
        // Known again, and left alone the second time.
        assert!(mended.contains(MENDED));
        assert_eq!(super::mended(&mended), None);
    }

    #[test]
    fn bevy_s_own_skinning_shader_is_mended() {
        // Bevy as built into the game is 0.19.1, whose shader the mending
        // is made to: upgraded, look at the mending again (0.20 has Bevy's
        // own, and the mending leaves it be).
        let lock = include_str!("../Cargo.lock").replace('\r', "");
        let pbr = lock.split("\n[[package]]\n").find(|package| package.starts_with("name = \"bevy_pbr\"\n")).unwrap();
        assert!(pbr.contains("\nversion = \"0.19.1\"\n"), "{pbr}");
        // And the file itself, where cargo keeps it on this machine.
        let home = std::env::var_os("CARGO_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(|home| std::path::PathBuf::from(home).join(".cargo")));
        let Some(registry) = home.map(|home| home.join("registry").join("src")) else {
            return;
        };
        let Ok(indexes) = std::fs::read_dir(&registry) else {
            return;
        };
        let mut read = 0;
        for index in indexes.flatten() {
            let file = index.path().join("bevy_pbr-0.19.1").join("src").join("render").join("skinning.wgsl");
            let Ok(source) = std::fs::read_to_string(&file) else {
                continue;
            };
            let mended = mended(&source).unwrap_or_else(|| panic!("{} is not as the mending has it", file.display()));
            assert!(!mended.contains("array<mat4x4<f32>>;"));
            // Every line of the fixture's is the file's own.
            for line in BEVYS.lines().filter(|line| !line.trim().is_empty()) {
                assert!(source.contains(line), "{line:?} is not in {}", file.display());
            }
            read += 1;
        }
        eprintln!("Bevy's skinning.wgsl read and mended: {read}");
    }

    #[test]
    fn a_skinning_shader_that_is_not_0_19_1_s_is_left_as_it_is() {
        // Bevy's own fix (0.20) reads through `.data` already.
        let fixed = BEVYS
            .replace("joint_matrices[skin_index", "joint_matrices.data[skin_index")
            .replace("var<storage> joint_matrices: array<mat4x4<f32>>;", "var<storage> joint_matrices: Joints;");
        assert_eq!(mended(&fixed), None);
        // Or a line of it changed in any other way.
        assert_eq!(mended(&BEVYS.replace("+ weights.w * joint_matrices[", "+ weights.w * bones[")), None);
        assert_eq!(mended(""), None);
    }

    #[test]
    fn only_bevy_s_skinning_shader_is_mended() {
        let theirs = Shader::from_wgsl(format!("#define_import_path bevy_pbr::skinning\n{BEVYS}"), "embedded://bevy_pbr/render/skinning.wgsl");
        assert_eq!(theirs.import_path, ShaderImport::Custom(SKINNING.into()));
        let mended = mended_shader(&theirs).expect("Bevy's");
        assert_eq!(mended.import_path, theirs.import_path);
        assert_eq!(mended.path, theirs.path);
        let Source::Wgsl(text) = &mended.source else { panic!() };
        assert!(text.contains("joint_matrices: Joints;"));
        assert!(mended_shader(&mended).is_none(), "mended once");
        let other = Shader::from_wgsl(format!("#define_import_path bevy_pbr::other\n{BEVYS}"), "other.wgsl");
        assert!(mended_shader(&other).is_none());
    }

    #[test]
    fn no_shader_of_the_game_s_reads_a_matrix_out_of_a_list() {
        // What an Adreno compiles wrong (the module's words): a matrix read
        // out of an array of them. And nothing of the game's own in a
        // storage buffer at all, so far.
        for (name, source) in [
            ("fountain.wgsl", include_str!("fountain.wgsl")),
            ("lava.wgsl", include_str!("lava.wgsl")),
            ("sky/dome.wgsl", include_str!("sky/dome.wgsl")),
            ("sky/clouds.wgsl", include_str!("sky/clouds.wgsl")),
            ("sky/stars.wgsl", include_str!("sky/stars.wgsl")),
        ] {
            let flat: String = source.split_whitespace().collect();
            assert!(!flat.contains("array<mat"), "{name} reads a matrix out of an array");
            assert!(!flat.contains("var<storage"), "{name} has a storage buffer");
        }
        // Every shader of the game's is one of those five.
        let mut found = Vec::new();
        let mut folders = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|extension| extension == "wgsl" || extension == "wesl") {
                    found.push(path.file_name().unwrap().to_string_lossy().into_owned());
                }
            }
        }
        found.sort();
        assert_eq!(found, ["clouds.wgsl", "dome.wgsl", "fountain.wgsl", "lava.wgsl", "stars.wgsl"]);
    }

    #[test]
    fn the_desktop_draws_as_bevy_has_it_unless_asked() {
        // Not asked in a test run.
        if std::env::var("RT_PREPROCESSING").is_err() {
            assert!(!cpu_preprocessing());
            assert!(!direct_draws());
        }
    }
}
