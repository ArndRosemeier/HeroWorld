//! The looks of the newer powers: the freeze ray's cone and the ice a
//! minion is frozen in, the shards when it shatters, the teleport's
//! shimmer, the hypno ray's spirals, the rescue bubble that floats people
//! out of trouble, and the sidekick beaming in.
//!
//! Meshes here are small (a few hundred triangles) and made once, the first
//! time they are wanted; building one takes microseconds, so it stays on
//! the main thread with the rest of the fight's effects.
//!
//! The bubble's soap film and the ice's frost and glint are Engine custom
//! materials (WGSL run inside the lit shader, so they are still lit and
//! fogged). [`install_materials`] adds them once at the start; without it
//! (tools, the showroom) the meshes keep their plain vertex colours.

use engine::prelude::*;
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::rgb(r, g, b)
}

/// A deterministic jitter in -1..1 from a counter.
fn wobble(k: u32) -> f32 {
    let x = k.wrapping_mul(2_654_435_761).rotate_left(13) ^ 0x5bd1_e995;
    (x.wrapping_mul(0x27d4_eb2d) >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
}

/// The rescue bubble's film: swirling rainbow bands that drain slowly
/// downwards, nearly clear where you look straight through and bright at
/// the rim (Fresnel), with a light that never sits still. The vertex
/// colour (blue-pink or gold) tints it. `params[0].x`: glow.
pub const BUBBLE_FILM: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let n = normalize(m.normal);
    let facing = clamp(abs(dot(n, m.view_dir)), 0.0, 1.0);
    let rim = pow(1.0 - facing, 3.0);
    let p = normalize(m.object_pos + vec3<f32>(0.0, 0.0001, 0.0));
    let swirl = sin(p.x * 5.0 + m.time * 0.9) * 0.5
        + sin(p.z * 4.0 - m.time * 0.7 + p.y * 3.0) * 0.5;
    let thick = p.y * 1.2 + swirl * 0.6 + m.time * 0.15 + (1.0 - facing) * 2.0;
    let film = 0.5 + 0.5 * cos(6.2831 * (vec3<f32>(thick) + vec3<f32>(0.0, 0.33, 0.67)));
    let tint = mix(film, base.color.rgb, 0.6);
    o.color = vec4<f32>(tint, clamp(0.05 + 0.55 * rim + base.color.a * 0.3, 0.0, 0.8));
    o.roughness = 0.03;
    o.metallic = 0.1;
    o.emission = tint * (0.08 + 0.9 * rim) * m.params[0].x;
    let w = vec3<f32>(
        sin(m.time * 2.1 + p.y * 6.0),
        sin(m.time * 1.7 + p.z * 6.0),
        sin(m.time * 1.9 + p.x * 6.0)
    ) * 0.06;
    o.normal = normalize(n + w);
    return o;
}
"#;

/// Clear ice with cloudy frost inside (thicker toward the foot), a white
/// rim where you look along the surface, and a glint that sweeps up it.
/// `params[0].x`: glow.
pub const ICE_FROST: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let n = normalize(m.normal);
    let facing = clamp(abs(dot(n, m.view_dir)), 0.0, 1.0);
    let rim = pow(1.0 - facing, 2.5);
    let q = m.object_pos;
    let frost = 0.5 + 0.5 * sin(q.x * 9.0 + sin(q.y * 7.0) * 2.0) * sin(q.z * 8.0 + q.y * 3.0);
    let cloud = clamp(0.22 - q.y * 0.09, 0.0, 0.22) + frost * 0.08;
    let white = vec3<f32>(0.9, 0.97, 1.0);
    o.color = vec4<f32>(
        mix(base.color.rgb, white, clamp(cloud + rim * 0.45, 0.0, 1.0)),
        clamp(base.color.a * 0.8 + cloud * 0.4 + rim * 0.3, 0.0, 0.9)
    );
    o.roughness = mix(0.05, 0.35, clamp(frost * cloud * 2.0, 0.0, 1.0));
    let sweep = fract(m.time * 0.35 + (q.x + q.z) * 0.1);
    let band = smoothstep(0.06, 0.0, abs(q.y / 2.5 - sweep));
    o.emission = vec3<f32>(0.6, 0.85, 1.0) * (rim * 0.35 + band * 0.8) * m.params[0].x;
    return o;
}
"#;

/// A force field: a honeycomb of light that shows at the rim (Fresnel)
/// and where ripples run down the shell, nearly clear in the middle so the
/// one inside stays visible. The vertex colour tints it. `params[0].x`: glow.
pub const FORCE_FIELD: &str = r#"
fn hex_edge(uv: vec2<f32>) -> f32 {
    let r = vec2<f32>(1.0, 1.732);
    let h = r * 0.5;
    let a = uv - r * floor(uv / r) - h;
    let bb = uv - h;
    let b = bb - r * floor(bb / r) - h;
    var g = b;
    if dot(a, a) < dot(b, b) {
        g = a;
    }
    let q = abs(g);
    return max(q.x * 0.866 + q.y * 0.5, q.y);
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let n = normalize(m.normal);
    let facing = clamp(abs(dot(n, m.view_dir)), 0.0, 1.0);
    let rim = pow(1.0 - facing, 2.5);
    let d = normalize(m.object_pos + vec3<f32>(0.0, 0.0001, 0.0));
    let uv = vec2<f32>(atan2(d.z, d.x) * 3.8, d.y * 5.5);
    let edge = smoothstep(0.40, 0.49, hex_edge(uv));
    let ripple = pow(0.5 + 0.5 * sin(d.y * 14.0 + m.time * 5.0), 4.0);
    let shimmer = 0.85 + 0.15 * sin(m.time * 23.0 + d.x * 9.0);
    let lit = rim * 1.3 + edge * (0.35 + 1.1 * ripple);
    o.color = vec4<f32>(base.color.rgb, clamp(0.03 + rim * 0.55 + edge * (0.12 + 0.3 * ripple), 0.0, 0.85));
    o.roughness = 0.1;
    o.metallic = 0.0;
    o.emission = base.color.rgb * lit * shimmer * m.params[0].x;
    return o;
}
"#;

/// The Tesla tower's glowing coil, rim and ball: bright bands that climb
/// the coil, plasma veins that writhe over it and a nervous flicker. Adds
/// to the mesh's own glow, scaled by its colour (the instance tint the
/// tower's pulse rides on). `params[0].x`: strength.
pub const TESLA_PLASMA: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos;
    let t = m.time;
    let n = normalize(m.normal);
    let band = pow(0.5 + 0.5 * sin(p.y * 3.0 - t * 6.0), 6.0);
    let vein = abs(sin(p.x * 2.3 + sin(p.y * 1.7 + t * 2.0) * 2.0 + t * 1.3)
        * sin(p.z * 2.1 - t * 1.1 + sin(p.y * 2.2) * 1.5));
    let veins = pow(1.0 - vein, 6.0);
    let flick = 0.75 + 0.25 * sin(t * 37.0 + p.y * 5.0);
    let rim = pow(1.0 - clamp(abs(dot(n, m.view_dir)), 0.0, 1.0), 2.0);
    let lit = (band * 1.2 + veins * 1.4 + rim * 0.6) * flick;
    // The mesh's own glow follows its colour: dim it between the bands
    // and veins so they stand out, and add their light on top.
    o.color = vec4<f32>(base.color.rgb * (0.3 + 0.7 * clamp(lit, 0.0, 1.0)), base.color.a);
    o.emission = base.color.rgb * lit * m.params[0].x;
    return o;
}
"#;

