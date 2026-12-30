//! Models as they should lie in RAM once they are finished: their pictures
//! (albedo, normal, roughness, glow) packed, in one copy for all with the
//! same texels, and what only the upload reads put away (Engine's
//! `AnimatedModel::pack` and `MapBytes::pack`, which keep both in its
//! temporary file). Engine packs what it prepares itself, but not what a
//! loader returns or what a game builds: a model the game holds for later
//! (a kit of robot parts until a robot shows up, an animal's three levels,
//! a person's look) otherwise keeps every picture unpacked, each level's
//! own copy of the same ones too. Measured with `heapwatch`, 0.368, a small
//! town at the start: the town animals 447 MB, the robot parts 276 MB.
//!
//! The one home for it: load an animated model with [`animated`], finish a
//! mesh with maps by [`mesh`]. Nothing looks different (packing loses
//! nothing).

use engine::anim::AnimatedModel;
use engine::prelude::{EngineLimits, EngineResult, Mesh};
use std::path::Path;

/// The animated model in `file` (textures from `dir`), packed. Call it on a
/// worker thread, as any load.
pub fn animated(file: impl AsRef<Path>, dir: &Path) -> EngineResult<AnimatedModel> {
    let mut model = AnimatedModel::load_with(file.as_ref(), dir, &EngineLimits::default())?;
    model.pack();
    Ok(model)
}

/// Packs the maps of a finished mesh; its copies made before or after
/// (LOD levels simplified from it) share the one packed copy.
pub fn mesh(mesh: &mut Mesh) {
    // Engine's only public call that packs a mesh's maps is the size limit,
    // and a limit no map reaches changes nothing else (asked for a plain
    // `Mesh::pack` in docs/ENGINE_REQUESTS.md).
    mesh.limit_texture_size(u32::MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture with some pattern in it, `side` texels wide.
    fn picture(side: u32) -> Vec<u8> {
        (0..side * side)
            .flat_map(|i| [(i % 7 * 30) as u8, (i / side) as u8, 90, 255])
            .collect()
    }

    #[test]
    fn a_packed_mesh_holds_its_picture_small_and_once() {
        let side = 128;
        let whole = (side * side * 4) as usize;
        let with_picture = || {
            let mut m = Mesh::new();
            m.set_albedo_rgba(side, side, picture(side)).unwrap();
            m
        };
        let held = |m: &Mesh| m.albedo().unwrap().rgba.ram_bytes();
        let (mut a, mut b) = (with_picture(), with_picture());
        assert!(held(&a) >= whole, "a loaded picture lies unpacked");
        mesh(&mut a);
        mesh(&mut b);
        assert!(held(&a) < whole / 2, "{} of {whole} bytes held", held(&a));
        // Two files with the same picture (LOD levels) keep it once.
        let (pa, pb) = (&a.albedo().unwrap().rgba, &b.albedo().unwrap().rgba);
        assert!(pa.shares(pb), "the same texels are kept twice");
        assert_eq!(&*pa.texels(), &picture(side)[..], "packing loses nothing");
        assert_eq!(a.albedo().unwrap().width, side, "and changes no size");
    }
}
