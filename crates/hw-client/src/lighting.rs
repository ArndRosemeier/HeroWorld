//! The town's light and look: sun shadows that reach across the town, the
//! colour grade and bloom for each hour, and how much of it each quality
//! level can afford.
//!
//! The look follows the usual lighting-artist recipe. By day: a warm sun,
//! slightly cooler shade, a little more colour and contrast than the raw
//! render (golden-age postcards, not a grey overcast photo). At night: a
//! cool, dim moonlit base, so the warm street lamps and lit windows are the
//! focal points, and bloom low enough that they glow without washing out.
//!
//! `HW_LOOK=plain` switches the grade, bloom and shadow changes off, to
//! compare with Engine's defaults.

use engine::prelude::*;
use engine::quality::Quality;
use glam::Vec3;

/// True unless `HW_LOOK=plain`.
fn styled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("HW_LOOK").map_or(true, |v| !v.eq_ignore_ascii_case("plain")))
}

/// Sun shadows for a town seen from street level and from the air. Three near
/// cascades keep nearby blocks and streets sharp, and Engine's far cascade
/// (`far_end_m`, off on Low) extends big casters out to 600–2000 m so rooftops
/// and flight views keep shadows across the skyline.
pub fn shadows(q: Quality) -> ShadowSettings {
    let (ends, far, size) = match q {
        Quality::Low => ([10.0, 35.0, 140.0], 0.0, 1024),
        Quality::Medium => ([14.0, 60.0, 300.0], 600.0, 2048),
        Quality::High => ([16.0, 80.0, 500.0], 1500.0, 2048),
        Quality::Ultra => ([20.0, 100.0, 700.0], 2000.0, 4096),
    };
    ShadowSettings {
        cascade_end_m: ends,
        far_end_m: far,
        map_size: size,
        ..ShadowSettings::default()
    }
}

/// Lamps that cast shadows at once (street lamps, kiosks, landmarks).
pub fn lamp_shadows(q: Quality) -> usize {
    match q {
        Quality::Low => 1,
        Quality::Medium => 3,
        Quality::High => 6,
        Quality::Ultra => 8,
    }
}

/// Ambient occlusion sized for buildings and streets: a little wider than
/// Engine's 1 m, so walls sit on the pavement and doorways and eaves read.
fn occlusion() -> AmbientOcclusion {
    AmbientOcclusion::new(1.6, 1.15).unwrap_or_default()
}

/// Physically based atmosphere for the golden-age skyline: warm aerial
/// perspective scaled so city distances read with depth.
pub fn atmosphere() -> Atmosphere {
    Atmosphere::earth().haze(4.0).distance_scale(3.0)
}

/// Volumetric cumulus clouds per quality level (off on Low, which keeps the
/// physical sky's flat layer).
pub fn clouds(q: Quality) -> Option<VolumetricClouds> {
    match q {
        Quality::Low => None,
        Quality::Medium => Some(VolumetricClouds::cumulus().steps(24).shadows(0.6)),
        Quality::High => Some(VolumetricClouds::cumulus().steps(36).shadows(0.75)),
        Quality::Ultra => Some(VolumetricClouds::cumulus().steps(48).shadows(0.85)),
    }
}

/// Sunbeam / moonlight shaft strength per quality level, gently boosted during
/// golden hour when low sun angles slice between buildings.
pub fn light_shafts(q: Quality, hour: f32) -> f32 {
    let base = match q {
        Quality::Low => 0.0,
        Quality::Medium => 1.5,
        Quality::High => 2.5,
        Quality::Ultra => 3.5,
    };
    base * (1.0 + 0.35 * golden(hour))
}

/// Subtle edge wear and cavity grime derived from the depth buffer (active
/// whenever ambient occlusion is on).
pub fn weathering() -> Weathering {
    Weathering::new(0.18, 0.25)
        .and_then(|w| w.edge_width(0.04))
        .unwrap_or(Weathering::NONE)
}

/// What keeps the tunnels, halls and caverns readable between two lamps: a
/// faint warm light from everywhere and a thin mist far walls fade into.
pub fn under_land() -> UnderLandLight {
    UnderLandLight {
        fill: rgb(255, 222, 184),
        strength: 0.045,
        mist: rgb(120, 140, 150),
        mist_strength: 0.012,
        mist_per_m: 0.006,
    }
}

/// Restrained auto exposure: opens gently indoors and at night without
/// flattening the mood of dusk, dawn, or bright golden-age daylight.
pub fn eye_adaptation() -> EyeAdaptation {
    EyeAdaptation::default()
        .range(0.8, 2.0)
        .and_then(|e| e.strength(0.42))
        .unwrap_or_default()
}