/// The tower's arcs (they run along +z): bright pulses race down each
/// bolt and it stutters, as real sparks do. Scaled by the instance tint.
/// `params[0].x`: strength.
pub const TESLA_ARC: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let z = m.object_pos.z;
    let run = pow(0.5 + 0.5 * sin(z * 1.5 - m.time * 90.0), 3.0);
    let k = floor(m.time * 30.0);
    let stutter = 0.55 + 0.45 * step(0.3, fract(sin(k * 12.9898 + floor(z * 0.5) * 78.233) * 43758.547));
    o.color = vec4<f32>(base.color.rgb * (0.5 + 0.5 * run) * stutter, base.color.a);
    o.emission = base.color.rgb * (0.4 + 2.2 * run) * stutter * m.params[0].x;
    return o;
}
"#;

/// The custom materials of the power effects, once added.
#[derive(Clone, Copy, Debug)]
struct FxMaterials {
    bubble: CustomMaterialId,
    ice: CustomMaterialId,
    field: CustomMaterialId,
    plasma: CustomMaterialId,
    arc: CustomMaterialId,
}

/// Set once by [`install_materials`] on the main thread at the start, read
/// on the main thread afterwards.
static MATERIALS: OnceLock<FxMaterials> = OnceLock::new();

/// The bubble film material, ready to add.
pub fn bubble_material() -> CustomMaterial {
    CustomMaterial::new("bubble film", BUBBLE_FILM)
        .see_through()
        .param(0, [1.0, 0.0, 0.0, 0.0])
}

/// The ice material, ready to add.
pub fn ice_material() -> CustomMaterial {
    CustomMaterial::new("ice frost", ICE_FROST)
        .see_through()
        .param(0, [1.0, 0.0, 0.0, 0.0])
}

/// The shield's force field material, ready to add.
pub fn field_material() -> CustomMaterial {
    CustomMaterial::new("force field", FORCE_FIELD)
        .see_through()
        .param(0, [1.0, 0.0, 0.0, 0.0])
}

/// The Tesla coil's plasma material, ready to add (solid: it only adds glow).
pub fn plasma_material() -> CustomMaterial {
    CustomMaterial::new("tesla plasma", TESLA_PLASMA).param(0, [1.0, 0.0, 0.0, 0.0])
}

/// The Tesla arcs' material, ready to add.
pub fn arc_material() -> CustomMaterial {
    CustomMaterial::new("tesla arc", TESLA_ARC).param(0, [1.0, 0.0, 0.0, 0.0])
}

/// Adds the power effects' materials to the world. Call once, on the first
/// frame: Engine builds a material's pipelines when it first draws it, so
/// adding them at the start keeps that work out of a fight.
pub fn install_materials(world: &mut World) -> EngineResult<()> {
    if MATERIALS.get().is_some() {
        return Ok(());
    }
    let bubble = world.add_material(bubble_material())?;
    let ice = world.add_material(ice_material())?;
    let field = world.add_material(field_material())?;
    let plasma = world.add_material(plasma_material())?;
    let arc = world.add_material(arc_material())?;
    let _ = MATERIALS.set(FxMaterials {
        bubble,
        ice,
        field,
        plasma,
        arc,
    });
    Ok(())
}

/// Gives a freshly placed rescue bubble its film (when installed).
pub fn dress_bubble(world: &mut World, id: EntityId) {
    if let Some(m) = MATERIALS.get() {
        let _ = world.set_custom_material(id, m.bubble);
    }
}

/// Gives a freshly placed shield shell its force field (when installed).
pub fn dress_field(world: &mut World, id: EntityId) {
    if let Some(m) = MATERIALS.get() {
        let _ = world.set_custom_material(id, m.field);
    }
}

/// Gives a Tesla tower's glowing part its plasma (when installed).
pub fn dress_plasma(world: &mut World, id: EntityId) {
    if let Some(m) = MATERIALS.get() {
        let _ = world.set_custom_material(id, m.plasma);
    }
}

/// Gives a Tesla arc shape its racing pulses (when installed).
pub fn dress_arc(world: &mut World, id: EntityId) {
    if let Some(m) = MATERIALS.get() {
        let _ = world.set_custom_material(id, m.arc);
    }
}

/// A shield's shell: a smooth unit sphere (place it with a scale) in the
/// shield's colour; the force field material draws the honeycomb. Centre
/// at the origin.
pub fn shield_sphere() -> Mesh {
    static MESH: OnceLock<Mesh> = OnceLock::new();
    let unit = MESH.get_or_init(|| {
        let (around, down) = (48u32, 28u32);
        let mut m = Mesh::new();
        let mut ids = Vec::new();
        for j in 0..=down {
            let v = j as f32 / down as f32 * std::f32::consts::PI;
            for i in 0..=around {
                let u = i as f32 / around as f32 * std::f32::consts::TAU;
                let n = Vec3::new(v.sin() * u.cos(), v.cos(), v.sin() * u.sin());
                let id = m.add_point(n).expect("point");
                let _ = m.set_point_normal(id, n);
                let _ = m.set_point_color(
                    id,
                    Color {
                        a: 0.18,
                        ..rgb(140, 220, 255)
                    },
                );
                ids.push(id);
            }
        }
        let at = |i: u32, j: u32| ids[(j * (around + 1) + i) as usize];
        for j in 0..down {
            for i in 0..around {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                let _ = m.add_triangle(a, b, c);
                let _ = m.add_triangle(a, c, d);
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.1,
            emission: 0.3,
            ..SurfaceMaterial::DEFAULT
        });
        m
    });
    unit.clone()
}

/// Gives a freshly placed ice block its frost (when installed).
pub fn dress_ice(world: &mut World, id: EntityId) {
    if let Some(m) = MATERIALS.get() {
        let _ = world.set_custom_material(id, m.ice);
    }
}

