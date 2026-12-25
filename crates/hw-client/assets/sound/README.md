# Sounds

The town's sounds (`soundscape.rs`) and the fight's (`fightview.rs`), built into the game.
Decoded when first heard and forgotten after a minute of quiet.

## Made for HeroWorld

Made with OpenRouter on 2026-11-09 with `bytedance-seed/seed-audio-1-0` (Seed Audio renders a
sound, not speech, when the text starts with "The sound of"). Two to five takes each; a Gemini
model listened to every take blind and scored it against the prompt, and the best was kept.
Raw takes and scores: project files `heroworld/sounds/raw/` (the weather tower's: `weather.json`, picked by level and steadiness, not scored). To make one again use the same
model and prompt; the outputs differ from run to run.

Processing (`process.py`, kept beside the raw takes): silence trimmed, DC removed, mono Ogg
Vorbis (q 4), one-shots levelled to about -18 dBFS RMS with a short fade out, loops evened out
(2 s windows, at most +/-6 dB) and their tail crossfaded into their head so they loop without a
seam.

| File | Kind | Prompt |
| --- | --- | --- |
| `amb_villains.ogg` | loop | The sound of an eerie run-down industrial quarter, a low electrical hum, crackling sparks of a distant Tesla coil, clanking machinery and dripping pipes, continuous ambience |
| `amb_molehaven.ogg` | loop | The sound of a large echoing cave with distant rumbling machinery, slow water drips falling into puddles and a low hum, steady background ambience without voices |
| `v8_idle.ogg` | loop | The sound of an old big car engine idling at rest, a low rough rumbling purr, steady |
| `v8_cruise.ogg` | loop | The sound of a big 1950s American car driving steadily along a city street, smooth V8 engine rumble and tyre hiss, continuous |
| `hover_hum.ogg` | loop | The sound of a steady buzzing electric hum of a neon tube, constant (the neon-hum take, an octave down, low-passed, with a slow throb) |
| `siren.ogg` | loop | The sound of a 1950s ambulance mechanical siren wailing, a rising and falling motor wail, continuous |
| `power_hum.ogg` | loop | The sound of a steady buzzing electric hum of a neon tube, constant |
| `horn_1.ogg` | shot | The sound of a 1950s American car horn, two short bright brassy honks |
| `horn_long.ogg` | shot | The sound of a 1950s American car horn held down, one long brassy two-tone blare |
| `horn_2.ogg` | shot | The sound of a 1950s American car horn held down, one long brassy two-tone blare |
| `skid.ogg` | shot | The sound of car tyres screeching to a sudden stop on asphalt |
| `flyby.ogg` | shot | The sound of a retro science fiction flying car whooshing past overhead, a rising and falling jet hum |
| `clock_bell.ogg` | shot | The sound of a town hall clock tower bell striking three deep bronze strokes that ring out over a city |
| `pigeons.ogg` | shot | The sound of pigeons cooing softly on a city square, a few wing flaps |
| `dog_far.ogg` | shot | The sound of a dog barking twice in the distance in a quiet neighbourhood at night |
| `punch.ogg` | shot | The sound of a hard comic book punch landing, a meaty thwack with a deep thump |
| `bolt.ogg` | shot | The sound of a retro science fiction energy bolt fired from a hand, a crackling electric zap and whoosh |
| `ray.ogg` | shot | The sound of a toy laser ray gun firing, a quick wobbling electronic pew pew zap |
| `charge.ogg` | shot | The sound of an electric generator powering up, a whine rising quickly in pitch for two seconds |
| `whoosh.ogg` | shot | The sound of a stick swung fast through the air, a short sharp swish |
| `chime.ogg` | shot | The sound of a small glass wind chime tinkling once, light and sparkling |
| `boom.ogg` | shot | The sound of a powerful shockwave blast, a deep booming thud with rushing air |
| `bind.ogg` | shot | The sound of an energy binding snapping shut around someone, a crackling electric lock with a fizzing hum |
| `shield.ogg` | shot | The sound of a force shield switching on, a shimmering electric whoomp with a glassy ring |
| `fanfare.ogg` | shot | The sound of a short triumphant brass fanfare, bright trumpets, about two seconds |
| `tesla_buzz.ogg` | loop | The sound of a giant Tesla coil running continuously, a loud buzzing electric hum with rapid crackling sizzling sparks and snapping arcs, steady |
| `tesla_crack_1.ogg` | shot | The sound of a single huge electric arc discharge striking a lightning rod, a violent sharp crack and snap like close thunder with a fizzing sizzle tail |
| `tesla_crack_2.ogg` | shot | (the same prompt, another take) |
| `atom_hum.ogg` | loop | The sound of a huge power station turbine hall running steadily, a deep smooth electric hum with a low droning generator whine and a faint rhythmic machine throb, continuous |
| `atom_steam.ogg` | loop | The sound of a giant cooling tower venting steam continuously, a soft steady roaring rush of steam and falling water, broad and airy |
| `atom_vent_1.ogg` | shot | The sound of a high pressure steam relief valve blowing off, a sudden loud hissing blast of steam that roars for a few seconds and then dies away |
| `atom_vent_2.ogg` | shot | (the same prompt, another take) |
| `air_raid_siren.ogg` | loop | The sound of a 1950s civil defense air raid siren on a rooftop, a slow mechanical wail rising and falling over a city, continuous (city events; `bytedance-seed/seed-audio-1-5`, 2026-12-25, take 3 of 3: a `google/gemini-3.8-flash` blind listen scored it 10 of 10, take 1 wound down to silence; looped by `heroworld/sounds/process.py`) |
| `mothership_hum.ogg` | loop | The sound of a huge flying saucer hovering overhead, a deep throbbing electronic hum with a slow eerie theremin-like warble, continuous (city events; same model and day, take 1 of 3, blind listen 10 of 10) |
| `drill_grind.ogg` | loop | The sound of a giant steam-powered rock drill boring deep into the earth, a heavy grinding rumble of steel on stone, a big steam engine chuffing rhythmically and gears clanking, steady and continuous |
| `geyser_rumble.ogg` | shot | The sound of a deep underground earthquake rumble building up, low growling earth tremor rising in intensity with metal rattling and a hiss of pressure |
| `geyser_blast.ogg` | shot | The sound of a massive jet of steam bursting out of the ground with a whoosh and a thunderous roaring hiss, then slowly fading |
| `steam_whistle.ogg` | shot | The sound of a train whistle, two tone chord, loud and clear, toot toot |
| `tesla_zap.ogg` | shot | The sound of a short burst of electric sparks crackling, a quick high voltage zap and sizzle |
| `airship_drone.ogg` | loop | The sound of a large 1930s airship passing overhead, the deep steady drone of four big propeller engines, a low throbbing hum, continuous, no voices |
| `airship_horn.ogg` | shot | The sound of a giant airship's deep foghorn blast, one long low brass horn note echoing over an airfield |
| `mooring_clank.ogg` | shot | The sound of a heavy steel mooring latch locking shut, a deep metallic clank and a chain rattle |
| `winch.ogg` | loop | The sound of an electric cargo winch unspooling steel cable, a steady mechanical whirr with gear clicks, continuous |
| `rocket_roar.ogg` | loop | The sound of a huge rocket engine burning continuously, a deep thunderous rumbling roar with crackling fire, steady and constant |
| `rocket_ignite.ogg` | shot | The sound of a giant rocket engine igniting, a sharp whoosh and bang that swells into a thunderous roar |
| `rocket_klaxon.ogg` | shot | The sound of a 1950s launch site klaxon alarm horn over a loudspeaker, three loud ah-oo-gah blasts (the first two kept) |
| `rocket_beep.ogg` | shot | The sound of a single short clean electronic beep from a 1950s science fiction control console |
| `rocket_vent.ogg` | loop | The sound of cold gas venting from a rocket, a steady loud hiss of escaping vapour with soft pops, continuous |
| `rocket_touchdown.ogg` | shot | The sound of a heavy rocket landing on a concrete pad, quick: the engine cuts off with a short falling whoosh, at once a deep metallic thud and clank, then a short hiss |
| `wx_rain.ogg` | loop | The sound of steady heavy rain falling on a city street and rooftops, a constant even rushing patter with water splashing, continuous, no thunder |
| `wx_thunder_1.ogg` | shot | The sound of distant rolling thunder, a deep low rumble that grows and slowly fades away |
| `wx_thunder_2.ogg` | shot | (the same prompt, another take) |
| `wx_puff.ogg` | shot | The sound of a big steam cannon firing a puff of vapour upward, a deep pneumatic whoomp followed by a long rushing hiss |
| `wx_whirr.ogg` | loop | The sound of a large rotating weather machine on a tower, a steady whirring motor with soft clicking gears and a gentle wind, continuous |
| `wx_rainbow.ogg` | shot | The sound of a magical sparkling harp glissando rising upward with shimmering bells, bright and happy |
| `works_hum.ogg` | loop | The sound of a busy robot factory floor, continuous: rhythmic clanking conveyor rollers, distant hydraulic presses thumping, electric motors humming, occasional pneumatic puffs, a big industrial hall ambience |
| `works_weld.ogg` | loop | The sound of electric arc welding up close, continuous loud crackling and sizzling buzz with spattering sparks |
| `works_clank.ogg` | shot | The sound of a heavy steel assembly line conveyor stopping, a single deep metallic clunk and rattle of chains |
| `works_hiss.ogg` | shot | The sound of a pneumatic clamp releasing, a short sharp burst of compressed air hiss |
| `works_crane.ogg` | shot | The sound of an overhead electric crane hoist motor starting and running for two seconds, a rising whine with gear clatter |
| `works_boot.ogg` | shot | The sound of a 1950s toy robot powering up: rising electronic warble, three cheerful beeps and a click |
| `works_step.ogg` | shot | The sound of a single small metal robot foot stepping on a steel floor, a light clank with a servo whirr |
| `freeze.ogg` | shot | The sound of a blast of freezing cold spray from a chrome nozzle, icy hiss and crackling frost spreading fast, 1950s science fiction |
| `shatter.ogg` | shot | The sound of a large block of ice shattering into many pieces, crisp glassy crunch and tinkling shards falling |
| `teleport.ogg` | shot | The sound of a magical blink teleport, quick swirling whoosh with a bright chime and an airy pop |
| `bubble.ogg` | shot | The sound of a glowing force field sphere swelling up, warm resonant hum and a soft rising bloop |
| `hypno.ogg` | shot | The sound of a hypnotic theremin wobble, woozy swirling oscillating tone, 1950s science fiction mind control ray |
| `robot.ogg` | shot | The sound of a small friendly toy robot powering up, servo whirr, a few cheerful electronic beeps and boops |

Street acts (0.171), Lyria `google/lyria-3-clip-preview`, trimmed to 28 s, mono 32 kHz, loudness -18 LUFS,
faded at the ends so they loop. Raw takes: project files `heroworld/sounds/street/`.

| File | Use | Prompt |
| --- | --- | --- |
| `street_theremin.ogg` | loop | 30-second solo theremin street performance, a lone theremin playing a dreamy wavering 1950s science-fiction melody with wide vibrato and swooping glides, no accompaniment, instrumental, no vocals, steady to the end |
| `street_radio_swing.ogg` | loop | 30-second upbeat 1940s big band swing dance tune as heard from a small portable transistor radio: tinny, mid-range, a little crackle, brass section and swinging drums, lively lindy hop tempo, instrumental, no vocals, steady to the end |
| `street_club_muffled.ogg` | loop | 30-second hot 1950s jazz club band heard through a closed door from the street outside: muffled, bass-heavy, piano, upright bass, drums and saxophone, crowd murmur, instrumental, no vocals, steady to the end |

## From Scale

Taken from Scale's library (`public/sounds`, see Scale's `docs/SOUNDS.md`): made locally with
Stability AI's Stable Audio 3 Small-SFX, used under the Stability AI Community License. Only the
ones that fit a 1950s town (no modern horns or engines):