/// Camera motion blur for fast flight and the title-to-street swoop (off on
/// Low, when reduced motion is enabled, in headless screenshot mode, and while
/// walking or standing).
pub fn flight_motion_blur(
    q: Quality,
    speed: f32,
    swooping: bool,
    reduced_motion: bool,
    shooting: bool,
) -> Option<MotionBlur> {
    if q == Quality::Low || reduced_motion || shooting {
        return None;
    }
    if !swooping && speed < 12.0 {
        return None;
    }
    let t = if swooping {
        0.7
    } else {
        ((speed - 12.0) / 30.0).clamp(0.0, 1.0)
    };
    Some(
        MotionBlur::default()
            .shutter(0.25 + 0.35 * t)
            .max(10.0 + 10.0 * t),
    )
}

/// Sets what the quality level allows (after `World::set_quality`).
pub fn apply_quality(world: &mut World, q: Quality) {
    if !styled() {
        return;
    }
    world.set_shadows(Some(shadows(q)));
    world.set_lamp_shadow_budget(lamp_shadows(q));
    let _ = world.set_atmosphere(Some(atmosphere()));
    let _ = world.set_volumetric_clouds(clouds(q));
    let _ = world.set_light_shafts(light_shafts(q, 12.0));
    let _ = world.set_air_glow(1.2);
    let _ = world.set_under_land_light(Some(under_land()));
    world.set_eye_adaptation(Some(eye_adaptation()));
    if world.ambient_occlusion().is_some() {
        world.set_ambient_occlusion(Some(occlusion()));
        world.set_weathering(weathering());
    } else {
        world.set_weathering(Weathering::NONE);
    }
}

/// How much of the night look applies at `hour`: 0 by day, 1 from dusk to
/// dawn, blending through the golden and blue hours.
pub fn night(hour: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    let smooth = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Dusk 17.5 -> 19.5, dawn 4.5 -> 6.5.
    smooth(17.5, 19.5, h).max(1.0 - smooth(4.5, 6.5, h))
}

/// How golden the light is: 1 around sunrise and sunset, 0 at noon and
/// deep night.
pub fn golden(hour: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    let bump = |c: f32, w: f32| (1.0 - ((h - c) / w).abs()).clamp(0.0, 1.0);
    bump(18.0, 1.8).max(bump(6.0, 1.8))
}

/// Daylight: warm highlights, a touch of blue in the shade, a little more
/// colour and bite than the raw render. Restrained: the facades' own
/// colours carry the picture.
pub fn day_grade() -> ColorGrade {
    ColorGrade {
        exposure: -0.05,
        contrast: 1.1,
        saturation: 1.14,
        temperature: 0.1,
        tint: 0.0,
        shadows: Vec3::new(0.93, 0.97, 1.05),
        highlights: Vec3::new(1.04, 1.01, 0.95),
        vignette: 0.12,
        colors: Default::default(),
    }
}

/// Golden hour: warmer and richer still.
pub fn golden_grade() -> ColorGrade {
    ColorGrade {
        exposure: 0.0,
        contrast: 1.12,
        saturation: 1.2,
        temperature: 0.22,
        tint: 0.03,
        shadows: Vec3::new(0.9, 0.93, 1.08),
        highlights: Vec3::new(1.06, 1.0, 0.9),
        vignette: 0.16,
        colors: Default::default(),
    }
}

/// Night: moonlit blue shade, warm lights kept warm, darker corners.
pub fn night_grade() -> ColorGrade {
    ColorGrade {
        exposure: -0.2,
        contrast: 1.12,
        saturation: 1.05,
        temperature: -0.08,
        tint: 0.0,
        shadows: Vec3::new(0.82, 0.9, 1.12),
        highlights: Vec3::new(1.06, 1.0, 0.92),
        vignette: 0.22,
        colors: Default::default(),
    }
}

/// The grade at `hour`.
pub fn grade(hour: f32) -> ColorGrade {
    let day = day_grade().lerp(&golden_grade(), golden(hour) * (1.0 - night(hour)));
    day.lerp(&night_grade(), night(hour))
}

/// Bloom at `hour`: a soft halo by day (chrome, the sun on glass), more at
/// night so lamps and windows glow. Engine sets the exposure itself from
/// the sky, so only threshold, knee and strength change here.
pub fn bloom(world: &World, hour: f32) -> BloomSettings {
    let n = night(hour);
    let b = world.bloom();
    b.with_threshold(1.0 - 0.25 * n)
        .and_then(|b| b.with_soft_knee(0.6))
        .and_then(|b| b.with_intensity(0.3 + 0.2 * n))
        .unwrap_or(b)
}

/// Hours per step of the sun. Engine keeps the shadows of things that
/// don't move in a cache while the sun stays put, but the running day moves
/// it every frame, which would redraw them every frame. Stepping it a
/// quarter of a real second at a time keeps the cache for ~15 frames; even
/// at sunset a long shadow's tip moves less per step than a far shadow
/// texel.
pub const SUN_STEP_HOURS: f32 = (0.25 / hw_sim::clock::SECONDS_PER_HOUR) as f32;

/// `hour` rounded to the sun's step.
pub fn sun_step(hour: f32) -> f32 {
    (hour / SUN_STEP_HOURS).round() * SUN_STEP_HOURS
}