/// A block of clear ice round a person: a rough slab, wider at the foot,
/// with crystal points breaking out of the top and sides. Origin at the
/// feet. See-through, glinting.
pub fn ice_block() -> Mesh {
    static MESH: OnceLock<Mesh> = OnceLock::new();
    MESH.get_or_init(|| {
        let mut m = Mesh::new();
        let ice = |a: f32| Color {
            a,
            ..rgb(196, 232, 255)
        };
        // The slab: rings of corners from the foot up, each nudged.
        const SIDES: usize = 9;
        let rows: [(f32, f32); 6] = [
            (0.0, 0.78),
            (0.12, 0.84),
            (0.7, 0.74),
            (1.35, 0.7),
            (1.95, 0.6),
            (2.25, 0.32),
        ];
        let mut ring_ids = Vec::new();
        for (r, &(y, rad)) in rows.iter().enumerate() {
            let mut ids = Vec::new();
            for i in 0..SIDES {
                let k = (r * SIDES + i) as u32;
                let a = std::f32::consts::TAU * (i as f32 + 0.3 * wobble(k)) / SIDES as f32;
                let rr = rad * (1.0 + 0.12 * wobble(k + 101));
                let yy = y + if r == 0 { 0.0 } else { 0.08 * wobble(k + 202) };
                let p = Vec3::new(a.cos() * rr, yy, a.sin() * rr * 0.85);
                let id = m.add_point(p).expect("point");
                let _ = m.set_point_color(id, ice(0.42 + 0.1 * wobble(k + 303).abs()));
                ids.push(id);
            }
            ring_ids.push(ids);
        }
        for w in ring_ids.windows(2) {
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                let _ = m.add_triangle(w[0][i], w[1][j], w[0][j]);
                let _ = m.add_triangle(w[0][i], w[1][i], w[1][j]);
            }
        }
        // The top: a jagged crown closing the slab.
        let top = m.add_point(Vec3::new(0.05, 2.5, -0.04)).expect("point");
        let _ = m.set_point_color(top, ice(0.5));
        let last = ring_ids.last().expect("rows");
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let _ = m.add_triangle(last[i], top, last[j]);
        }
        // Crystal points breaking out: thin pyramids.
        for k in 0..7u32 {
            let a = std::f32::consts::TAU * (k as f32 / 7.0 + 0.05 * wobble(k + 900));
            let y = 0.4 + 1.8 * (wobble(k + 950) * 0.5 + 0.5);
            let out = Vec3::new(a.cos(), 0.35 + 0.3 * wobble(k + 970), a.sin()).normalize();
            let base = Vec3::new(a.cos() * 0.55, y, a.sin() * 0.47);
            let len = 0.35 + 0.25 * wobble(k + 990).abs();
            let side = out.cross(Vec3::Y).normalize_or(Vec3::X) * 0.12;
            let up = out.cross(side).normalize_or(Vec3::Y) * 0.12;
            let tip = m.add_point(base + out * len).expect("point");
            let _ = m.set_point_color(tip, ice(0.62));
            let corners: Vec<PointId> = [side + up, side - up, -side - up, -side + up]
                .iter()
                .map(|c| {
                    let id = m.add_point(base + *c).expect("point");
                    let _ = m.set_point_color(id, ice(0.4));
                    id
                })
                .collect();
            for i in 0..4 {
                let _ = m.add_triangle(corners[i], corners[(i + 1) % 4], tip);
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.04,
            metallic: 0.25,
            emission: 0.18,
            ..SurfaceMaterial::DEFAULT
        });
        m
    })
    .clone()
}

/// The rescue bubble: a soap-film sphere with a rainbow sheen, faint in
/// the middle and stronger toward its rim bands. Centre at the origin.
pub fn bubble_sphere(radius: f32, gold: bool) -> Mesh {
    let (around, down) = (40u32, 24u32);
    let mut m = Mesh::new();
    let mut ids = Vec::new();
    for j in 0..=down {
        let v = j as f32 / down as f32 * std::f32::consts::PI;
        for i in 0..=around {
            let u = i as f32 / around as f32 * std::f32::consts::TAU;
            let n = Vec3::new(v.sin() * u.cos(), v.cos(), v.sin() * u.sin());
            let id = m.add_point(n * radius).expect("point");
            let _ = m.set_point_normal(id, n);
            // Film colours drift round the sphere.
            let t = (v * 2.0 + u * 0.5).sin() * 0.5 + 0.5;
            let c = if gold {
                lerp(rgb(255, 214, 120), rgb(255, 250, 220), t)
            } else {
                lerp(rgb(150, 220, 255), rgb(255, 170, 230), t)
            };
            let rim = 1.0 - v.sin().powf(4.0) * 0.5;
            let _ = m.set_point_color(
                id,
                Color {
                    a: 0.16 + 0.14 * rim,
                    ..c
                },
            );
            ids.push(id);
        }
    }
    let at = |i: u32, j: u32| ids[(j * (around + 1) + i) as usize];
    for j in 0..down {
        for i in 0..around {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            let _ = m.add_triangle(a, b, c);
            let _ = m.add_triangle(a, c, d);
        }
    }
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.02,
        metallic: 0.4,
        emission: 0.55,
        ..SurfaceMaterial::DEFAULT
    });
    m
}

fn lerp(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// The freeze ray: a widening cone of frost from `from` to `to`, with
/// glittering crystals and a cold mist.
pub fn frost_cone(world: &mut World, from: Vec3, to: Vec3, core: Color, edge: Color, widen: f32) {
    let len = from.distance(to);
    if !len.is_finite() || len < 0.1 {
        return;
    }
    let dir = (to - from) / len;
    let n = ((len / 0.45) as usize).clamp(4, 60);
    let p = world.particles_mut();
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let at = from + dir * (len * f);
        let wide = 0.15 + len * f * widen;
        let _ = p.burst(
            ParticleEmitter::new(at)
                .with_mode(ParticleMode::Burst)
                .with_shape(ParticleShape::Sphere)
                .with_burst_count(5)
                .with_size(0.14 + 0.25 * f)
                .with_size_variation(0.5)
                .with_lifetime(0.45 + 0.3 * f)
                .with_spread(Vec3::splat(wide))
                .with_velocity(dir * 5.0)
                .with_velocity_jitter(Vec3::splat(0.6))
                .with_drag(2.5)
                .with_color(core)
                .with_secondary_color(edge)
                .with_size_over_life(SizeOverLife::GrowThenFade)
                .with_seed(i as u32 * 7 + 1)
                .with_emissive_intensity(3.0),
        );
        // Crystals glinting in the cold.
        let _ = p.burst(
            ParticleEmitter::new(at)
                .with_mode(ParticleMode::Burst)
                .with_burst_count(3)
                .with_size(0.05)
                .with_lifetime(0.7)
                .with_spread(Vec3::splat(wide * 0.8))
                .with_velocity_jitter(Vec3::splat(0.4))
                .with_color(rgb(255, 255, 255))
                .with_silhouette(ParticleSilhouette::RuneMote)
                .with_seed(i as u32 * 13 + 5)
                .with_emissive_intensity(6.0),
        );
    }
    // Cold mist hanging where it went.
    let _ = p.burst(
        ParticleEmitter::smoke(to, 1.2)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(10)
            .with_color(Color::rgba(220, 240, 255, 90))
            .with_secondary_color(Color::rgba(255, 255, 255, 30)),
    );
}