- `amb_city_day`
- `amb_city_night`
- `amb_park`
- `amb_crowd`
- `amb_interior`
- `amb_wind_flight`
- `amb_tunnel (Scale's amb_sewer)`
- `step_concrete_1-4`
- `step_grass_1-2`
- `bird_flutter`
- `terrace_clatter`
- `alarm_bell`
- `scream_crowd_1`
- `crowd_gasp`
- `door_open`, `door_shut` (doors, 0.146): Seed Audio `bytedance-seed/seed-audio-1-0`. Open: "The sound of a solid wooden front door opening: a brass latch clicks, then a short soft hinge creak, close up, indoors, no voices" (0-2.3 s). Shut: "The sound of a heavy wooden door swinging shut: a firm solid thud and the latch clicking into place, close up, no voices" (0.35-1.9 s). Mono, loudness -18 LUFS. Raw takes: project files `heroworld/sounds/doors/`.

## The sights (2026-11-26)

For wisps, springs, waystones and course gates (`exploreview.rs`). Same model, two takes
each; nobody listened to these before they went in: the louder take was kept. Raw takes:
project files `heroworld/sounds/raw/explore/`. Trimmed, mono, levelled to -20 LUFS.

| File | Kind | Prompt |
| --- | --- | --- |
| `sight_wisp.ogg` | shot | The sound of a tiny magical sparkle being collected, one short bright glassy twinkle of small bells with a soft shimmering tail, no voice (made again 2026-12-25 with `seed-audio-1-5`: the first take was a hiss) |
| `sight_spring.ogg` | shot | The sound of a magical healing spring, a warm shimmering glass-harmonica chord swelling and fading over gently bubbling water, dreamy and bright, no voice (first 5.5 s; made again 2026-12-25 with `seed-audio-1-5`: the first take was water only) |
| `sight_stones.ogg` | shot | The sound of ancient standing stones singing, a deep resonant humming choir-like drone of stone with slow glassy overtones swelling and fading over four seconds, no words |
| `sight_gate.ogg` | shot | The sound of flying fast through a ring of light, a quick airy whoosh with a bright electric ping, short, no voice |
| `fame_clap.ogg` | shot | The sound of four or five people on a street clapping their hands warmly for a few seconds, friendly applause, no voices (`seed-audio-1-5`, 2026-12-25) |
| `fame_cheer.ogg` | shot | The sound of a small group of people on a street cheering and clapping, happy whoops and hooray, lively applause, three seconds (`seed-audio-1-5`, 2026-12-25) |
| `paper_land.ogg` | shot | The sound of a folded newspaper slapped down flat on a wooden table, a crisp papery smack with a short rustle (the second slap of the take; `seed-audio-1-5`, 2026-12-25) |