/// The sky at `hour`, with the look that goes with it. Use this instead
/// of `World::set_physical_sky`.
pub fn set_sky(world: &mut World, hour: f32) {
    set_sky_wet(world, hour, 0.0);
}

/// The sky at `hour` with the camera `wet` (0..1) under a rain cloud (the
/// weather tower's): the sky greys over and the sun goes in.
pub fn set_sky_wet(world: &mut World, hour: f32, wet: f32) {
    let hour = sun_step(hour);
    let w = wet.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * w;
    let sky = PhysicalSky {
        // A few more clouds than Engine's clear sky: something for the
        // sunset to colour and for the eye to rest on above the roofs.
        weather: SkyWeather {
            cover: mix(0.42, 0.97),
            density: mix(SkyWeather::CLEAR.density, 0.9),
            dark: mix(0.0, 0.45),
            sun: mix(1.0, 0.22),
            // Keep a light clear-weather fog baseline (0.07 -> 0.0062*0.07^2.2 > 1e-5)
            // so Engine's `tick_atmosphere` keeps `world.screen_haze()` non-empty and
            // `light_shafts` / `air_glow` remain active without washing out the skyline.
            fog: mix(0.07, 0.18),
            rain: mix(0.0, 0.6),
        },
        ..PhysicalSky::at_hour(hour)
    };
    // Localized rain drops and shelter checks live in `weatherview.rs`; keep
    // Engine's `SkyWeather::rain` for sky/fog darkening and wet surfaces/puddles,
    // without spawning a second falling-rain emitter around the camera.
    world.set_rain_particles(false);
    world.set_physical_sky(Some(if styled() {
        sky
    } else {
        PhysicalSky::at_hour(hour)
    }));
    crate::daylight::update(world, hour);
    if !styled() {
        return;
    }
    let _ = world.set_light_shafts(light_shafts(world.quality(), hour));
    let _ = world.set_color_grade(grade(hour));
    let b = bloom(world, hour);
    world.set_bloom(b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn the_sun_steps_but_keeps_time() {
        // Frames within one step share the sun (the shadow cache holds)...
        let a = 15.5;
        assert_eq!(sun_step(a), sun_step(a + SUN_STEP_HOURS * 0.3));
        // ...and the stepped hour never strays more than half a step.
        for i in 0..2400 {
            let h = i as f32 * 0.01;
            assert!((sun_step(h) - h).abs() <= SUN_STEP_HOURS * 0.5 + 1e-4);
        }
    }

    #[test]
    fn grades_are_valid_all_day() {
        for i in 0..96 {
            grade(i as f32 * 0.25).validate().unwrap();
        }
    }

    #[test]
    fn atmosphere_clouds_shafts_and_lens_validate() {
        atmosphere().validate().unwrap();
        under_land().validate().unwrap();
        assert!(clouds(Quality::Low).is_none());
        for q in [Quality::Medium, Quality::High, Quality::Ultra] {
            clouds(q).expect("clouds on Medium+").validate().unwrap();
        }
        assert_eq!(light_shafts(Quality::Low, 12.0), 0.0);
        assert!(light_shafts(Quality::High, 18.0) > light_shafts(Quality::High, 12.0));
        assert!(weathering().edge_wear() > 0.0 && weathering().cavity_dirt() > 0.0);
        let (lo, hi) = eye_adaptation().range_stops();
        assert!(lo < 0.0 && hi > 0.0);
        assert!(flight_motion_blur(Quality::Low, 40.0, true, false, false).is_none());
        assert!(flight_motion_blur(Quality::High, 40.0, false, true, false).is_none());
        assert!(flight_motion_blur(Quality::High, 40.0, false, false, true).is_none());
        assert!(flight_motion_blur(Quality::High, 5.0, false, false, false).is_none());
        assert!(flight_motion_blur(Quality::High, 20.0, false, false, false).is_some());
        assert!(flight_motion_blur(Quality::High, 0.0, true, false, false).is_some());
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn night_and_day() {
        assert_eq!(night(12.0), 0.0);
        assert_eq!(night(22.0), 1.0);
        assert_eq!(night(2.0), 1.0);
        assert!(night(18.5) > 0.0 && night(18.5) < 1.0);
        assert!(golden(18.0) > 0.9 && golden(12.0) == 0.0);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn better_quality_shadows_reach_farther() {
        let ends: Vec<f32> = Quality::ALL
            .iter()
            .map(|q| shadows(*q).cascade_end_m[2])
            .collect();
        assert!(ends.windows(2).all(|w| w[0] < w[1]));
        let far: Vec<f32> = Quality::ALL
            .iter()
            .map(|q| shadows(*q).far_reach())
            .collect();
        assert_eq!(far[0], 0.0, "Low keeps the far cascade off");
        assert!(far.windows(2).all(|w| w[0] < w[1]));
        assert!(Quality::ALL.iter().all(|q| lamp_shadows(*q) <= 8));
    }
}