/// A burst of rays: a fan of thin bright rays from `from`, spread over the
/// cone that ends at `to`, each ending in a spray of sparks, with a flash
/// at the hand. Nothing of frost in it: no crystals, no mist.
pub fn ray_cone(world: &mut World, from: Vec3, to: Vec3, core: Color, edge: Color, widen: f32) {
    let len = from.distance(to);
    if !len.is_finite() || len < 0.1 {
        return;
    }
    let dir = (to - from) / len;
    let (u, v) = dir.any_orthonormal_pair();
    let p = world.particles_mut();
    // The rays, laid out on a sunflower's spiral so they fill the cone evenly.
    const RAYS: usize = 11;
    /// How far a dash is drawn out along its flight.
    // (A streak is 0.22 of its size wide and 1 + 30 x speed x stretch
    // of it long: about 7 cm by 1.5 m here.)
    const STRETCH: f32 = 0.02;
    // Each ray is drawn like the villains' ray guns' (a string of small
    // lights that shrink away), a little thinner: in the showroom
    // (`HW_SHOW=cones`) streaks flying along the ray did not show at all.
    // Engine takes 512 bursts a frame and drops the rest without a word
    // (`TRANSIENT`): a light every 30 cm on eleven rays was 530, and the
    // effects fired after them never appeared. So a dash a metre, each
    // stretched along its flight into a piece of the ray.
    let steps = (len as usize).clamp(4, 16);
    for k in 0..RAYS {
        let out = ((k as f32 + 0.5) / RAYS as f32).sqrt() * len * widen;
        let turn = k as f32 * 2.399_963;
        let end = to + (u * turn.cos() + v * turn.sin()) * out;
        let along = (end - from).normalize_or_zero();
        for i in 0..=steps {
            let f = i as f32 / steps as f32;
            let _ = p.burst(
                ParticleEmitter::new(from.lerp(end, f))
                    .with_mode(ParticleMode::Burst)
                    .with_burst_count(1)
                    .with_size(0.32 - 0.1 * f)
                    // The far end goes out last: the burst is seen to fly.
                    .with_lifetime(0.22 + 0.2 * f)
                    .with_velocity(along * 7.0)
                    .with_velocity_stretch(STRETCH)
                    .with_silhouette(ParticleSilhouette::SparkStreak)
                    .with_color(core)
                    .with_secondary_color(edge)
                    .with_size_over_life(SizeOverLife::Shrink)
                    .with_seed((k * 96 + i) as u32)
                    .with_emissive_intensity(7.0),
            );
        }
        // Where a ray ends: sparks thrown on along it.
        let _ = p.burst(
            ParticleEmitter::new(end)
                .with_mode(ParticleMode::Burst)
                .with_burst_count(9)
                .with_size(0.09)
                .with_size_variation(0.5)
                .with_lifetime(0.5)
                .with_velocity(along * 3.0)
                .with_velocity_jitter(Vec3::splat(2.6))
                .with_drag(2.0)
                .with_color(edge)
                .with_secondary_color(core)
                .with_size_over_life(SizeOverLife::Shrink)
                .with_seed(k as u32 * 31 + 9)
                .with_emissive_intensity(6.0),
        );
    }
    // The flash at the hand.
    let _ = p.burst(
        ParticleEmitter::new(from + dir * 0.15)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(14)
            .with_size(0.3)
            .with_lifetime(0.16)
            .with_spread(Vec3::splat(0.06))
            .with_color(core)
            .with_secondary_color(edge)
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_size_over_life(SizeOverLife::Shrink)
            .with_emissive_intensity(9.0),
    );
}

/// A siphon: dark mist filling the cone from `from` to `to`, and bright
/// motes of what it takes streaming back to the hand.
pub fn siphon_cone(world: &mut World, from: Vec3, to: Vec3, core: Color, edge: Color, widen: f32) {
    let len = from.distance(to);
    if !len.is_finite() || len < 0.1 {
        return;
    }
    let dir = (to - from) / len;
    let n = ((len / 0.6) as usize).clamp(4, 40);
    let dark = lerp(edge, rgb(20, 8, 40), 0.7);
    let p = world.particles_mut();
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let at = from + dir * (len * f);
        let wide = 0.12 + len * f * widen;
        // The dark, drawn slowly back.
        let _ = p.burst(
            ParticleEmitter::smoke(at, 0.3 + 0.5 * f)
                .with_mode(ParticleMode::Burst)
                .with_burst_count(3)
                .with_lifetime(0.9)
                .with_spread(Vec3::splat(wide))
                .with_velocity(dir * -1.2)
                .with_color(Color { a: 0.55, ..dark })
                .with_secondary_color(Color { a: 0.0, ..edge })
                .with_seed(i as u32 * 5 + 2),
        );
        // What is taken: lights that fall into the hand, faster and faster.
        let _ = p.burst(
            ParticleEmitter::new(at)
                .with_mode(ParticleMode::Burst)
                .with_shape(ParticleShape::Sphere)
                .with_burst_count(4)
                .with_size(0.07)
                .with_size_variation(0.5)
                .with_lifetime(0.55 + 0.35 * f)
                .with_spread(Vec3::splat(wide))
                .with_velocity(dir * (-len * f / (0.55 + 0.35 * f)))
                .with_force(ParticleForce::Radial {
                    center: from,
                    strength: -6.0,
                })
                .with_color(core)
                .with_secondary_color(edge)
                .with_silhouette(ParticleSilhouette::SoftOrb)
                .with_size_over_life(SizeOverLife::Shrink)
                .with_seed(i as u32 * 11 + 3)
                .with_emissive_intensity(7.0),
        );
    }
}

/// Ice breaking: shards flying out, glittering dust, a puff of cold.
pub fn shatter(world: &mut World, at: Vec3) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(70)
            .with_size(0.13)
            .with_size_variation(0.6)
            .with_lifetime(0.9)
            .with_spread(Vec3::new(0.5, 0.9, 0.5))
            .with_velocity(Vec3::Y * 2.0)
            .with_velocity_jitter(Vec3::splat(6.0))
            .with_acceleration(Vec3::Y * -14.0)
            .with_color(rgb(210, 240, 255))
            .with_secondary_color(rgb(255, 255, 255))
            .with_silhouette(ParticleSilhouette::SparkStreak)
            .with_velocity_stretch(0.03)
            .with_emissive_intensity(2.5),
    );
    let _ = p.burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(40)
            .with_size(0.05)
            .with_lifetime(1.2)
            .with_spread(Vec3::splat(0.8))
            .with_velocity_jitter(Vec3::splat(1.5))
            .with_color(rgb(255, 255, 255))
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(6.0),
    );
    let _ = p.burst(
        ParticleEmitter::smoke(at, 1.0)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(8)
            .with_color(Color::rgba(230, 245, 255, 110))
            .with_secondary_color(Color::rgba(255, 255, 255, 30)),
    );
}

/// Frost motes drifting off someone chilled.
pub fn chill(world: &mut World, at: Vec3) {
    let _ = world.particles_mut().burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(10)
            .with_size(0.06)
            .with_lifetime(0.9)
            .with_spread(Vec3::new(0.35, 0.8, 0.35))
            .with_velocity(Vec3::Y * -0.4)
            .with_velocity_jitter(Vec3::splat(0.25))
            .with_color(rgb(190, 230, 255))
            .with_secondary_color(rgb(255, 255, 255))
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(3.0),
    );
}

/// A teleport: a column of light that draws in (leaving) or bursts out
/// (arriving), with a ring on the ground.
pub fn teleport(world: &mut World, feet: Vec3, core: Color, edge: Color, arriving: bool) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 1.0)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(140)
            .with_size(0.09)
            .with_lifetime(0.6)
            .with_spread(Vec3::new(0.7, 1.0, 0.7))
            .with_velocity(Vec3::Y * if arriving { -2.5 } else { 3.5 })
            .with_force(ParticleForce::Radial {
                center: feet + Vec3::Y * 1.0,
                strength: if arriving { 4.0 } else { -6.0 },
            })
            .with_color(core)
            .with_secondary_color(edge)
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(7.0),
    );
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 1.0)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(1)
            .with_size(if arriving { 2.6 } else { 1.8 })
            .with_lifetime(0.3)
            .with_spread(Vec3::ZERO)
            .with_color(core)
            .with_size_over_life(SizeOverLife::GrowThenFade)
            .with_emissive_intensity(6.0),
    );
    let ring = Decal::new(DecalKind::Power, feet + Vec3::Y * 0.2, Vec3::Y, 2.4)
        .tint(edge)
        .emission(3.0)
        .depth(1.2)
        .lifetime(0.8)
        .fade(0.05, 0.6);
    let _ = world.spawn_decal(ring);
}

