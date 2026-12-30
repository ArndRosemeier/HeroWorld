//! The benchmark's step of a frame of play.

use crate::*;

/// `HW_HEAP_AT` and `HW_BENCH`: the heap report at its times, and the hero going the benchmark's way, then the report.
pub(crate) fn bench_run(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    hero_input: &mut hw_net::InputState,
) -> EngineResult<()> {
    if let Some(k) = game.heap_times.iter().position(|&t| frame.time >= t) {
        let t = game.heap_times.remove(k);
        hw_client::heapwatch::report(&format!("at{t:.0}"));
    }
    // `HW_BENCH`: the hero goes the benchmark's way, then the report.
    if let Some(b) = game.bench.as_mut() {
        use hw_client::bench::{Route, Step};
        match b.step(frame.time, world) {
            Step::Wait => {}
            Step::Go { at, dir, height } => {
                let o = world.occlusion_stats();
                game.bench_occlusion.0 += 1;
                game.bench_occlusion.1 += u64::from(o.tested);
                game.bench_occlusion.2 += u64::from(o.hidden);
                let floor = game
                    .generated
                    .world
                    .ground(at)
                    .max(hw_gen::urban::world::WATER_LEVEL);
                session.teleport(DVec3::new(at.x, floor + height, at.y));
                world.reset_eye_adaptation();
                game.hero_cam.yaw = engine::flat::yaw_of(dir) as f32;
                game.hero_cam.pitch = if b.route == Route::Flight {
                    -22.0
                } else {
                    -12.0
                };
                game.hero_flies = b.route == Route::Flight;
                hero_input.fly = game.hero_flies;
            }
            Step::Done => {
                let gpu = world.gpu_info().map_or("unknown".into(), |g| {
                    format!("{} ({}, driver {})", game.name, g.backend, g.driver_info)
                });
                let facts = [
                    ("GPU", gpu),
                    (
                        "picture",
                        format!(
                            "{}x{}, quality {} at the end (setting {}), smooth {}, vsync {}",
                            frame.width,
                            frame.height,
                            world.quality().name(),
                            game.profile.quality,
                            game.profile.smooth,
                            game.profile.vsync
                        ),
                    ),
                    (
                        "world",
                        format!("seed {}, {} people", game.world_seed, game.world_people),
                    ),
                    (
                        "meshes in RAM",
                        format!(
                            "{:.0} MB, ground {:.0} MB ({} released after upload, {:?})",
                            world.cpu_mesh_bytes() as f64 / 1048576.0,
                            world.ground_mesh_bytes() as f64 / 1048576.0,
                            world.cpu_mesh_counts().0,
                            world.cpu_meshes()
                        ),
                    ),
                    (
                        "render scale",
                        format!("{:.0}%", world.render_scale() * 100.0),
                    ),
                    (
                        "occlusion",
                        if world.occlusion_culling() {
                            let (n, tested, hidden) = game.bench_occlusion;
                            let n = n.max(1);
                            format!(
                                "{:?}: {} meshes tested a frame, {} hidden ({:.0}%)",
                                world.occlusion_mode(),
                                tested / n,
                                hidden / n,
                                100.0 * hidden as f64 / tested.max(1) as f64
                            )
                        } else {
                            "off".into()
                        },
                    ),
                    (
                        "timings",
                        if hw_core::switch::set("ENGINE_GPU_PROFILE_EVERY") {
                            "Engine's GPU timings on: frames are slower than in play".into()
                        } else {
                            "plain".into()
                        },
                    ),
                ];
                let stats = hw_client::hitch::take_stats().unwrap_or_default();
                let report = b.report(&stats, &facts);
                print!("{report}");
                if let Some(path) = b.write(&report) {
                    println!("benchmark report: {}", path.display());
                }
                game.bench = None;
                world.request_exit();
            }
        }
    }
    Ok(())
}