/// Hypnotic spirals: motes winding round a point (a ray's end, a head).
pub fn spiral(world: &mut World, at: Vec3, core: Color, edge: Color, size: f32) {
    let p = world.particles_mut();
    for k in 0..3 {
        let _ = p.burst(
            ParticleEmitter::new(at + Vec3::Y * (k as f32 * 0.08))
                .with_mode(ParticleMode::Burst)
                .with_shape(ParticleShape::Ring)
                .with_burst_count(18)
                .with_size(0.06 * size + 0.02)
                .with_lifetime(0.6)
                .with_spread(Vec3::new(
                    0.35 * size * (k + 1) as f32,
                    0.02,
                    0.35 * size * (k + 1) as f32,
                ))
                .with_force(ParticleForce::Vortex {
                    axis: Vec3::Y,
                    strength: 9.0,
                })
                .with_color(if k % 2 == 0 { core } else { edge })
                .with_silhouette(ParticleSilhouette::RuneMote)
                .with_seed(k as u32 + 1)
                .with_emissive_intensity(5.0),
        );
    }
}

/// A rescue bubble on its way: up out of the place, over, and gently down
/// where it was sent, with the person inside.
struct Floating {
    sphere: EntityId,
    /// Who is inside, how high over the bubble's foot they are held, and
    /// whether they walk on once set down (the hurt go to the ambulance).
    person: Option<(crate::radioview::Shown, f32, bool)>,
    from: Vec3,
    to: Option<Vec3>,
    age: f32,
    gold: bool,
    hero: u32,
    /// Where its centre is now.
    at: Vec3,
}

/// The bubbles in the air.
#[derive(Default)]
pub struct Bubbles {
    list: BTreeMap<u32, Floating>,
    next: u32,
    /// People set down out of bubbles that walk on: who, their feet, and
    /// which way the bubble carried them.
    pub landed: Vec<(crate::radioview::Shown, Vec3, Vec3)>,
}

/// How long a bubble floats (s), and how high it rises on the way (m).
pub const FLOAT_SECONDS: f32 = hw_sim::combat::BUBBLE_SECONDS as f32;
const FLOAT_HEIGHT: f32 = 4.0;
/// Its size round a person (m).
const RADIUS: f32 = 1.25;

impl Bubbles {
    /// A bubble forms round someone at `at` (their feet), sent by `hero`;
    /// gives its number (see [`Self::hold`]).
    pub fn start(&mut self, world: &mut World, at: Vec3, gold: bool, hero: u32) -> Option<u32> {
        let centre = at + Vec3::Y * 1.05;
        let sphere = world
            .place(
                bubble_sphere(RADIUS, gold),
                Place::new(centre.x, centre.y, centre.z),
            )
            .ok()?;
        dress_bubble(world, sphere);
        self.next = self.next.wrapping_add(1);
        self.list.insert(
            self.next,
            Floating {
                sphere,
                person: None,
                from: at,
                to: None,
                age: 0.0,
                gold,
                hero,
                at: centre,
            },
        );
        Some(self.next)
    }

    /// Bubble `key` holds `who`, `lift` metres over its foot; `walk_on`:
    /// set down, they walk off (see [`Self::landed`]).
    pub fn hold(
        &mut self,
        world: &mut World,
        key: u32,
        who: crate::radioview::Shown,
        lift: f32,
        walk_on: bool,
    ) {
        match self.list.get_mut(&key) {
            Some(f) => f.person = Some((who, lift, walk_on)),
            None => world.despawn(who.e),
        }
    }

    /// Where the newest of `hero`'s bubbles is going.
    pub fn land(&mut self, hero: u32, to: Vec3) {
        if let Some(f) = self
            .list
            .values_mut()
            .rev()
            .find(|f| f.hero == hero && f.to.is_none())
        {
            f.to = Some(to);
        }
    }

    pub fn update(&mut self, world: &mut World, dt: f32) {
        let mut done = Vec::new();
        for (k, f) in self.list.iter_mut() {
            f.age += dt;
            let to = f.to.unwrap_or(f.from + Vec3::Y * 0.5);
            let t = (f.age / FLOAT_SECONDS).clamp(0.0, 1.0);
            // Ease in and out, rising in an arc, and a gentle bob.
            let s = hw_core::ease::s_curve(t);
            let feet = f.from.lerp(to, s)
                + Vec3::Y
                    * (FLOAT_HEIGHT * (std::f32::consts::PI * t).sin()
                        + 0.12 * (f.age * 5.0).sin());
            let spin = f.age * 40.0;
            let centre = feet + Vec3::Y * 1.05;
            f.at = centre;
            let _ = world.set_place(
                f.sphere,
                Place::new(centre.x, centre.y, centre.z).with_yaw_deg(spin),
            );
            if let Some((p, lift, _)) = f.person {
                let _ = world.set_place(
                    p.e,
                    Place::new(feet.x, feet.y + lift, feet.z).with_yaw_deg(spin * 0.5),
                );
            }
            if t >= 1.0 {
                done.push(*k);
            }
        }
        for k in done {
            let Some(f) = self.list.remove(&k) else {
                continue;
            };
            // It pops: a ring of film droplets.
            let at = f.at;
            world.despawn(f.sphere);
            match f.person {
                Some((p, _, true)) => {
                    let to = f.to.unwrap_or(f.from);
                    let _ = world.set_place(p.e, Place::new(to.x, to.y, to.z));
                    self.landed.push((p, to, to - f.from));
                }
                Some((p, _, false)) => world.despawn(p.e),
                None => {}
            }
            let c = if f.gold {
                rgb(255, 220, 140)
            } else {
                rgb(170, 225, 255)
            };
            let _ = world.particles_mut().burst(
                ParticleEmitter::new(at)
                    .with_mode(ParticleMode::Burst)
                    .with_shape(ParticleShape::Sphere)
                    .with_burst_count(60)
                    .with_size(0.06)
                    .with_lifetime(0.6)
                    .with_spread(Vec3::splat(RADIUS))
                    .with_velocity_jitter(Vec3::splat(2.0))
                    .with_acceleration(Vec3::Y * -6.0)
                    .with_color(c)
                    .with_secondary_color(rgb(255, 255, 255))
                    .with_emissive_intensity(4.0),
            );
        }
    }
}

/// Cap on simultaneously active [`FxLine`]s managed by [`PowerVfx`] (well
/// within Engine's `MAX_FX_LINE_SEGMENTS = 8192`).
pub const MAX_POWER_LINES: usize = 64;
/// Cap on simultaneously active [`FxVolume`]s managed by [`PowerVfx`] (well
/// below Engine's `MAX_FX_VOLUMES = 256`).
pub const MAX_POWER_VOLUMES: usize = 128;
/// Cap on simultaneously active [`BodyFx`] overlays managed by [`PowerVfx`]
/// (below Engine's `MAX_BODY_FX = 64`).
pub const MAX_POWER_BODIES: usize = 48;

struct TimedLine {
    id: FxLineId,
    age: f32,
    life: f32,
    opacity: f32,
}

struct TimedVolume {
    id: FxVolumeId,
    age: f32,
    life: f32,
    start_radius: f32,
    end_radius: f32,
    opacity: f32,
    rise: f32,
}

struct TimedBody {
    id: BodyFxId,
    entity: EntityId,
    look: BodyLook,
    age: f32,
    life: f32,
    peak_amount: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum StatusOverlay {
    Frost,
    Charmed,
    Shield,
    Rallied,
}

/// Orthonormal basis `(right, up)` perpendicular to `dir`.
fn perp_basis(dir: Vec3) -> (Vec3, Vec3) {
    let ref_up = if dir.y.abs() < 0.92 { Vec3::Y } else { Vec3::X };
    let right = dir.cross(ref_up).normalize_or(Vec3::X);
    let up = right.cross(dir).normalize_or(Vec3::Y);
    (right, up)
}

/// A deterministic jagged lightning polyline from `a` to `b`.
pub fn lightning_points(a: Vec3, b: Vec3, seed: u32) -> Vec<Vec3> {
    let delta = b - a;
    let len = delta.length();
    if len < 0.05 {
        return vec![a, b];
    }
    let dir = delta / len;
    let (right, up) = perp_basis(dir);
    let segs = 8usize;
    let amp = (len * 0.085).clamp(0.08, 1.1);
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        let mut p = a.lerp(b, t);
        if i > 0 && i < segs {
            // Taper displacement to zero at both endpoints.
            let env = (t * std::f32::consts::PI).sin();
            let k = seed.wrapping_mul(31).wrapping_add(i as u32 * 17);
            p += right * (wobble(k) * amp * env) + up * (wobble(k + 7) * amp * env);
        }
        pts.push(p);
    }
    pts
}

/// A deterministic helical polyline winding from `a` to `b` (for hypno rays).
pub fn helix_points(a: Vec3, b: Vec3, radius: f32, turns: f32, phase: f32) -> Vec<Vec3> {
    let delta = b - a;
    let len = delta.length();
    if len < 0.05 {
        return vec![a, b];
    }
    let dir = delta / len;
    let (right, up) = perp_basis(dir);
    let steps = 18usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let env = (t * std::f32::consts::PI).sin().max(0.0).sqrt();
        let ang = phase + t * turns * std::f32::consts::TAU;
        let r = radius * env;
        pts.push(a.lerp(b, t) + (right * ang.cos() + up * ang.sin()) * r);
    }
    pts
}

/// A horizontal closed circle of `sides` points around `center` (for sigils).
pub fn ring_points(center: Vec3, radius: f32, sides: usize) -> Vec<Vec3> {
    let n = sides.max(6);
    let r = radius.max(0.05);
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            center + Vec3::new(a.cos() * r, 0.0, a.sin() * r)
        })
        .collect()
}

/// Lifetime-managed Engine [`FxLine`], [`FxVolume`], and [`BodyFx`] effects
/// for superhero powers, capped well below Engine's resource limits.
#[derive(Default)]
pub struct PowerVfx {
    lines: Vec<TimedLine>,
    volumes: Vec<TimedVolume>,
    timed_bodies: Vec<TimedBody>,
    status_bodies: BTreeMap<(EntityId, StatusOverlay), BodyFxId>,
    seed: u32,
}

/// The width of a volume's eddies (m) from the radius it starts at: a fixed
/// grain in metres, so flames, smoke and vapour keep their filaments as the
/// burst swells instead of stretching them (Engine's flowing textures).
fn eddy(radius: f32, share: f32) -> f32 {
    (radius * share).clamp(0.12, 1.5)
}

impl PowerVfx {
    fn next_seed(&mut self) -> u32 {
        self.seed = self.seed.wrapping_add(1).max(1);
        self.seed
    }

    pub fn active_lines(&self) -> usize {
        self.lines.len()
    }

    pub fn active_volumes(&self) -> usize {
        self.volumes.len()
    }

    pub fn active_bodies(&self) -> usize {
        self.timed_bodies.len() + self.status_bodies.len()
    }

    /// Spawns a fading [`FxLine`] for `life` seconds, evicting the oldest if at cap.
    pub fn spawn_line(&mut self, world: &mut World, line: FxLine, life: f32) {
        if line.points.len() < 2 || life <= 0.0 {
            return;
        }
        while self.lines.len() >= MAX_POWER_LINES {
            let old = self.lines.remove(0);
            world.fx_lines_mut().remove(old.id);
        }
        let opacity = line.opacity;
        if let Ok(id) = world.fx_lines_mut().spawn(line) {
            self.lines.push(TimedLine {
                id,
                age: 0.0,
                life,
                opacity,
            });
        }
    }

    /// A crisp glowing energy beam: thin white-hot core inside a wider coloured sheath.
    pub fn energy_beam(
        &mut self,
        world: &mut World,
        a: Vec3,
        b: Vec3,
        colours: (Color, Color),
        width: f32,
        life: f32,
    ) {
        if a.distance_squared(b) < 0.0025 {
            return;
        }
        let (core, edge) = colours;
        let w = width.clamp(0.01, 2.5);
        self.spawn_line(
            world,
            FxLine::open(vec![a, b], edge)
                .width(w)
                .glow(2.6)
                .opacity(0.65),
            life,
        );
        self.spawn_line(
            world,
            FxLine::open(vec![a, b], core)
                .width((w * 0.45).max(0.006))
                .glow(5.2)
                .opacity(1.0),
            life * 0.85,
        );
    }

    /// A jagged two-branch lightning bolt between `a` and `b`.
    pub fn lightning_beam(
        &mut self,
        world: &mut World,
        a: Vec3,
        b: Vec3,
        core: Color,
        edge: Color,
        seed: u32,
    ) {
        if a.distance_squared(b) < 0.0025 {
            return;
        }
        let main_pts = lightning_points(a, b, seed);
        let fork_pts = lightning_points(a, b, seed.wrapping_add(137));
        self.spawn_line(
            world,
            FxLine::open(fork_pts, edge)
                .width(0.032)
                .glow(3.4)
                .opacity(0.75),
            0.28,
        );
        self.spawn_line(
            world,
            FxLine::open(main_pts, core)
                .width(0.055)
                .glow(6.0)
                .opacity(1.0),
            0.24,
        );
    }

    /// Twin intertwining helixes for psychic / hypno rays.
    pub fn hypno_beam(&mut self, world: &mut World, a: Vec3, b: Vec3, core: Color, edge: Color) {
        if a.distance_squared(b) < 0.0025 {
            return;
        }
        let h1 = helix_points(a, b, 0.22, 3.0, 0.0);
        let h2 = helix_points(a, b, 0.22, 3.0, std::f32::consts::PI);
        self.spawn_line(
            world,
            FxLine::open(h1, core).width(0.035).glow(4.4).opacity(0.95),
            0.45,
        );
        self.spawn_line(
            world,
            FxLine::open(h2, edge).width(0.03).glow(3.6).opacity(0.85),
            0.45,
        );
    }

    /// A closed glowing ring sigil on a horizontal plane (holds, meteor targets).
    pub fn sigil_ring(
        &mut self,
        world: &mut World,
        center: Vec3,
        radius: f32,
        color: Color,
        width: f32,
        life: f32,
    ) {
        let pts = ring_points(center, radius, 24);
        self.spawn_line(
            world,
            FxLine::closed(pts, color)
                .width(width.clamp(0.01, 0.5))
                .glow(4.2)
                .opacity(0.9),
            life,
        );
    }

    /// A painted seal on the ground round `center`, laid over slopes, kerbs
    /// and rubble; it draws itself round its rim.
    pub fn seal(
        &mut self,
        world: &mut World,
        art: SealArt,
        center: Vec3,
        radius: f32,
        color: Color,
        life: f32,
    ) {
        let turn = wobble(self.next_seed()) * std::f32::consts::TAU;
        let line = FxLine::seal(art, (center, Vec3::Y), radius, turn, 1.5, color).glow(3.4);
        self.spawn_line(world, line, life);
    }

    /// Spawns a fading/expanding [`FxVolume`], evicting the oldest if at cap.
    pub fn spawn_volume(
        &mut self,
        world: &mut World,
        mut vol: FxVolume,
        life: f32,
        end_radius: f32,
        rise: f32,
    ) {
        if life <= 0.0 || vol.radius <= 0.01 {
            return;
        }
        while self.volumes.len() >= MAX_POWER_VOLUMES {
            let old = self.volumes.remove(0);
            world.fx_volumes_mut().remove(old.id);
        }
        vol.seed = self.next_seed();
        let start_radius = vol.radius;
        let opacity = vol.opacity;
        if let Ok(id) = world.fx_volumes_mut().spawn(vol) {
            self.volumes.push(TimedVolume {
                id,
                age: 0.0,
                life,
                start_radius,
                end_radius: end_radius.max(0.02),
                opacity,
                rise,
            });
        }
    }

    /// Rolling volumetric flame paired with a subtle heat shimmer lens.
    pub fn fire_burst(&mut self, world: &mut World, at: Vec3, radius: f32, life: f32) {
        self.spawn_volume(
            world,
            FxVolume::fire(at, radius)
                .heat(4.2)
                .opacity(0.95)
                .flow_scale_m(eddy(radius, 0.3)),
            life,
            radius * 1.45,
            0.8,
        );
        self.spawn_volume(
            world,
            FxVolume::shimmer(at, radius * 1.35, 0.85).opacity(0.8),
            life * 1.15,
            radius * 1.8,
            0.9,
        );
    }

    /// Sinking volumetric frost vapour.
    pub fn frost_burst(&mut self, world: &mut World, at: Vec3, radius: f32, life: f32) {
        self.spawn_volume(
            world,
            FxVolume::frost(at, radius)
                .opacity(0.85)
                .flow_scale_m(eddy(radius, 0.35)),
            life,
            radius * 1.35,
            -0.25,
        );
    }

    /// Rising volumetric smoke/dust cloud for craters, bombs and meteors.
    pub fn smoke_plume(
        &mut self,
        world: &mut World,
        at: Vec3,
        radius: f32,
        color: Color,
        life: f32,
    ) {
        self.spawn_volume(
            world,
            FxVolume::smoke(at, radius, color)
                .density(0.75)
                .opacity(0.85)
                .flow_scale_m(eddy(radius, 0.4)),
            life,
            radius * 1.6,
            1.1,
        );
    }

    /// Coiling dark mist with glowing filaments for necrotic effects.
    pub fn necrotic_mist(
        &mut self,
        world: &mut World,
        at: Vec3,
        radius: f32,
        color: Color,
        life: f32,
    ) {
        self.spawn_volume(
            world,
            FxVolume::mist(at, radius, color)
                .opacity(0.9)
                .flow_scale_m(eddy(radius, 0.35)),
            life,
            radius * 1.4,
            0.3,
        );
    }

    /// Volumetric flash of light at an impact point.
    pub fn glow_flash(
        &mut self,
        world: &mut World,
        at: Vec3,
        radius: f32,
        color: Color,
        life: f32,
    ) {
        self.spawn_volume(
            world,
            FxVolume::glow(at, radius, color).heat(3.2).opacity(0.9),
            life,
            radius * 1.3,
            0.2,
        );
    }

    fn make_body_room(&mut self, world: &mut World) {
        while self.active_bodies() >= MAX_POWER_BODIES {
            if !self.timed_bodies.is_empty() {
                let old = self.timed_bodies.remove(0);
                world.body_fx_mut().remove(old.id);
            } else if let Some((&k, &id)) = self.status_bodies.iter().next() {
                self.status_bodies.remove(&k);
                world.body_fx_mut().remove(id);
            } else {
                break;
            }
        }
    }

    /// Applies (or refreshes) a timed [`BodyFx`] overlay that fades out over `life` seconds.
    pub fn pulse_body(&mut self, world: &mut World, mut fx: BodyFx, life: f32) {
        if life <= 0.0 {
            return;
        }
        if let Some(existing) = self
            .timed_bodies
            .iter_mut()
            .find(|b| b.entity == fx.entity && b.look == fx.look)
        {
            existing.age = 0.0;
            existing.life = existing.life.max(life);
            existing.peak_amount = existing.peak_amount.max(fx.amount);
            if let Some(slot) = world.body_fx_mut().get_mut(existing.id) {
                slot.amount = existing.peak_amount;
                slot.color = fx.color;
                slot.glow = fx.glow;
            }
            return;
        }
        self.make_body_room(world);
        fx.seed = self.next_seed();
        let peak_amount = fx.amount;
        let entity = fx.entity;
        let look = fx.look;
        if let Ok(id) = world.body_fx_mut().spawn(fx) {
            self.timed_bodies.push(TimedBody {
                id,
                entity,
                look,
                age: 0.0,
                life,
                peak_amount,
            });
        }
    }

    /// Synchronises persistent status [`BodyFx`] overlays (frost, charm veins,
    /// shield/rally rim glow) with the current fighters and animated entities.
    pub fn sync_statuses(
        &mut self,
        world: &mut World,
        all: &[hw_net::EntityState],
        ents: &BTreeMap<hw_core::NetId, (EntityId, bool)>,
    ) {
        use hw_net::{
            EFFECT_CHARMED, EFFECT_CHILLED, EFFECT_FROZEN, EFFECT_RALLIED, EFFECT_SHIELD,
        };
        let mut wanted: BTreeMap<(EntityId, StatusOverlay), BodyFx> = BTreeMap::new();
        for s in all {
            let Some(c) = s.combat else { continue };
            let Some(&(ent, true)) = ents.get(&s.id) else {
                continue;
            };
            if c.effects & (EFFECT_FROZEN | EFFECT_CHILLED) != 0 {
                let amount = if c.effects & EFFECT_FROZEN != 0 {
                    0.9
                } else {
                    0.45
                };
                wanted.insert(
                    (ent, StatusOverlay::Frost),
                    BodyFx::frost(ent).amount(amount),
                );
            }
            if c.effects & EFFECT_CHARMED != 0 {
                wanted.insert(
                    (ent, StatusOverlay::Charmed),
                    BodyFx::veins(ent, rgb(255, 115, 225)).amount(0.75),
                );
            }
            if c.effects & EFFECT_SHIELD != 0 {
                wanted.insert(
                    (ent, StatusOverlay::Shield),
                    BodyFx::glow(ent, rgb(130, 225, 255))
                        .amount(0.55)
                        .with_glow(1.6),
                );
            } else if c.effects & EFFECT_RALLIED != 0 {
                wanted.insert(
                    (ent, StatusOverlay::Rallied),
                    BodyFx::glow(ent, rgb(255, 195, 110))
                        .amount(0.45)
                        .with_glow(1.3),
                );
            }
        }
        // Remove overlays whose status cleared or whose entity despawned.
        let stale: Vec<(EntityId, StatusOverlay)> = self
            .status_bodies
            .keys()
            .filter(|k| !wanted.contains_key(k))
            .copied()
            .collect();
        for k in stale {
            if let Some(id) = self.status_bodies.remove(&k) {
                world.body_fx_mut().remove(id);
            }
        }
        // Spawn or update wanted overlays.
        for (k, mut fx) in wanted {
            if let Some(&id) = self.status_bodies.get(&k) {
                if let Some(slot) = world.body_fx_mut().get_mut(id) {
                    slot.amount = fx.amount;
                    slot.color = fx.color;
                    slot.glow = fx.glow;
                }
            } else {
                self.make_body_room(world);
                fx.seed = self.next_seed();
                if let Ok(id) = world.body_fx_mut().spawn(fx) {
                    self.status_bodies.insert(k, id);
                }
            }
        }
        // Also prune timed overlays whose entity is no longer present.
        let live: std::collections::BTreeSet<EntityId> = ents
            .values()
            .filter(|(_, anim)| *anim)
            .map(|(e, _)| *e)
            .collect();
        self.timed_bodies.retain(|b| {
            if live.contains(&b.entity) {
                true
            } else {
                world.body_fx_mut().remove(b.id);
                false
            }
        });
    }

    /// Advances all timed lines, volumes and body overlays, removing expired ones.
    pub fn update(&mut self, world: &mut World, dt: f32) {
        let dt = dt.max(0.0);
        self.lines.retain_mut(|l| {
            l.age += dt;
            if l.age >= l.life {
                world.fx_lines_mut().remove(l.id);
                return false;
            }
            let u = (l.age / l.life).clamp(0.0, 1.0);
            if let Some(slot) = world.fx_lines_mut().get_mut(l.id) {
                // A seal draws itself, stands, and goes; a line flashes.
                let fade = if slot.seal.is_some() {
                    (u / 0.25).min((1.0 - u) / 0.2).min(1.0)
                } else {
                    (1.0 - u) * (1.0 - u)
                };
                slot.opacity = (l.opacity * fade).clamp(0.0, 1.0);
            }
            true
        });
        self.volumes.retain_mut(|v| {
            v.age += dt;
            if v.age >= v.life {
                world.fx_volumes_mut().remove(v.id);
                return false;
            }
            let u = (v.age / v.life).clamp(0.0, 1.0);
            let fade = (1.0 - u * u).clamp(0.0, 1.0);
            if let Some(slot) = world.fx_volumes_mut().get_mut(v.id) {
                slot.radius = v.start_radius + (v.end_radius - v.start_radius) * u;
                slot.center.y += v.rise * dt;
                slot.opacity = (v.opacity * fade).clamp(0.0, 1.0);
            }
            true
        });
        self.timed_bodies.retain_mut(|b| {
            b.age += dt;
            if b.age >= b.life {
                world.body_fx_mut().remove(b.id);
                return false;
            }
            let u = (b.age / b.life).clamp(0.0, 1.0);
            let fade = (1.0 - u).clamp(0.0, 1.0);
            if let Some(slot) = world.body_fx_mut().get_mut(b.id) {
                slot.amount = (b.peak_amount * fade).clamp(0.0, 1.0);
            }
            true
        });
    }

    /// Removes every tracked line, volume and body overlay from `world`.
    pub fn clear(&mut self, world: &mut World) {
        for l in self.lines.drain(..) {
            world.fx_lines_mut().remove(l.id);
        }
        for v in self.volumes.drain(..) {
            world.fx_volumes_mut().remove(v.id);
        }
        for b in self.timed_bodies.drain(..) {
            world.body_fx_mut().remove(b.id);
        }
        for (_, id) in std::mem::take(&mut self.status_bodies) {
            world.body_fx_mut().remove(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The WGSL of both materials compiles inside Engine's lit shader (no
    /// GPU needed: Engine checks it with naga).
    #[test]
    fn power_materials_compile() {
        bubble_material().check().expect("bubble film");
        ice_material().check().expect("ice frost");
        field_material().check().expect("force field");
        plasma_material().check().expect("tesla plasma");
        arc_material().check().expect("tesla arc");
    }

    #[test]
    fn power_vfx_geometry_builders_are_deterministic_and_bounded() {
        let a = Vec3::new(0.0, 1.2, 0.0);
        let b = Vec3::new(10.0, 1.5, 0.0);
        let bolt1 = lightning_points(a, b, 42);
        let bolt2 = lightning_points(a, b, 42);
        assert_eq!(bolt1, bolt2, "same seed produces identical lightning bolt");
        assert_eq!(bolt1.first().copied(), Some(a));
        assert_eq!(bolt1.last().copied(), Some(b));
        assert!(bolt1.len() >= 5);

        let helix = helix_points(a, b, 0.25, 3.0, 0.0);
        assert_eq!(helix.first().copied(), Some(a));
        assert_eq!(helix.last().copied(), Some(b));
        assert!(helix.iter().all(|p| p.is_finite()));

        let ring = ring_points(Vec3::new(3.0, 0.2, 4.0), 2.0, 16);
        assert_eq!(ring.len(), 16);
        for p in &ring {
            assert!(((p.x - 3.0).hypot(p.z - 4.0) - 2.0).abs() < 1e-4);
        }
    }

    #[test]
    fn power_vfx_enforces_caps_and_cleans_up_on_expiry() {
        let mut world = World::new();
        let mut vfx = PowerVfx::default();

        // Exceed line and volume caps: oldest are evicted so Engine limits are never hit.
        for i in 0..(MAX_POWER_LINES + 10) {
            vfx.energy_beam(
                &mut world,
                Vec3::new(0.0, 1.0, i as f32),
                Vec3::new(5.0, 1.0, i as f32),
                (rgb(120, 220, 255), rgb(40, 120, 255)),
                0.1,
                0.4,
            );
        }
        assert!(vfx.active_lines() <= MAX_POWER_LINES);

        for i in 0..(MAX_POWER_VOLUMES + 10) {
            vfx.fire_burst(&mut world, Vec3::new(i as f32, 1.0, 0.0), 0.6, 0.5);
        }
        assert!(vfx.active_volumes() <= MAX_POWER_VOLUMES);

        // Stepping past their lifetimes clears every line and volume cleanly.
        vfx.update(&mut world, 1.5);
        assert_eq!(vfx.active_lines(), 0);
        assert_eq!(vfx.active_volumes(), 0);

        // Clear removes everything immediately.
        vfx.sigil_ring(&mut world, Vec3::ZERO, 2.0, rgb(255, 120, 40), 0.05, 5.0);
        vfx.frost_burst(&mut world, Vec3::Y, 1.0, 5.0);
        assert!(vfx.active_lines() > 0 && vfx.active_volumes() > 0);
        vfx.clear(&mut world);
        assert_eq!(vfx.active_lines(), 0);
        assert_eq!(vfx.active_volumes(), 0);
        assert_eq!(vfx.active_bodies(), 0);
    }
}
