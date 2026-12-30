# What's new in HeroWorld

Newest first. Every build pushed to `main` adds 0.001 to the version (in
`VERSION`) and a few lines here, in plain words for players.

## 0.391 (2026-12-30)

- The chat window, the team frame and the debug menu keep the size you gave them. They used to come back a little larger with every start of the game.

## 0.390 (2026-12-30)

- Nothing new to see: the game's main program was tidied up inside, so that it is easier to work on. Play is unchanged.

## 0.389 (2026-12-30)

- The house fire is gone from the game's code. It was parked and never came up in play; car crashes, collapses and the other calls are as before.

## 0.388 (2026-12-30)

- A Herobot you wake joins promptly on a busy computer too. Its thread used to give way to everything else, so on a loaded machine it could take a minute to join, or never make it.

## 0.387 (2026-12-30)

- Very big fights cost the game a quarter less again: a thousand villains round a hero take 8 ms of a step instead of 10.6. Someone beside a tower used to be tested against every wall and desk on every storey of it; now each big building knows where its walls lie, and only those at hand are looked at. Nothing behaves differently.

## 0.386 (2026-12-30)

- Under the hood: the game's start-up switches (`HW_VIEW=street` and the like, 185 of them) are read in one place with one meaning. A mistyped switch no longer does nothing in silence: the start names it and the one probably meant, and a switch that wants a number stops the game when it gets something else. Normal play does not change.

## 0.385 (2026-12-30)

- Under the hood: the daily tests that hold the server to a time on the clock now run in the same optimised build players get, alone and one after another. Their limits are unchanged. Nothing in the game changes.

## 0.384 (2026-12-30)

- Big fights cost the game less: with 300 villains round a hero, working out one step of the world takes about a third less time (they asked for the height of the ground and for nearby ways underground several times per step, and the road's height went through every piece of road nearby). Cars held up by trouble are found faster too. Nothing behaves differently.

## 0.383 (2026-12-30)

- Under the hood: a note to the engine on what the game needs to play its music without holding a whole piece in memory. Nothing changes in play.

## 0.382 (2026-12-30)

- The game needs far less memory: about 1.4 GB less in a small town, and more in a big one. The animals, the robots' parts, the people and the house walls each kept their pictures unpacked in memory, many of them several times over; now each picture is kept once and packed. Nothing looks different.

## 0.381 (2026-12-30)

- Under the hood: the game can now say what holds its memory. A special build (`--features heapwatch`) writes who holds how much to `logs/heap-*.txt`, and the bench report names what grew from lap to lap. The long server run now also fails when the server's memory keeps growing. Nothing changes in play.

## 0.380 (2026-12-30)

- Under the hood: a daily test that lands a hero on the tallest tower now expects what the game does, standing on the tower's solid crown. Nothing changes in play.

## 0.379 (2026-12-30)

- The game's own work each frame in town is about a third less: the far skyline went through some 28,000 empty map squares every frame to find the few with houses on them, and now looks only at the town's own.

## 0.378 (2026-12-30)

- Under the hood: 22 functions that existed twice (taxi and police flight legs, riders' seats, the corner tower that is drawn and the one that is solid, landmark points, boxes, fonts and more) have one home now, and the check refuses a new copied function. Nothing in the game changes.

## 0.377 (2026-12-30)

- Under the hood: working out which grid cell a point lies in is written once now (44 places did it by hand); the build refuses a new copy. Towns and the world are unchanged.

## 0.376 (2026-12-30)

- Under the hood: the size of each network message now comes from the code that writes it, not from a second list kept by hand (one entry in that list was a byte off). Nothing changes in play.

## 0.375 (2026-12-30)

- Tidying inside: which way things face is worked out in one place now (about 160 copies of the same sums are gone).

## 0.374 (2026-12-30)

- Tidying inside: every helper thread is now started one of two ways, so loading and building can never take a processor core from the picture by oversight.

## 0.373 (2026-12-30)

- The town around you is worked out about two to three times faster as you travel, and the tunnels under it about twice as fast, so fast flight outruns the detail less often. The world itself is unchanged.
- Fewer stutters in the game's own clock: the tunnels under the streets are prepared ahead of you instead of at the moment someone first steps near them, and a pirate raid or saucer no longer stalls the game while it looks for a place to moor.

## 0.372 (2026-12-30)

- Tidying inside: the small random numbers behind sparks, sounds and decoration come from one place now. A few decorative details (which rat scurries where, which lamp in a tunnel is dim) are dealt differently than before.

## 0.371 (2026-12-30)

- More housekeeping under the hood: an old way of finding the MetaHuman files and a few more unused pieces of code are gone. Nothing changes in the game.

## 0.370 (2026-12-30)

- Nothing new to see: tidying inside. The curves that make things start and stop smoothly now come from one place instead of 55 copies.

## 0.369 (2026-12-30)

- Housekeeping under the hood: about 230 lines of code nothing used any more are gone. Nothing changes in the game.

## 0.368 (2026-12-25)

- Quitting on a very busy PC no longer risks losing the last moments of your hero: saving now gets its turn at once.

## 0.367 (2026-12-25)

- At dusk and at night the whole street no longer turns green when the beam of one of the Doctor's patrol drones or searchlights passes over you.
- The colossus and the robot works come in one model at a time, for a steadier picture.

## 0.366 (2026-12-25)

- Smoother when a colossus arrives, when you fly up to the robot works, and when you come near a big hall: their models appear over a few frames instead of all in one.

## 0.365 (2026-12-25)

- Flying across town no longer stops for a third of a second when the traffic around you moves along with you.
- The first blow against a building no longer makes the game stutter.
- Flying into the dystopian quarter is smoother: the Tesla tower and the robot works are built in the background.

## 0.364 (2026-12-25)

- Ray Burst can be seen at last: a spray of green ray streaks from your hand. The version before drew next to nothing, and used up so many effects at once that others fired in the same moment did not show.

## 0.363 (2026-12-25)

- The moment a city event begins no longer makes the world hitch: where the saucers and pirate airships will hang is now worked out in the background.

## 0.362 (2026-12-25)

- The world no longer stutters for moments in a big fight or during a city event. Two things held the game's server up, by up to four tenths of a second at a time with the colossus in town: a power waiting for its target, and villains looking for their way round walls. Both now cost a fraction of what they did.

## 0.361 (2026-12-25)

- Level 20 takes about ten hours again. It had crept down to about six and a half, because a hero with many powers clears a street corner three times as fast as a new one. From level 6 on, each villain you beat in a fight pays a little less karma per level (7 at level 5, 5 at level 12, 3 at level 20). The first five levels are as quick as before, and the bonuses for cases, city events, rescues and your nemesis are untouched.
- Strikes from the sky (Orbital Ray and its kin) are a little wider, 6 m instead of 5.5, so they catch a gang whose shooters stand behind its brawlers.

## 0.360 (2026-12-25)

- Water towers stand in town now: a cream and turquoise tank on four steel legs with a ladder, a railed walk and a red beacon on top, beside the works or on open ground.
- A strong hero (level 5 and up) can knock one over. It comes down on whoever stands under it, hits much harder than a lamp post over the whole width of its tank, and the tank bursts in a splash. It never falls into the house beside it, and nobody can lift one.
- Heroes hold what they lift properly: both arms up, the car or lamp post resting on the hands instead of floating above them. A tree is held upright by its trunk.
- Towns you know change a little, because the towers needed room.

## 0.359 (2026-12-25)

- Power combos. In a team, your element clings to every villain you hit, and a hero of another element sets it off: fire on frost is a Steam Burst, frost on energy a Flash Freeze, lightning on necrotic heals you both. Fifteen pairs, fifteen reactions. The sign over a villain's head shows what clings, ringed in gold when your blow will set it off.
- Alone you surge: land three different powers in a row and the third carries your element at full strength (fire blazes, frost freezes solid, lightning arcs to three more). Two diamonds by the power tray show how far your chain is.
- Herobots now wake with an element nobody in the team has, finish what you set up and set up what you can finish.
- The powers window (B) lists your combos under "Combos".
- The capstone blasts that clear a street in one go (Atomic Nova, Earthshaker, Eclipse, Singularity, Void Rift, Reign of Fear) now take 57 to 80 seconds to recharge instead of 45: an event, not every fight's opening move.
- A little stronger: the health toggles (Aether Vitality, Iron Constitution, Steady Heart) give 2.5% health a second, Stasis Cage holds 5 seconds, and the robot sidekicks hit a bit harder.

## 0.358 (2026-12-25)

- Clothes on the lifelike heroes sit in the right order and stay there: sleeves no longer poke through long gloves, tights through boots or trunks through trousers, and loose skirts, shorts and coats swing.

## 0.357 (2026-12-25)

- People in the street no longer walk through a hero or stand inside one: walkers step round, and fans stop at arm's length.

## 0.356 (2026-12-25)

- Cone powers no longer all look like frost. Ray Burst is a fan of green rays that end in sparks, Soul Siphon a dark mist with lights streaming back into your hand, and only Cryo Ray and Frost Sigil spray frost. Each has a sound of its own, and only frost says "Frozen!".

## 0.355 (2026-12-25)

- Destruction is a toy now. Lifting powers (Mighty Heave, Tractor Beam, Telekinesis, Car Slam) tear real things off the street: the lamp post, the bench, the phone booth, the tree, the parked car next to you. It is gone from where it stood, and you carry the real thing overhead.
- How much you can lift grows with your level: bins, benches and lamp posts from the start, a parked car at level 2, a tree at 3, a bronze statue at 8.
- What you throw crashes where it lands. A car thrown at a house goes through the wall, a bin bounces off it. Everyone near the crash is hit, not only your target.
- Knock a villain hard into a wall and the wall hurts them. If your punch is strong enough for that wall, they go through it.
- A lamp post or tree you topple hurts the villains it falls on.
- Power needs care: the town sends the bill. A little while after you stop breaking things, you see what it cost. The first 2 000 credits are free, after that it costs karma. It only ever takes karma you have not spent, never your level or your powers; if you have none, it comes off what you earn next. A gang's own hideout costs nothing, so wreck that as you like.
- What your big powers wreck (Fissure, Earthshaker and the like) is on your bill too.

## 0.354 (2026-12-25)

- Quit really is at once now: the game ends as soon as your hero is saved and the other players are told, instead of spending seven or eight seconds clearing the town away first.

## 0.353 (2026-12-25)

- For screenshots only: `HW_TROPHIES` with `HW_PLINTH` shows that plinth's name plate in the hero's base. Nothing changes in play.

## 0.352 (2026-12-25)

- People waiting for the walk light no longer all stand on one spot, one inside the other: each takes a place beside or behind the others. The same where many walks end at one corner.

## 0.351 (2026-12-25)

- Your hero has a base. Near Hero Hall stands a round trophy room of glass under a white tulip roof with a gold star on top, on a plaza of its own. The map and the flying taxis know it as "Your base".
- Inside are 16 plinths under glass bells, and what you do fills them: a medal for rescues, something taken from every gang whose case you close (the Syndicate's strongbox, a sky pirate's ship's wheel, a Zorrak ray gun and more), a model of the mothership or the pirate flagship when you save the city from them, the colossus's eye, the borer's drill point, the Doctor's thinking helmet, the key to the city.
- Four plinths are kept for your nemesis. Each time you beat them you keep one of their gadgets: their pirate radio, their storm projector, their leap boots, and at the end their mask and hat, with their name on the plate.
- Trophies you win again stand on bronze, then silver (3 times), then gold (10 times).
- Walk up to a plinth to read its plate. An empty bell tells you what it is waiting for.
- The trophies are saved with your hero. A hero you already play finds the trophies their closed cases, their fame and their feud have earned so far.
- Existing towns change a little (the base needs its plaza), so a world seed gives a slightly different town than before.

## 0.350 (2026-12-25)

- The Windows download can now pick up the finished lifelike heroes (faces, hair, beards and 45 garments each) as soon as its key is set.

## 0.349 (2026-12-25)

- Where two tunnels of the Tube meet, the seam between them is a clean line: no more little teeth sticking out of the wall.
- The crates heroes pick up and throw are proper wooden crates now: boards, a nailed frame and a brace, instead of a plain orange box.
- People who stop to wave at a famous hero no longer stand inside one another.

## 0.348 (2026-12-25)

- Nothing to see: tidying under the bonnet (code that existed several times now exists once).

## 0.347 (2026-12-25)

- Behind the scenes: the nightly download says exactly what is missing when it is built without the MetaHuman heroes, and is published either way.

## 0.346 (2026-12-25)

- Your nemesis is a real fight now. Measured with heroes as players build them, the first version fell in a few seconds. They now have more than twice the health, hit a little harder and always bring two helpers (the Velvet Syndicate's, whose helpers shoot, brings one).
- Each meeting is harder than the one before, and the last stand is the hardest: a hero alone wins most first meetings and about half of the last stands. A Herobot or two at your side helps a lot.

## 0.345 (2026-12-25)

- Roads no longer flicker where a side street runs in under an avenue on a slope, or where a stop line meets bare asphalt far from the town's middle.
- Under the bonnet: where roads overlap, only the top one is drawn now.

## 0.344 (2026-12-25)

- City events: the raiders now fly in while the siren wails. Pirate airships sail in over the roofs and sink to their shops, raid saucers drop out of the sky; nothing simply appears any more.
- The town's siren keeps wailing for as long as the alarm lasts (it used to wind down too early).

## 0.343 (2026-12-25)

- Heroes get a nemesis. Once the town knows your name (local hero, level 6), one of the villains you beat takes it personally: a masked rival with a name, a cape and a colour of their own, risen from the Chrome Jackets, the Velvet Syndicate, the Doctor's lab or the sky pirates.
- They break into your wrist radio to taunt you, and they pick their moment: they like to come round a corner with a crew while you are busy in another fight. They stay away from Hero Hall, and they do not follow you indoors or into the air.
- Beat them and the Sky Patrol takes them away. A minute later they have escaped, and next time they are tougher, bring more help and know a new trick. The fourth meeting is their last stand: win it and they are locked away for good, with a big reward and an augment.
- If they beat you, they gloat and leave. You lose nothing but the fight.
- The Daily Comet follows the feud: the oath, the arrest, the jailbreak and the end.
- Unknown heroes are left alone, as before. Debug menu: "Your nemesis" calls one at once.

## 0.342 (2026-12-25)

- City events: now and then the whole town is in trouble at once. The siren wails, bright star shells climb over the place so you can see it from anywhere, and the wrist radio, compass and map show it in red. Fly there.
- Four of them: a Zorrak mothership hangs over the city while its saucers beam people up; a sky pirate fleet raids several shops at once; the colossus marches in with an escort; the Doctor's borer drills up through the street.
- Win every part of an event and everyone who helped gets a big karma bonus from the grateful city. Events are rare (the first after 8 minutes, then 15 to 20 minutes apart) and wait until your team is level 2 or 3.
- The colossus no longer turns up as an ordinary call: it comes as its own city event.
- When the borer cuts the mole folk's tunnels they climb up, upset. Talk them down and they walk back to their hole and climb home.

## 0.341 (2026-12-25)

- You can see the loot in a heist's getaway car: every sack the bagmen bring drops onto the pile on its rear bench, and the pile flies off with the car.

## 0.340 (2026-12-25)

- No street lamp, bin or tree stands on the stairs up to a street door any more, and the foot of every flight is free.
- Cafés are back on the narrow streets: where the pavement is too tight for the round tables under parasols, a cafe puts small bistro tables at the wall, two chairs, a flower and the menu.
- The grass no longer stops short of a road's end: the bare patch past a dead end is gone.
- Ceilings in the big halls and lobbies are plaster like the walls, not flat paint.
- Fame has sounds: admirers clap, a legend's pavement cheers, and a front page of The Daily Comet whooshes in and lands with a slap.
- Wisps chime like little bells when you gather them (they hissed), and an Aether spring sings over its bubbling water.

## 0.339 (2026-12-25)

- The launcher gets new versions again. It had been stuck on 0.335 since the 9th, so this update brings you everything below at once.

## 0.338 (2026-12-24)

- Much faster: the game runs on the newest Engine (0.508) and Actors. On our test PC the street went from 59 to 89 frames a second and a flight over town from 51 to 69.
- Waves roll in and break on the open beaches, and the woods go on to the horizon.
- House cats live in the streets: they nap on benches, hunt at dusk, come over if you stand still and dart off if you rush them. Real rats scurry through the utility tunnels.
- Bridges have parapets with teal railings and stand on piers. You can no longer walk or drive off their sides.
- Main roads are painted: centre lines, zebra crossings and stop lines at the junctions. Street lamps go off by day.
- Powers that work on the ground draw a glowing seal there that follows slopes and kerbs.
- Underground it is no longer pitch black: tube stations, tunnels, caves, the ruins and the lab are lit from the moment you arrive. Tube tunnels are smooth and meet in clean edges, and floors no longer flicker.
- Lawns and meadows are brighter, and the country near you has the same green as the land far away, without pale lines across it.

## 0.337 (2026-12-15)

- The game now runs on the newest Engine (0.344, 110 releases on) and Actors: frames are cheaper across the board (shadows, grass, characters, culling and lighting were all reworked for speed with the same picture), video memory is given back when you leave a part of town and textures step down by themselves when the graphics card runs short, hair is fuller with soft wisps at the edges, doorways no longer go black as you walk up to them, and lamp-lit rooms stop shimmering.
- Storms over the weather tower have real lightning: the cloud lights up from inside, the streets under it flash, and every other strike forks a bolt down to the roofs.
- Molehaven has living lights: glow-jellies drift under the roof of the great hall, each carrying its own soft light, and drifts of blue glow-worms hang on the rock above them.
- Flames, smoke, frost vapour and dark mist from powers keep their fine curls as a burst swells, instead of stretching.
- Closing the window (its close button or Alt+F4) now saves your hero first, the same as Quit. Ctrl+Enter switches between window and full screen too, like Alt+Enter.

## 0.336 (2026-12-09)

- Upgraded heroes with MetaHuman presets: realistic faces, living eyes, live face-sculpt sliders in the Hero Creator, classic hairstyles, eyebrows, beards and mustaches, plus full support for your superhero suits, capes, masks, belts, glowing eyes and chest emblems — shared across co-op and falling back cleanly when optional character packs are not installed.
- Cleaner hero costumes up close: hair now renders full and solid against bright skies, layered tights, boots and collars stay free of skin poke-through, and chest emblems sit cleanly over every suit.
- Encrypted licensed-asset bundles (`.hwpk`) now stream character packs straight into memory via the launcher without unpacking loose files to disk.

## 0.335 (2026-12-08)

- Deeper skies and shadows across the city: sunlight now casts shadows up to 1.5 km out, with a physical sky, volumetric clouds that cast moving shadows over the streets, golden-hour light shafts, weathered stonework and eyes that adjust between bright streets and dark interiors.
- Faster, smoother flight and world feel: high-speed flight blurs the rush of air, the title screen focuses softly on the hero, dystopia districts hang under heavy smog, and lush grass now streams smoothly across parks and the countryside.
- Wilder streets and sharper fights: birds wheel overhead and moths flutter round streetlamps at night; heroes cast powers on the move with upper-body animations, enemies flinch when struck, and beams, blasts and aura effects have volumetric glow and body wraps.
- Smoother start-up and menus: the loading screen flows cleanly into the world, Escape closes screens more reliably, and robot models load in the background without hitching the frame.

## 0.334 (2026-11-26)

- Reasons to explore. The world now hides things worth going out for, the same for everyone on the same world:
- Wisps: small lights over roofs, on top of landmarks, on cliffs and bluffs out in the country and in grottos deep down. Touch one to gather it for karma. Every tenth brings a rare augment, the very last a relic.
- Aether springs: glowing pools on pale stone terraces with crystals, a few kilometres out. The first dip gives a lot of karma and an augment (the far springs give relics), and the water always fills your health and energy.
- Waystone rings: old standing stones with glowing signs. Step on the altar and they sing: for five minutes your maps show the nearest things you have not found yet.
- Flight races and rooftop runs: fly through the gold ring (or run through the gold hoop on a roof, no flying) to start, follow the bright gates to the chequered one. Bronze, silver and gold times pay karma the first time, gold an augment, and your best time is kept.
- The town map (M) shows the course starts with your medals, the springs and rings you have found, and a tally of everything bottom right. It zooms out far enough to see them all.
## 0.333 (2026-11-26)

- Fame you can see. A new hero is a nobody, but from level 3 the street starts to talk: people who walk past stop, turn to you and wave. From level 6 they clap and know your name, from level 10 they cheer, and a living legend (level 15) turns the whole pavement round. It only happens while the townsfolk think well of you.
- Fans in your colours. Once you are a local hero, some of the townsfolk, children among them, go about in a top in your costume's colour, a little cape and your emblem. Change your costume and they follow.
- Autographs. The town's favourites are asked to sign a little book (a pencil mark floats over whoever holds one out). Stand still beside them for a moment and your hero signs it.
- The Daily Comet. What you do makes the front page: a hold-up foiled, a fire put out, a case closed, a chapter of the Doctor's story, every step up in fame. The page spins onto the screen, and newsboys cry the headline. Until the town knows you it writes of "a masked stranger".
- Press cuttings (key I): your fame in stars, when the next step comes, and the last 24 front pages about you. They are kept with your hero.

## 0.332 (2026-11-26)

- The police computer has four new kinds of case besides gang hideouts. Each has its own symbol on Crime-o-Vision.
- Heist in progress: a gang is cleaning out a shop and loading a flying getaway car, sack by sack. Stop the bagmen, beat the gang or wreck the car at the kerb before the eighth sack is aboard. It does not wait for you: a clock runs from the moment you take it.
- Getaway by air: once loaded, the car takes off and flies low along the streets. Chase it and bring it down. Every good hit makes it sputter, sink and smoke. Its crew climbs out of the wreck to fight. After three and a half minutes in the air it is gone.
- Hostages on a roof: beat the guards and untie the people. A Sky Patrol cruiser lands on the roof, they climb in and it flies them off.
- Tail the courier: follow a gang's courier to the hideout without being seen. He stops and looks about now and then. Stay well back, or up on the roofs where nobody looks. If he sees you he runs: catch him, or the case is lost. If he gets there unseen, nobody is watching the hideout's door.
- The radio and the visor show a gauge for these cases: sacks aboard, how suspicious the courier is, and the time left. Their mark follows the car or the courier.
- A case can now be lost. The streets near it are rough for a while afterwards.

## 0.331 (2026-11-15)

- Doors that stood far above the pavement can be reached now. Every street door that is higher than a kerb gets a stone landing and a flight of stairs along the front of the building, down to the ground, with a railing. A very tall drop turns back on a platform and comes down in a second flight beside the first. The stairs are solid and you walk them like any others.

## 0.330 (2026-11-15)

- You can zoom the minimap. While you arrange the screen (menu button, "Arrange the screen"), a magnifier slider at the top sets how much ground the minimap shows, from half to four times as close. It is saved with your layout, and the red arrow puts it back.

## 0.329 (2026-11-15)

- Quitting the game now ends it for good at once, so the start.bat window no longer sits there busy afterwards.

## 0.328 (2026-11-15)

- People ride the real lifts: upstairs, someone steps out of a car when its doors open, and later steps back in when it returns and is carried off. You can see them standing in the car as it rises. Curved stairs (spirals, horseshoes) are climbed too, not only straight flights.

## 0.327 (2026-11-15)

- Even more people do something. Those waiting at bus stops read, make calls, take a drink or chat. Police officers, onlookers and rescued people make a call, have a coffee or talk. Gang members killing time no longer just stand.
- Upstairs, people come in by climbing the real stair, and go back down it when they leave.

## 0.326 (2026-11-15)

- Nobody just stands around any more. Indoors, people sit at desks and type, write or read, cook, serve at counters, browse shelves, chat in pairs, sip a drink, tinker at benches, admire exhibits and dance in clubs. They walk in through the door, stroll between spots in the room and leave again.
- Each person changes what they do every minute or so; only a short pause is left standing. Waiters in the street, the tube and Molehaven keep busy the same way.

## 0.325 (2026-11-14)

- Missions you have taken now stand out on the patrol visor: a big teal marker with a case-folder icon, pulsing rings, the case number, the distance (and "up" or "down" when it is on another floor) and what to do next. When it is out of sight a large teal arrow with the folder sits at the edge of the visor, so you always know which way to go. Taking a new mission switches the visor on.

## 0.324 (2026-11-15)

- Twenty hero slots, like an online game. "Heroes" on the title shows them as cards: pick one to play, click a plus to make a new hero, use the bin (it asks first) to delete one. Your hero is saved all the time, by itself, so there is no save button and Ctrl-C or a crash cannot cost you progress. Your old hero is in slot 1.
- Quitting from the menu saves your hero first and can no longer leave the game hanging in the terminal.

## 0.323 (2026-11-14)

- Tall halls are no longer washed out on the upper floors: every level has its own light at a normal height instead of one huge lamp under the roof that burnt out the galleries beside it.

## 0.322 (2026-11-14)

- The city has a harbour: a long stone mole out into the sea with granite quays, warehouses, three big portal cranes, a harbour master's tower with a flying-saucer cab, and a breakwater with a flashing red light at its head.
- Ships: a streamlined freighter unloads under the cranes, then backs out with its tug, turns and sails out to sea in a wide loop and comes home again. An ocean liner lies at the passenger quay with covered gangways, motor launches ride at the pontoons, and coasters pass far out on the horizon.
- Everything in the harbour is solid: walk the quays, climb onto the liner's decks, bump into the freighter as it sails by. The warehouses can be smashed like any building.
- The freighter sounds its horn when it casts off and when it comes home, and the quays are lit at night.

## 0.321 (2026-11-14)

- The country is in colour: trees in pink, violet, flame, gold and teal blossom stand among new acacias, baobabs, willows and junipers, each where it fits (valley floor, tablelands, river banks).
- Flowering bushes grow in drifts, wildflower fields colour the grass, and the cliffs of the tablelands show red, ochre and cream bands.
- Rocks lie under the cliffs and on the tables, from boulders to blocks as big as a house.
- The world of every seed is new again.

## 0.320 (2026-11-14)

- New karma slider in the "Your city" window, set when you start a game: from x0.1 (slow) to x10 (fast), normally x1. Everything you earn is multiplied by it: fights, crimes stopped, rescues, missions, and augments traded in.
- Playing together, the host's setting counts for everyone.

## 0.319 (2026-11-14)

- Molehaven and the tunnels no longer fill with water: water now stands only where the ground really lies under it (sea, rivers, lakes), not in every stair well below sea level.
- The Deeps are closed again: at the foot of a deep stair the rock could be missing, with the city showing from below. The rock now always reaches as deep as the caves do, on every world.

## 0.318 (2026-11-14)

- The city now stands in mesa country: tablelands rise around it in stacked tiers, flat tops one above the other with sheer cliffs between, up to 800 m high.
- Rivers run through the tablelands in canyons.
- The city always lies at a real river mouth by the open sea, never by a lagoon or on an islet, and low country far away no longer sinks under the sea.
- The world of every seed is new again: old places have moved.

## 0.317 (2026-11-14)

- Rivers now climb into the country: beyond the town a river rises pool by pool, and the water really runs over the falls between them. Gentle land gives long pools and small falls, steep land a cascade in a gorge.
- Here and there a pool widens into a lake, and every river that climbs has a spring at its head.
- Lakes and rivers up in the hills show from far away, not only close by.

## 0.316 (2026-11-14)

- Fixed: the city river showed as patches of water over a dry bed from close up. It is whole again.
- The country beyond the town is no longer bare: woods where the climate grows them (pines where it is cold), grass on the wet ground, grey scree on the heights and snow above the snow line.
- Rugged highlands rise inland, and you can see them: the view now reaches 64 km on a clear day.

## 0.315 (2026-11-14)

- Behind the scenes: a test of running speed now matches the sprint every hero has from the start. Nothing changes in play.

## 0.314 (2026-11-14)

- Heroes no longer get stuck against the side of a tunnel (or a river bank): pressing into a wall at a slant now slides you along it instead of stopping you dead.

## 0.313 (2026-11-14)

- Rats scurry along the walls of the utility tunnels: short runs, a pause to sniff, and back again. Look for their red eyes in the dark.

## 0.312 (2026-11-14)

- The rooms off the utility tunnels now have people in them: workers in the pump halls and workers' rooms, and smugglers guarding their dens. Some walk a short round.
- Glowing fungus grows along the tunnel walls, and the tunnel lamps differ: warm, orange, a few red emergency lamps, some weak and dim.

## 0.311 (2026-11-14)

- A wibbet no longer climbs a lamp post, tree or hydrant that has been knocked down: it drops to the pavement.
- There are fewer wibbets about: about a third of the troops there were.

## 0.310 (2026-11-14)

- When a building collapses or its floors break, the furniture on those floors no longer hangs in mid-air: it falls with the floor, tumbles into the rubble, and comes back with the building when it repairs itself.

## 0.309 (2026-11-14)

- No more getting stuck on the underground stairs, Molehaven's included: the stair rails are now too high to climb, so running down a stair no longer lifts your hero up onto the balustrade and out into the rock beside the shaft. The street rail round each stair hole is higher too.
- Steps are a little taller, so there is a full 2.4 m of head room under the next turn of the stair instead of about 1.9 m.
- Trees out in the country no longer grow on the steps of a stair.

## 0.308 (2026-11-14)

- The team frame is a real pane now: drag it anywhere, resize it by its edge, and it keeps its place. Its bars show each hero's actual hit points (with a percentage) and fit inside the pane.

## 0.307 (2026-11-14)

- The city's shore is now the planet's real coast: bays, headlands and islets instead of a straight line, and the city's hills are the planet's hills, so town and country join without a seam.
- The river no longer stops at the edge of town. It carries on upstream through its own valley, narrowing to a brook at its head in the hills.

## 0.306 (2026-11-14)

- Your city now stands on the planet. It is found at a real river mouth on a temperate coast, with a mountain range in sight, and the land around the city is the planet's own: hills, valleys and coast carry on to the horizon, curving away with the round world. The city's sea lies the way the real coast does. Worlds from older builds look different.

## 0.305 (2026-11-14)

- The planet got wilder, behind the scenes: much taller mountain ranges, stepped mesas with sheer cliffs, deep canyons, and Aether running through the land in glowing lines. Sixteen one-of-a-kind wonders (a floating mountain, a sky-high waterfall, a glass desert and more) are placed far apart. Floating rock and caves are defined too. You will meet them in a coming build.

## 0.304 (2026-11-14)

- The planet has a shape now, behind the scenes: continents and island chains, mountain ranges, climate, rain, rivers, lakes and the kinds of land they make (forest, desert, tundra and more). You will walk on it in a coming build; nothing changes in the game yet.

## 0.303 (2026-11-14)

- Heroes can swap augments at a table. Stand next to a teammate, open the powers window (B) and press "Swap with ..." under your bag. Drag augments from your bag onto the table; both of you see both sides.
- Click one of your own to take it back, or one of the other hero's to say "not this one". Nothing changes hands until you both press Swap on the same table.
- Herobots no longer offer augments on their own. Ask one for a swap and it lays out everything it could not use; take what you like. They keep their finds until the bag is full.
- Players need the same version to play together.

## 0.302 (2026-11-14)

- Wibbets leap. Between two perches that are near each other (a lamp post and the next tree, a bench and its post) they crouch, spring across in an arc and land on the other one, instead of climbing down and running over.

## 0.301 (2026-11-14)

- An augment a villain drops now goes to one hero of the team, picked at random with the same chance for everyone. Heroes who heal or shield get as many as those who deal the damage.
- Herobots offer you every augment they cannot use themselves. Take it or say no thanks; what nobody takes they trade in.

## 0.300 (2026-11-14)

- Pick a teammate as your friendly target: click them in the world, click their name in the new team frame on the left (names and health bars), or press F1 to F4. Heals, shields and revives then reach them from up to 40 metres away. Tab still picks only villains. Herobots heal whoever is hurt.
- Give augments to your teammates: open the bag, choose an augment and "Give to a teammate". They get a prompt to take it or turn it down; it only changes bags when they take it.

## 0.299 (2026-11-14)

- Herobots stay close to the people: they keep within about 6 to 10 metres, only go after villains and trouble near the player they follow, and come straight back if they stray more than 35 metres.

## 0.298 (2026-11-14)

- The stairs down to the underground are much roomier: the shaft is wider, the pillar slimmer and the steps deeper, so your hero walks them up and down without scraping the walls. The camera no longer gets stuck inside the hero in a tight stairwell: the hero simply is not drawn when the view has to sit in the head.

## 0.297 (2026-11-14)

- The menu button moved down under the police computer's icon: it sat behind it and could not be clicked.

## 0.296 (2026-11-14)

- Raised doorways can be entered: walking into a ledge up to about a metre high (a door whose sill stands above the street, a plinth, a low wall) now makes your hero climb it with a quick scramble, so you no longer need a jump. Taller ledges are still walls, and the super jump is unchanged.

## 0.295 (2026-11-14)

- Wibbets are livelier. They rarely stand about on the pavement any more: they run up lamp posts, advertising pillars and the bare trunks of the street trees, hop onto benches, bins and hydrants, and are off to their next perch every few seconds.
- There are more troops of them, and they live only where there is something to climb.

## 0.294 (2026-11-14)

- Rampaging mutants and escaped lab technicians smash up the street again: they used to wander about their spot instead of walking up to the lamp or bench they meant to break.

## 0.293 (2026-11-14)

- The menu (settings, controls, back to the title screen, quit) is a round button in the top right corner now, under the version. Escape no longer opens it: it just lets go of the mouse and closes the open window. You can move and resize the button under "Arrange the screen". With the mouse locked, hold Alt to click it.
- Alt+Enter switches between a window and fullscreen.
- A click that only brings the game window back into focus no longer punches, and a punch at nobody is silent (no more "nobody close enough to punch").

## 0.292 (2026-11-14)

- The utility tunnels are no longer just empty pipes. Behind doors in their walls you now find pump halls with a great pump drum and a glowing control desk, workers' rooms with lockers, a stove and a tool rack, and smugglers' dens with crates, barrels, a camp bed and a strongbox.
- A murky, dull stream runs down the tunnels now (no more glassy look), with kerbs and scum.
- The Aether Tube's walkway is matt plated metal instead of a black mirror that looked like water.

## 0.291 (2026-11-14)

- Stopping a mugging, a hold-up or any other street crime now pays off at once: the moment the last crook goes down, the person you saved thanks you and the karma lands. No more ten-second wait for the police drones.

## 0.290 (2026-11-14)

- Your teammates, Herobots included, are always on the minimap and the town map with their names (Herobots in teal, people in blue), however far away they are. The patrol visor marks each one too: big named brackets with the distance, or an arrow at the edge of the screen when they are out of sight.

## 0.289 (2026-11-14)

- Your running footsteps stop while you are in the air: no more stepping noises during a Super Jump, a grapple swing or a fall.

## 0.288 (2026-11-14)

- Screen layout fixes: the corner handle now really resizes the minimap and the other pieces (it used to just drag them). The chat's lower edge now stays put when you drag it down, and windows and HUD pieces are remembered as a share of the screen, so the chat stays at the bottom when the window is resized or maximised.

## 0.287 (2026-11-14)

- start.bat installs CMake (needed once for the voice codec) by itself when it is missing: no commands to type.

## 0.286 (2026-11-14)

- start.bat starts again on Windows (its lines ended the wrong way for Windows' command window, which cut a word in half).

## 0.285 (2026-11-14)

- Every roof is solid now. Pitched and hipped roofs, mansards, domes, the Googie swoop, the factory sawtooth, tower crowns, taxi pads, parapets and the corner towers' caps used to be only drawn: you and the cars could fly or walk right through them. Their solid shape follows what is drawn, slope by slope.
- A test draws every kind of roof and probes it from just under its surface, so a roof can't lose its collision again.

## 0.284 (2026-11-14)

- The balconies and bridges of a gang's den are no longer bare. Behind every balcony's rail the gang has piled sandbags, crates and oil drums to crouch behind, and their pin boards, safes and cabinets stand against the wall; bridges have sandbags along both rails.
- The walk along the rail stays free, so you (and the gang) can still run from one stair to the next.
- Sandbag walls stand on the hall floor of hideouts too, among the card tables and cots.
- The way into a case's building is easy to spot now: a glowing teal neon frame round its door and teal arrows on the pavement pointing at it, from the moment you take the case until it is done.
- No more townsfolk standing about inside gang hideouts. Whoever is in there is the gang.
- After a hideout is cleared the police come in varying numbers: sometimes nobody, up to three cruisers for a big gang. The officers no longer just stand at the door: they go inside, walk to where the gang held out and collect the evidence, then come out and fly off. When several cars come, one officer guards the door.
- Officers no longer walk on the spot.
- This changes what is inside the hideouts of every town. Everyone playing together needs this version.

## 0.283 (2026-11-14)

- Waking or sending home a Herobot is now H (F is the Grapple Swing).

## 0.282 (2026-11-14)

- Two Herobots stand on Hero Hall's plaza next to the town's heroes. Press H beside one to wake it: it joins your team as a real player, with your karma and level, a random origin and element, and powers it bought itself. It follows you, rushes to trouble and fights villains, helps downed heroes up, and when it is beaten the drone flies it to the hospital. Press H near it again to send it home.
- A Herobot takes one of the ten places in your world and makes the fights bigger, like a friend would. Handy for trying multiplayer alone.

## 0.281 (2026-11-14)

- The town has animals of its own now. Wibbets, big-eyed climbers the size of a cat with glowing feelers, live in small troops on the pavements: they trot along the kerb, run up lamp posts and cling there, hop onto benches, bins and hydrants, and sit up to look around.
- Stand still near a wibbet on the pavement and it may come over, sit up in front of you and have a good look before it goes back to its round. Walk into one and it hops out of your way.
- A few citizens have a pet drakelet: a little dragon with a collar that flies on its lead, ahead of its owner and round them when they stop.
- Driftbells, glowing bells with long trailing arms, float in twos and threes high over the wide streets.
- All of them come in three colours, and every player sees the same animals in the same places.

## 0.280 (2026-11-14)

- Team voice. When a friend is in your game, hold Z to talk: everyone on your team hears you, however far away they are, and a "so-and-so is talking" note shows at the left edge. Click the small Voice button in the chat window to turn voice off, pick another key, set the team volume, or mute a friend or turn them up or down. No microphone? The panel says so and the game carries on.

## 0.279 (2026-11-14)

- Glide is gone: it cost the same as Flight and did less. In its place in the Travel powers tree is **Grapple Swing**: hold F and a line hooks whatever you aim at, up to 45 m away (70 m at level 20), and pulls you in. Steer, swing round buildings, and let go at the top to fling yourself far. It costs no energy.
- If you had bought Glide, the karma you paid comes back the next time you play.

## 0.278 (2026-11-14)

- The green "Tube exit" stairs can be walked down again: an invisible floor lay over their holes in the street. A new test walks down every street stair in the town.

## 0.277 (2026-11-14)

- Arrange the screen your way. Escape menu, "Arrange the screen": drag the minimap, compass, power tray, wrist radio and police monitor wherever you like, and drag a piece's corner to make it bigger or smaller. Enter or the green tick finishes; the round red arrow puts everything back. Your layout is kept for next time.
- The chat, powers and police computer windows can be dragged too (hold Alt to get the pointer), and they remember where you left them.

## 0.276 (2026-11-14)

- The chat window has a Team tab. Click it, press Enter and type: everyone in your session reads it, however far away they are, and the tab shows how many new lines wait for you.

## 0.275 (2026-11-14)

- The mouse now looks around by itself, with the pointer hidden, like most action games: no right button needed. Hold Alt whenever you want the pointer back for a click.
- Windows, menus, the chat line, the map and the police computer free the pointer on their own and pin it again when you close them. Escape still opens the menu.
- Prefer the old way? Escape, Settings, Mouse: untick "Always look with the mouse", and hold the right button to look.

## 0.274 (2026-11-13)

- Augments go straight into the power tree: every power you own shows its three sockets inside its box, and you drag an augment from the bag right onto the power. Drop it on an augment already there to replace that one.
- The free powers (Strike, Super Jump, Sprint) are boxes in the powers window too, with their sockets.
- On a small screen the powers window scrolls instead of running off the bottom.

## 0.273 (2026-11-13)

- Gang hideouts are no longer a stack of look-alike floors. Most are now dens: one great hall through the whole height of the house, with balconies at its ends at every storey and in between, open stairs that climb along the walls from one balcony across to the next, and bridges over the drop.
- Every storey has its own height, from 4 to 7.5 m, and its own rooms: one or two, some two storeys high behind a wall of glass, some open to the hall like a box at the theatre.
- Dens are a storey higher than the houses they were, and no two are alike: the hall stands at the street, at the back or in the middle.
- The gang walks all of it: stairs, bridges and balconies.
- Police cruisers land far more often. In 0.272 most of them only hovered over the door, because in narrow lanes the officers had no allowed way to it; now the cars wait round the door as well.
- This changes what is inside the hideouts of every town. Everyone playing together needs this version.

## 0.272 (2026-11-13)

- The police have a car and officers. When a hideout case closes, a Sky Patrol cruiser comes down out of the sky with its siren going: a black and white flying car with twin fins, gold stars, chrome skids and a turning red beacon. It lands in the street by the door, and the cars wait for it.
- Its canopy swings up and two officers in navy uniforms, white gloves and peaked caps get out, stand guard either side of the door for a while, then get back in and fly off.
- The cruiser is solid: you walk round it. Where there is no room to land it hovers over the door instead.
- Everyone playing together needs this version.

## 0.271 (2026-11-13)

- Nothing new in play: a test switch (`HW_CARRY=1`) that makes every villain carry an augment, for looking at the gems and the drops.

## 0.270 (2026-11-13)

- Augments: loot for your powers. Some villains carry one, with a gem glinting over their head (copper, blue or gold for common, rare and relic); beat them and everyone who helped gets one. Every boss carries one, and a hideout bust ends with a find.
- An augment adds one effect to one power, for good: more damage, or something the power never did before, like a bolt that also holds, a punch that burns, a shield that throws blows back, a faster flight. There are 39 effects, each with its own icon.
- Every power has three sockets, for three different effects. Open the powers window (B), drag an augment from the bag onto a power's socket. The window says in numbers what it will do there. A new one in a full socket destroys the old one.
- Augments from tougher villains are stronger, so there is always a better one to find. Ones you don't want trade in for karma to spend on powers.
- Villains above level 4 are tougher than before, to keep up.
- Knockdowns can be partial now: a staggering blow floors a minion after a hit or two, a boss after several.
- Everyone playing together needs this version.

## 0.269 (2026-11-13)

- Molehaven's side caves no longer have a step of bare rock round their walls: the floor runs right up to the rock.
- The sign over the ramp to Molehaven lights up, so the mole's face reads from the tunnel.

## 0.268 (2026-11-13)

- Molehaven has a proper front door: a stone and iron gate with the mole emblem beside the mole drill, over a stair down into the cavern. A ramp from the utility tunnels leads there too, under a lit sign.
- Signposts with the mole's face on the streets point the way, the map and minimap mark the gate, and taxis stop at "Molehaven gate".
- Molehaven itself is finished: mushroom houses with lit windows and doors, a market round a glowing well under the drill's bore, columns, stalactites, strings of lights, and a workshop, mushroom farm, shrine and cottages in the side caves. Everything there is solid.
- The stair from Molehaven down to the Deeps works again: it was covered by the cavern floor.
- Towns are generated a little differently again: everyone playing together needs this version.

## 0.267 (2026-11-13)

- The thing a gang hides is now locked in a safe. Target the safe (Tab or click) and break it open with your powers; the door swings wide and the thing is inside. The noise brings the next crew.
- A hideout with room at the kerb has the gang's car parked in front: a long black sedan under a blood-red roof.
- Everyone playing together needs this version. Towns are generated a little differently.

## 0.266 (2026-11-13)

- A hurt boss really runs: through the building to the crew farthest away, who then come for you.
- Crime-o-Vision moves: every crime shows the minutes it has left, and a new one takes its place. A HOT TIP pays half as much again but is gone twice as fast. A crime nobody takes makes the streets round its hideout rougher for ten minutes.
- When a hideout case closes, the gangsters still standing give up and the police drones take them in. Somebody waits outside the door to thank you.
- Hideouts are now the exception: one tenement in four, with boarded-up ground-floor windows. The other buildings are ordinary homes again.
- Everyone playing together needs this version. Towns are generated a little differently, so an old save's furniture may differ.

## 0.265 (2026-11-13)

- Busting a hideout has more to it. Lookouts stand at the door. A room you do not take down within a few seconds shouts for the next room.
- Find the thing: its room's crew guards it. Once you take it the whole gang comes for you and a crew blocks the door: get out of the building with it.
- Arrest the boss: badly hurt, the boss makes a run for it and calls for help before turning to fight again.
- Hideouts come in three sizes (den, hideout, fortress), shown on Crime-o-Vision as little houses. Bigger ones and tougher gangs pay more karma; small ones pay less than before.
- Everyone playing together needs this version.

## 0.264 (2026-11-13)

- Stairs into the underground are open to the sky again: no more lawn or pavement drawn over the hole, so you can see down them from the street.
- The stairs themselves are rebuilt: pale terrazzo treads with chrome nosing, a smooth stone underside, a chrome balustrade on the open side, a brass handrail and a glowing Aether strip winding down the pillar, an atom set into the pillar's top, and cream tiled walls.
- The floor at the foot of a stair no longer flickers.

## 0.263 (2026-11-13)

- The server no longer puts work off when a machine is slow: its work is now limited by counts, so it behaves the same on every machine.

## 0.262 (2026-11-13)

- A villain being carried off by a drone is always simulated, however far away.

## 0.261 (2026-11-13)

- Housekeeping only: design notes for the server.

## 0.260 (2026-11-13)

- The Doctor's colossus and its weak points are always simulated in full, however far from any hero.

## 0.259 (2026-11-13)

- Housekeeping only: notes on what is next for keeping the busy world quick.

## 0.258 (2026-11-13)

- Housekeeping: the slow-tick log now says how many villains were near, mid-distance or waiting, and turns are shared out evenly between ticks.

## 0.257 (2026-11-13)

- Villains far from any hero now take turns by distance rings: the ones nearest act every moment, farther ones every other moment (at full speed), and the rest wait. A huge crowd can no longer slow the game.

## 0.256 (2026-11-13)

- Big crowds of villains no longer move in slow motion when the game has to ration their turns: they walk as fast as ever, whatever the crowd size.

## 0.255 (2026-11-13)

- Housekeeping only: the plan for keeping the busy world around heroes quick (`docs/SERVER_TIERS.md`), with its first building block.

## 0.254 (2026-11-12)

- Rivers, canals and lakes are real water now: little waves, reflections of the sky and the buildings, light patterns on the river bed and a clear green-blue colour, instead of a flat shiny sheet. A hero standing in a river wades in it.

## 0.253 (2026-11-12)

- Behind the scenes: the crowd stress tests now count work (searches and acting villains per tick) instead of timing it, so they no longer fail by chance.

## 0.252 (2026-11-12)

- Villains knocked down by a blast no longer leave an invisible attacker: when one gets back up and its tumbled body ended up somewhere else (behind a wall, say), it now stands where it really is.

## 0.251 (2026-11-12)

- Every new hero now starts with Super Jump and Sprint, free: leap over rooftops and run fast from the very first minute, instead of plodding along the street. Glide, Flight and Super Speed are open to buy from the start.
- Heroes who already bought Super Jump or Sprint get all the karma they paid back.

## 0.250 (2026-11-12)

- The game's server now keeps to a fixed time budget each tick: big crowds of villains no longer slow the game down (villains look for their way round walls in small steps, crowds spread out and look at each other faster, and a huge crowd of more than 400 acts a little slower rather than stalling). If a tick still runs long, the housekeeping that can wait is put off a few ticks.
- Behind the scenes: new stress tests of many villains and many heroes, and the relay test no longer fails by chance.

## 0.249 (2026-11-12)

- Lawns now meet house walls, pavements and street corners cleanly: the ragged saw-teeth and pale triangles of bare ground between the grass and a wall, a kerb or a junction are gone.

## 0.248 (2026-11-12)

- Many villains no longer make the game crawl: each one used to search for a way round the walls every single moment when it could not reach you, which cost tens of milliseconds per tick with a crowd around. Now only a few searches happen per tick, and a villain waiting for its turn just walks straight at you.
- Behind the scenes: a part of the server that takes too long in one tick is now written to the log by name, with how many villains there were.

## 0.247 (2026-11-12)
- The thing you retrieve in a hideout now reads as the real object (strongbox, painting, plates...): it is bigger and only small glints play on it, no more glowing bubble.

## 0.246 (2026-11-12)

- A new hero's portal home is already marked: on the plaza in front of Hero Hall, so Open Portal works from the first minute. Mark Portal Home anywhere else to move it.

## 0.245 (2026-11-12)

- Behind the scenes: when the game runs slow for a while, the log now says what took the time (the server's parts, the drawing, the rest) instead of only listing single stutters.

## 0.244 (2026-11-12)

- **No more floating lifts.** Every way down into the underground is now a real stair you walk: a spiral of stone steps round a pillar, with the way in on one side and a rail round the hole on the other three. It goes down from the Googie pavilions to the utility tunnels, into Molehaven, down the tube stations' stairs, through the news kiosk into the Doctor's lab, up out of the tube exits and between the deep layers. The deepest ones are a proper walk.
- Space no longer carries you up a shaft, and the glowing rings are gone. Fly out of a stairwell if you are in a hurry.
- The few old-style narrow apartment houses that had a hidden Aether lift now have sealed upper floors, like a family house; every building you can go up in has real stairs or a timetable lift.

## 0.243 (2026-11-12)

- The camera no longer pokes through walls and ceilings inside the big halls: it stays in the room with you and only pulls in close when something is behind you.

## 0.242 (2026-11-12)

- No more running to Atomic Annie for a case: the **police computer** has them. Click the little monitor at the top right (or press Y) to log in; its desktop holds **Crime-o-Vision**, your case files, the crime scanner, the city map and your powers, each with an icon.
- **Crime-o-Vision** is a glassy screen whose picture wavers like an old tube. It lists gang hideouts to bust, nearest first, with a symbol for each crime (payroll robbery, counterfeit ring, smuggling den, stolen prototype, art theft, protection racket), how far away it is, the gang and the gangsters' level. Press TAKE to open the case.
- For now every case is a **hideout**: arrest the boss, or find the thing the gang is hiding. The thing is a real object (a strongbox, printing plates, a canister, a prototype, a painting, a ledger) with a small glint so you spot it.
- Hideouts are furnished like hideouts: cots, card tables, safes, planning boards with red string, oil drums and crates.
- Villains standing guard are alive: they stroll a few steps now and then, lounge, keep a lookout, count their money or share a laugh.

## 0.241 (2026-11-12)

- The works and the fair's pavilions are roomy buildings of halls now, like the offices: a works holds stamping presses, lathes, humming Aether dynamos, workbenches and stacks of crates; a pavilion shows model rockets, great atoms and globes of the world on plinths, with show cases and seats along the walls.
- Towns are built anew for this version.

## 0.240 (2026-11-12)

- The Doctor's laboratories look like laboratories again: islands of benches with glowing flasks in the work halls and along the walls, and humming Aether coils under glass in the halls and lobbies.
- Towns are built anew for this version.

## 0.239 (2026-11-12)

- Fixed a crash when you change the city size on the title screen (for example from Metropolis to a normal city).

## 0.238 (2026-11-12)

- The town map fills in at the right detail when you zoom out: the big overview now loads first, and streets stay visible further out.

## 0.237 (2026-11-12)

- The "Building the city" bar on the title screen now moves from the very start and names what is going on (shaping the land, planning the roads, choosing the landmarks, digging the underground, planning the streets...), instead of sitting at 0% for ten seconds. Planning the main streets of a big city also uses every core now.

## 0.236 (2026-11-12)

- The Escape menu has "Back to the title screen": your hero is saved, the game starts over on the title, and you can pick another hero, world or friend's room. If you are hosting, it asks first, because friends are sent home.

## 0.235 (2026-11-12)

- Fewer hitches while the town appears around you: the shadows of buildings are no longer all drawn again each time a new piece of town arrives (Engine 0.066).

## 0.234 (2026-11-12)

- The night club is a club inside now, in the new roomy buildings too: a stage with a red curtain and footlights for the band, a long bar with stools and bottles behind it, booths along the walls, tables, a jukebox, and in the big ones a dance floor.
- Towns are built anew for this version.

## 0.233 (2026-11-12)

- Loft houses: on the small plots where no bigger home fits, a house with a living room two storeys high now stands, with steps along its back wall up to a bedroom gallery over the kitchen. Almost no cramped homes of the old kind are left (about 45 in a town of 20,000, from 1,150).
- The Doctor's colossus no longer wades into a house of halls, where its core was hidden and could not be hit: it rams what breaks above and walks round the house, by the streets if it must.
- Towns are built anew for this version.
## 0.232 (2026-11-12)

- Smoother while flying over town and on busy streets: the threads that build the town now step aside for the frame, the street traffic no longer waits for a free core each frame, and the bounced light is no longer worked out again every time something appears in the distance (Engine 0.065).

## 0.231 (2026-11-12)

- Far fewer long stutters while moving through town: new ground is now worked out in the background (it used to hold a frame for up to 40 ms), and the street reflections are renewed a bit at a time instead of all in one frame (Engine 0.064).

## 0.230 (2026-11-12)

- The villain quarter got room indoors too: its tenements are houses of flats with big rooms now, and the Doctor's laboratories are buildings of tall halls under their domes and coils.
- A fire escape no longer hangs its ladder in front of a door.
- Towns are built anew for this version.

## 0.229 (2026-11-12)

- Fewer short stutters in town: the street traffic's driving step, ten times a second, is now shared out over the processor's cores instead of holding one frame for 4 to 8 ms.

## 0.228 (2026-11-12)

- Fewer cramped houses: where an office building does not fit, a roomy house of flats goes there now instead of a small old one, and the houses along the two streets of a block share its depth, so both rows get room. About a third fewer homes of the old, small kind.
- Towns are built anew for this version.

## 0.227 (2026-11-12)

- A good deal faster in town (on an RTX 5070 at 4K the street went from about 68 to 86 frames a second): buildings and streets beside or behind you were still being drawn, and no longer are (Engine 0.063).

## 0.226 (2026-11-12)

- Family houses are roomy now: a wide house with the hall and stair at one end, a big living room, a kitchen and a store on the ground floor, and an upper hall with two large bedrooms above.
- More roomy flats: where a block is too shallow for the deep houses of flats, a wide house goes there instead, with one big flat on every storey (the ground floor too) beside the stair.
- The Orbit Room night clubs open in the old town's lanes again (they had become rare), and a club can now be the hall of an office building too.
- Towns are built anew for this version.

## 0.225 (2026-11-12)

- Faster at high resolutions (about 1 ms per frame at 4K on an RTX 5070): people outside the view, or outside a shadow map, are no longer drawn there, and the sky is drawn only where it shows (Engine 0.062).

## 0.224 (2026-11-12)

- Doors in the new buildings: rooms off a lobby, the flats on a landing and the bedrooms inside them now have real double doors that stand shut. Open and shut them with E; villains and other people on foot open them as they walk up.
- The front doors of the new buildings are right: glass doors onto the real lobby, without the painted stand-in hall that stuck out behind them.
- Towns are built anew for this version.

## 0.223 (2026-11-12)

- The picture going dark while walking through town is fixed at its source: a few people had hair and brow points the lighting could not handle. They are now lit correctly (Engine 0.061).

## 0.222 (2026-11-12)

- Apartment blocks: where a plot is big enough, a block of flats now has a pillared lobby on the street, a wide stair with two lifts at the back, and on every storey above a landing with two big flats (a living room at the street, a kitchen to eat in, one or two bedrooms).
- The game needs less memory in town: the rooms inside a building are drawn only while you are near it (within about 90 m), and are made in the background as you come up.
- Towns are built anew for this version.

## 0.221 (2026-11-12)

- Fixed the last way the picture could go dark while walking the streets: a character seen through a car's glass could store a colour too bright for the picture, which the street reflections then spread. Every lit surface now stores colours the picture can hold (Engine 0.060)

## 0.220 (2026-11-12)

- Homes in the old town are roomy now: houses of flats with a house hall on the ground floor and, on every floor above, a big living room, a kitchen to eat in and one or two bedrooms.
- Flats are furnished: sofas and a television, a kitchen with stove and fridge, a table with chairs, beds, nightstands and wardrobes.
- Shops in shop houses have a counter, rows of shelves and display cases.
- Towns from older versions are built anew.

## 0.219 (2026-11-12)

- Office buildings no longer go up right next to the rocket pad: the ground round a launch stays clear. Towns from older versions are built anew.
- Cases on the street now turn up in the streets round you after you cross a big city, not back where you started.
- Behind the scenes: four of the daily checks are green again.

## 0.218 (2026-11-12)

- Small towns get roomy interiors too: the old town's shops are now shop houses with one big room across the whole house on every floor, a wide stair at the back, and now and then a room two storeys high with a gallery.
- These houses are wider and a little taller than before, so the old town's streets look different. Towns from older versions are built anew.

## 0.217 (2026-11-12)

- The town's new office buildings now break the way they are built: punch a hole in the wall, the floor or the stairs you see, not in an invisible old floor plan. What is left standing is what you can walk on.
- The first blow at any building no longer makes the game stutter while its broken look is prepared.

## 0.216 (2026-11-11)

- Every town now buries its dead: a hamlet has its little old burial ground, a city several graveyards, a megalopolis a dozen. The old town keeps a crowded churchyard of leaning slabs and ringed crosses; the 19th-century quarters have walled cemeteries; the newest quarters have golden-age gardens of rest.
- Iron railings with gilt spear tips, a gate between stone pylons with glowing globes under an arch with a star and a crescent moon, an avenue of cypresses and lamps up to a rocket monument, benches, and mausoleums: a chapel under a swooping parabolic roof, a flying-saucer tomb.
- The headstones are of their age: rockets on their fins, atoms, ringed planets, Googie boomerangs, star-tipped obelisks, and here and there a little sheet ghost peeking over its stone, eyes glowing. Plots of ivy and flowers, lanterns burning on some. At night the globes and portholes glow a ghostly green.
- Headstones are solid and topple when hit (and the town minds a great deal).
- Towns are laid out a little differently where the graveyards go (world version 42).

## 0.215 (2026-11-11)

- The town's new office buildings are no longer empty: in working hours people stand at the desks, in the shops, the lobby and along the galleries, on every floor.

## 0.214 (2026-11-11)

- A metropolis or megalopolis builds again: the title screen no longer hangs at 0% "building the metropolis". Working out which roads lie a hair above which at junctions took minutes for a big city; it now takes a moment, and every road ends up exactly where it did.

## 0.213 (2026-11-11)

- Atomic Annie's cases go all over town now, not only into the Comet buildings. A case can play on a street, on a landmark's plaza, in the utility tunnels, in an Aether Tube station, in a grotto of the Deeps, in the buried city or in the Doctor's own lab.
- Many cases are a trail: shake down a crew on a street corner or search a place first, and what turns up leads you to the next place, where the real job waits.
- Under the ground the radio first leads you to the way down.
- The case file shows the trail, with the places still to come blacked out.
- Cases you had open in 0.209 are dropped (the count of closed cases stays).

## 0.212 (2026-11-11)

- No two floors alike in the town's office buildings (and the Comet buildings): every storey has its own height and its own rooms. Some are one open hall, some have a row of small rooms, some open straight on to the atrium's rail.
- Here and there a room is two storeys high, and the floor above looks down into it through glass.
- The towns' buildings are planned anew (world version 41).

## 0.211 (2026-11-11)

- Portals boil at the edge now, like a torn rift: the rim wanders in and out all the time, the view fades to violet toward it, and sparks drift through.
- Standing near an open portal no longer drags the frame rate down: only the nearest portal shows its view, and only what fits through the opening is drawn.

## 0.210 (2026-11-11)

- The screens go full Googie: windows are slanted panels with a gold rim, a turquoise pinstripe and a faint 1950s boomerang pattern, their names on a red diner-sign plate with chrome speed lines.
- The power tray is a dashboard with a fin on top and an atom spinning in it; a heart and a bolt mark health and energy, and the gauges have dial ticks.
- A starburst clock rings the minimap, the compass is a hood badge, and prompts, buttons and the powers tree are leaf-shaped. Close a window with the red button on its sputnik.

## 0.209 (2026-11-11)

- Atomic Annie hands out more than one case: up to three open at once, one to a building.
  Each press of E at her gives one.
- The radio follows one case at a time. Pick which in the case file (J): every open case
  has its own divider, and the one you follow is stamped TRACKED.
- Open cases are saved with your hero and come back next time you play.
- The cabinet of closed cases keeps every case you closed, with a tally per gang.

## 0.208 (2026-11-11)

- The game's screens got the title's comic look: navy panels with gold chrome rims and a bold drop shadow, the title's lettering on headings and buttons, red buttons with cream letters.
- The power tray is a row of jukebox buttons: the key in a red pill, a shutter that lifts as a power recharges, and a glint now and then on the ones that are ready.
- Health, energy and karma gauges have rolling stripes and a sweeping shine; health throbs red when it runs low. The compass, minimap, chat, wrist radio, taxi and tube menus, prompts and the Escape menu match.
- "Less motion" in the title's settings stills the stars and glints.

## 0.207 (2026-11-11)

- The lifts in the town's new office buildings run now: step into a waiting car and it takes you up, floor by floor, like in the Comet buildings.

## 0.206 (2026-11-11)

- Streets no longer flicker where they meet: roads that cross or join each lie at their own height, and where one still overlaps another the hidden part is left out.
- Pavements stay below the road on streets that lean sideways.
- Ring roads close with a clean corner, and side streets no longer circle round over themselves or run a metre beside another street.
- Side streets are laid out a little differently (world version 40).

## 0.205 (2026-11-11)

- The case file: press J for Hero Hall's folder of your cases, typed up on Annie's typewriter. The open case with its progress, a mugshot of the boss and Annie's notes in the margin; the Doctor's dossier with the chapters still to come blacked out; and the cases you have closed.
- It slides in by itself when a case starts (NEW CASE) or ends (CASE CLOSED).

## 0.204 (2026-11-11)

- The new office buildings no longer flicker round their windows: the inside walls now sit cleanly behind the window panes.

## 0.203 (2026-11-11)

- New case: hostages. A gang holds three people on different floors: beat their guards, then hold E to untie them, and they hurry out of the building.
- Atomic Annie now always stays at Hero Hall, so you can find her to ask for a case, and holding E by her works at once.

## 0.202 (2026-11-11)

- Office buildings in town are now roomy inside, like the Daily Comet building: a tall lobby with sweeping stairs, galleries, wide office halls with columns, lamps and furniture. Walk in through the front doors; there are ceilings now, and no cut-open view in these buildings.
- They stand on bigger plots (about 40 by 45 m), so business streets have fewer, larger houses. Storeys are about 6 m high.
- Their lift doors stay shut for now; the stairs take you everywhere. Small towns do not have such buildings yet, and homes come later.
- Towns are laid out anew, so old saved worlds start fresh.

## 0.201 (2026-11-11)

- Cases: Atomic Annie at Hero Hall now hands out building cases. A gang has taken over the Daily Comet, Atlas Assurance or Zenith Radio: clear it room by room and beat their boss on the top floor, or search the floors for three clues.
- Gangs inside buildings keep to their rooms: you can clear one room without the whole gang coming for you.
- The radio, compass and map show the case in teal.

## 0.200 (2026-11-11)

- The town map (M) now shows what the minimap shows: every house and street up close, blocks further out, parks, water and the villains' quarter.
- Drag the map with the mouse to look around, and zoom with the wheel. "Back to me" brings you home; a scale bar shows the distances.

## 0.199 (2026-11-11)

- Villains find their way through the Daily Comet building, the Atlas Assurance hall and the Zenith Radio house: run upstairs and the ones who saw you follow, through the doorways, round the desks and up the stairs.
- Villains everywhere get stuck less on corners and furniture: they only take a way their whole body fits through.

## 0.198 (2026-11-11)

- Portals work from both sides now: you can see through the back too, and walking into the back brings you out of the back of the other portal.
- The edge of a portal is alive: it wanders in and out all the time, with a flickering line of light on it.
- No more ghostly copy of the view flickering over a portal while you walk towards or away from it.

## 0.197 (2026-11-11)

- The Daily Comet building, the Atlas Assurance hall and the Zenith Radio house are furnished: office halls full of desks in blocks with wide aisles, archives, canteens, lobbies with a front desk and seats, benches and plants on the galleries.
- All of it is solid: jump on a desk, duck behind a row of shelves.

## 0.196 (2026-11-11)

- The cloud over the weather tower no longer flickers. Its puffs (and smoke and dust everywhere) are now drawn from the farthest to the nearest every frame, so they blend the same way from one frame to the next (Engine 0.057).

## 0.195 (2026-11-11)

- Capes no longer slip through your arms while you stand, or through your back in flight. The
  cloth now knows the shape of your torso, arms and legs, and keeps clear of them.
- Running, jumping and fighting still swing the cape hard, but it stays out of the body far better.
- Characters come from Actors 0.35.0: more golden-age clothes for townsfolk and heroes.

## 0.194 (2026-11-11)

- The whole town now stands on the horizon. Fly up and you see every building out to 6 km, with its streets, roofs and tower spires, instead of houses popping out of nothing as you fly towards them.
- At night the distant town twinkles: its windows light up and go dark with the same evening habits as the houses close by.

## 0.193 (2026-11-11)

- The night clubs' bandstand no longer flickers: its chrome band sat flush with the red stage top.

## 0.192 (2026-11-11)

- Every hero has a portal now, free, on keys 9 and 0. **Portal Home** (9) marks where your portal leads. **Open Portal** (0) tears a portal open a stride ahead of you: step in and you walk out at home, step back in and you are back where you were. Friends can walk through it too.
- You see through it: the other place shows in the portal, framed by a rippling rim of violet and sea green light with tendrils crawling off it. From behind it is a swirling disc.
- Marking home sends a beam of light to the floor; a closing portal sucks its light in; walking through wraps you in rising rings of light. No room for a portal (a wall in the way, a steep slope) and it fizzles, at no cost.
- Your portal home is kept with your hero, so it is still there next time you play in the same town.

## 0.191 (2026-11-11)

- No more flickering surfaces in the Daily Comet building, the Atlas Assurance hall and the Zenith Radio house: walls, floors, rails and lift shafts no longer share a plane anywhere.

## 0.190 (2026-11-11)

- The Orbit Room night club is a club inside now: a long bar with red leather stools, a mirrored back bar full of bottles, velvet booths and a little bandstand. Its neon sign and doorman are at that door.
- Only one doorman minds the club door at a time; two used to stand on the same spot for a minute at each change of shift.

## 0.189 (2026-11-11)

- The lifts in the Daily Comet building, the Atlas Assurance hall and the Zenith Radio house run. Each car goes up and down by itself, like a paternoster with stops: it waits about seven seconds at every floor with its doors up, then rides on. Walk in while it waits and it carries you; there is no button to press.
- Shut lift doors are solid, so nobody falls into a shaft.

## 0.188 (2026-11-11)

- The Doctor's colossus is a real rampage now. It strides through town nearly twice as fast, and once it spots you it leaves the streets and comes straight for you through the houses, ramming buildings in its way.
- New colossus moves, each warned on the ground first: it lowers its head and charges down a red lane, bulldozing everything in it; it plants itself and rakes a violet line with its Aether lance, cutting through floors; once enraged its cannon fires salvos of three. Its shells and stomps hit much harder too.
- Its armour now shrugs off nearly every blow on the hull: break the glowing knees and the cannon. Hit the cannon hard while the lance charges and it overloads, and the machine reels.

## 0.187 (2026-11-11)

- The first buildings with the new, roomy interiors stand in town: the Daily Comet building, the Atlas Assurance hall and the Zenith Radio house (on the map, in the taxi list, and in the debug menu's places). Walk in at the front doors: halls ten metres and more across under ceilings six to eight metres up, a lobby or atrium several storeys high, galleries and bridges, and grand stairs you can run and fight on.
- Everything in them is solid and real: floors at every height, every step, rails, columns, glass. No magic lift: you climb the stairs. The lifts have their shafts and doors but do not run yet.
- They are bare for now (no furniture, plain walls). The other buildings in town still have their old interiors.

## 0.186 (2026-11-11)

- Super Jump is super now. A held jump goes about 14 m up at level 1 (over a three storey house) and grows with every level to 45 m at level 20 (over a ten storey block). Tap Space for a shorter hop, handy indoors.
- Leaps take off at once in the way you run, go faster through the air and steer hard, so you can turn a leap round mid-air.
- Take-off kicks up dust with a whoosh. Come down from high up and you land with a thump: a ring of dust, a crack in the ground, the camera shakes, and villains round you are knocked off their feet (the higher the leap, the harder and wider).
- Sprint is twice as fast as running now (13 m/s, 17 at level 20), and Super Speed is much faster: 24 m/s (34 at level 20), with Shift 40 m/s (58 at level 20).

## 0.185 (2026-11-11)

- Sidekicks and familiars no longer run circles round you. They trail along behind you, settle down beside you when you stop, and now and then do a little trick: a wave, a hop, a stretch, a look around, a polish of their chest, a curious head tilt or a little jig.

## 0.184 (2026-11-11)

- The gangs now do their evil where you can see it. In the rough streets a Chrome Jacket snatches a lady's handbag and sprints off with it, two greasers hassle a passer-by, shopkeepers are shaken down at their doors, Syndicate gunsels collect protection money after dark, the gang sprays its sign on walls while one keeps a lookout, and mutant brutes smash lamp posts.
- Walk up to a crime and you step in: the crooks turn on you, and the victim thanks you once you've dealt with them (extra karma).
- Calls nobody answers play out: the crooks run off with their loot (a handbag, swag sacks, crates), pirates climb back up their ladders and the Iron Legion marches its captives into the capsule. Catch up with them and it's a fight again.
- Rampaging mutants and loose lab technicians smash up the street while nobody stops them.

## 0.183 (2026-11-11)

- Aliens! Flying saucers from Zorrak, the small quick moon, now raid the town once your team reaches level 2: a chrome saucer hangs over a street and beams two townsfolk up its green tractor beam while bug-eyed zappers, grabbers and their big-brained Overlord keep everyone back. Beat them and the beam switches off and the saucer zips away. The saucer is solid: you can land on it.
- Friendly aliens too: Vael star traders from round another sun glide into town on hover discs by day and sell glowing trinkets from a floating tray (comet glass, ringed globes, a star in a jar)
- The street folk stopped talking about Mars and Saturn: this is not our solar system

## 0.182 (2026-11-11)

- Puts back hospitals and comic speech bubbles, which build 0.181 left out by mistake.

## 0.181 (2026-11-11)

- Behind the scenes: the first piece of a new interior designer. Buildings will get much roomier insides built for heroes: tall lobbies, atriums with galleries and bridges, split levels, real stairs and lifts. Nothing in the game changes yet.

## 0.180 (2026-11-11)

- Every town now has a hospital, the Aether Mercy: a streamline hall with a round ward tower, a drone deck and a glowing ring-and-cross you can see across town. Big cities get one for each 300 000 people
- When you are beaten, the medical drone really flies you there: up over the roofs, across town, down onto the hospital's landing ring. You float in a glowing recovery pod for a few seconds, then step out healed inside the Recovery Hall and walk out the front door
- Walk in any time: reception desk, recovery pods, the healing core, a waiting corner and examination couches. You can take a taxi to it too
- Teammates can still revive you before the drone comes

## 0.179 (2026-11-11)

- People now talk in comic speech bubbles over their heads, with a tail pointing at whoever speaks. Long lines wrap and the bubble grows to fit; shouts burst out in red capitals. Several people talking at once get bubbles that step aside instead of covering each other, and someone talking behind you or off screen gets a bubble at the edge of the screen pointing their way

## 0.178 (2026-11-11)

- Fixed: the visor (and the radio, compass and map) kept pointing where the colossus first broke out. They now follow it as it walks.

## 0.177 (2026-11-11)

- Every power now helps in a hard fight. The powers that only made rescues quicker are gone, and in their places are fight powers: Scanner Goggles hit helpless villains harder, Spirit Sight makes one blow in five miss you, Brace hardens you while you stand your ground, Second Wind gives you 40% health back near defeat, Opening Move doubles your first blow on a villain who hasn't noticed you, plus Guardian Orb, Ring of Judgement, Stasis Cage and Ghost Lantern.
- Defensive powers and auras are now toggles: press their key to switch them on or off. While on, each one slows how fast your energy comes back, so choose between being hard to hurt and firing powers often. A toggle that is on shows green in the tray.
- Flying now brings no energy back while you are in the air: hovering out of reach is no longer free.
- Lifeline also gets you back up on your own after 10 s, Cuff 'Em makes beaten-down minions give up, and Mobile Aegis and Martyr now protect your sidekicks and yourself too.
- Travel powers (Flight, Super Jump, Super Speed, Glide, Wall Run) are easier to find: the Powers window (B) now has a big "Travel powers" tab next to your origin's tree.

## 0.176 (2026-11-11)

- Lamp and headlight highlights no longer make broken pixels when a light lines up with the camera, the likely source of the glowing specks (Engine 0.055)

## 0.175 (2026-11-11)

- Fixed the picture breaking up after walking a while: a few glowing specks near car and lamp lights could spread through the reflections until the whole street went flat dark. Broken pixels now stay one pixel for one frame (Engine 0.054)

## 0.174 (2026-11-11)

- Smoother busy streets: repeated props cut down to what you can see are drawn in a few combined calls, and the graphics library no longer rechecks thousands of textures every time it switches materials (Engine 0.053)

## 0.173 (2026-11-11)

- Fixed a crash when continuing a hero ("no crowd agent 0"): people at bus stops and in cars could lose track of who they were when the street acts came near before the townsfolk had finished loading.

## 0.172 (2026-11-11)

- Smoother busy streets: trees, props and other repeated things are now culled on the graphics card in a few passes instead of one per kind of thing, which frees up CPU time each frame (Engine 0.051)

## 0.171 (2026-11-11)

- The streets come alive: street performers and odd folk turn up round town and draw a crowd. A soapbox prophet warns of the saucers, a theremin player plays eerie tunes, a chrome living statue stands perfectly still (get too close!), a juggler throws glowing atoms, a saucer spotter in a foil cap scans the sky, and the newsboy cries the headlines.
- After dark a stargazer sets up a brass telescope, a couple swing-dance to a portable radio, and the Orbit Room night club opens: neon sign, a doorman, a queue in evening clothes and jazz through the door.
- Passers-by stop, watch, clap and drop a coin. Walk up and the acts talk to you; trouble nearby sends everyone running.

## 0.170 (2026-11-11)

- Smoother city: the game no longer redoes the whole scene's bookkeeping every frame when something moves or a street block streams in. On a fast PC the busy street route went from about 40 to about 68 frames per second, and the worst stutters are much shorter.

## 0.169 (2026-11-11)

- Buses! Streamline buses with fins, chrome, a roof rocket and a lit route sign now run on the main roads and call at every bus stop.
- People wait at the stops, get off and climb aboard while the doors stand open. Cars queue behind a bus at its stop.

## 0.168 (2026-11-11)

- Carrying someone hurt looks right now: they lie across your arms, knees over one forearm and back over the other, with an arm round your neck and their head at your shoulder. They no longer hang down through your hero.

## 0.167 (2026-11-11)

- Robbers and muggers no longer start inside a house or a wall. They now stand on open ground in front of the place they hit, where you can see and reach them.

## 0.166 (2026-11-11)

- Smoother frame rate in the thick of the city. Buildings show their full detail (window frames, sills, piers) only within about 150 m, block by block, and their lighter drawing beyond; parts of town hidden behind facades are skipped in smaller pieces.
- Sun shadows are no longer drawn again every frame while you walk: they are kept until you have moved a good way or the sun has turned.
- Street lamps at night light the street in a cone from their heads, which costs a sixth of the shadow work.

## 0.165 (2026-11-10)

- House fires no longer come up for now. They will come back later as a city event with a fire brigade.

## 0.164 (2026-11-10)

- Powers now grow in a tree: every origin has its own tree of 22 or 23 powers, plus a travel tree everyone shares. A power needs the ones above it, and where two powers say "or" you pick one for good. Press B to see your tree.
- Every hero now has an element, picked with the origin and kept for good: Fire burns, Frost slows, Energy shoves, Necrotic heals you, Lightning leaps to the next villain, Psychic leaves villains confused for a moment. It shows on every blow.
- Lots of new powers: Sprint, Glide, Wall Run, Hero's Return, smoke bombs, bolas, curses, fear, sidekick pairs, auras and more.
- Heroes from earlier versions get all the karma they spent back once: pick your element, then pick your powers again.

## 0.163 (2026-11-10)

- The website's cover is now a live, animated comic town: cars, flying taxis, an airship, a rocket launch and a hero flying a loop. New screenshots of Mole Haven, the villain quarter, the rocket port and a street fight.

## 0.162 (2026-11-10)

- Behind the scenes: each build now runs only the checks that guard against crashes, lost saves and broken co-op; the wider gameplay checks run once a day. New builds are ready sooner.

## 0.161 (2026-11-10)

- Behind the scenes: checks for looks and balance (z-fighting, textures and the like) now run only when asked, so each new build is checked and ready sooner.

## 0.160 (2026-11-10)

- Streets are clean where they bend and meet: no more flat green triangles, pavement spikes or slivers of asphalt at junctions.
- Side streets curve smoothly instead of zig-zagging in steps.
- Where two roads meet at an angle, the corner is paved round.
- Side streets are laid out anew (world version 35): the same seed gives different side streets than before.
- Someone you saved from muggers now stands on the ground and steps round a bench or wall when walking off, instead of hovering on a slope.

## 0.159 (2026-11-10)

- Fixed: a call behind you showed on the visor as an arrow up in the sky (and on the wrong side). Now the arrow sits at the side you should turn to.

## 0.158 (2026-11-10)

- Leaving the title, the camera now waits on the title view (turning slowly) until the streets around your hero are fully drawn, then flies a smooth arc up over the town and down behind your hero. No more choppy zoom along a strange path, and nothing pops in on the way.

## 0.157 (2026-11-10)

- The visor on your hero is much more see-through now (about 20%), so the face shows through it.

## 0.156 (2026-11-10)

- Mole folk no longer burst up through the street out of nowhere. That call is resting until we
  give them a proper reason to come up.

## 0.155 (2026-11-10)

- Long sessions should stay smoother: textures for buildings and things that were streamed out are now freed instead of piling up in video memory (Engine 0.048).
- The hitch log now notes every minute how much the game holds (things, textures, video memory), so anything that keeps growing over a long session shows up.

## 0.154 (2026-11-10)

- A car crash traps one person now, and they look trapped: half under the wreck with their legs pinned, pushing and tugging to get free, wincing. People buried by a collapse struggle the same way.
- Traffic no longer drives into a crash and parks on the wrecks: cars wait short of it, and people nearby stop and look.

## 0.153 (2026-11-10)

- Engine 0.047: on computers without a real graphics card (software drawing), airships and
  other things built from many copies no longer vanish when you come close.

## 0.152 (2026-11-10)

- The police visor stays on until you switch it off with T. A new call switches it on again.
- In third person you can see the visor on your hero: an amber band of light across the eyes that opens and closes like a hologram.
- Your hero touches two fingers to the temple to switch the visor on or off (standing or walking).

## 0.151 (2026-11-10)

- A crime call no longer hangs over an empty street: if the crooks are gone (taken away, or off somewhere and not coming back), the call ends and the radio says they got away.

## 0.150 (2026-11-10)

- HeroWorld is in alpha, and the title screen now says so with a big red ALPHA stamp on the logo. Expect rough edges, and tell us what you find.
- A launcher: download HeroWorldLauncher.exe once and it installs the game, keeps it up to date (only the parts that changed are downloaded, usually a few tens of MB), shows what's new, repairs broken files and starts the game alone, as a host or joining a friend's room code.

## 0.149 (2026-11-10)

- Doors are real now. Every door is shut until someone opens it, and a shut door is solid: no more walking through. Stand at one and press E to open or shut it.
- Street doors are painted pairs (panelled with a brass knob on older houses, streamline with a chrome porthole and speed lines on newer ones); shops and lobbies have glass doors with chrome push bars; inside doors match each building's furniture. They swing on their hinges with a latch click and a thud.
- Villains and other people on foot open doors as they come to them and shut them behind them, so a chase can lead indoors.

## 0.148 (2026-11-10)

- The sky pirates' airship has a proper galleon for a gondola: planked hull with red topsides and gilded mouldings over a dark wale, copper sheathing below, a row of brass portholes on each side, a keel and stem post, a raised quarterdeck with stern windows and two glowing lanterns, and a planked deck. Its envelope and engines are smoother up close.

## 0.147 (2026-11-10)

- Airships no longer sail through houses. The sky pirates' raiders turn along the street and hang clear of every wall, roof and spire, and when they leave they rise above the rooftops before sailing off. A raider's airship is solid now too: you bump into it and can land on it.
- The liner *Skylark* keeps well over every roof, crown and spire on its round, rising over anything in its way as it climbs out from the airfield and sinks back to it.

## 0.146 (2026-11-10)

- A shield is now a force field you can see: a honeycomb of light round the shielded one, bright at the edge, with ripples running down it.
- The Tesla tower's coil, ring and ball crawl with living plasma, and bright pulses race down its arcs as they crackle.

## 0.145 (2026-11-10)

- The Aether Tube has ways out: every few hundred metres a glowing green sign marks a lift up to a green pavilion on the street, and while you are down there a line at the bottom of the screen points to the nearest way up.
- People live along the tube now. Mole folk have round-doored homes, markets, shrines and burrows; tube workers keep workshops. You will see them going about their day and hear them as you pass.
- The tube changes as you go: each stretch has its own paint, tiles and lamp colour, and mole country is marked with their glyphs.

## 0.144 (2026-11-10)

- The start screen runs smoothly while the city loads behind it: textures and characters no longer freeze a frame when they first appear (Engine 0.046 makes their smaller sizes on the graphics card), town blocks and props come in a few pieces per frame, and the title animation follows the screen's own rhythm.

## 0.143 (2026-11-10)

- The rescue bubble is a real soap bubble now: rainbow swirls drift and drain down its film, it is almost clear where you look straight through and shines at the edge.
- Frozen enemies sit in frosty ice: cloudy at the foot, white at the edges, with a glint that sweeps up the block.
- Glass and other see-through things are drawn in the right order from every side.
- Built on the newest Engine (0.045). The game now starts directly at your picture settings.

## 0.142 (2026-11-10)

- Crimes no longer light a huge column into the sky. Your new police visor shows them instead: it shimmers into view in front of your eyes when a call comes in or you get near one, and marks where the trouble is.
- Press T to bring the visor down, or to put it away.
- The Hero Signal still lights the sky for the worst trouble.

## 0.141 (2026-11-10)

- Tab and the arrow keys now always belong to the game; the on-screen buttons can no longer catch them. Resting the mouse on a panel no longer blocks your keys either.

## 0.140 (2026-11-10)

- People you save are grateful: they turn to you, put a hand on their heart, wave and thank you out loud (you see it over their heads and in the Local chat) before they go.
- The hurt one you carry to the ambulance thanks you too, and the medic tells you it was good work.
- Someone you saved from muggers, and people the villains held, stop and thank you before walking off.

## 0.139 (2026-11-10)

- Click a villain to target it, even far down the street (up to 150 m; Tab reaches 60 m). Up close the click also punches.

## 0.138 (2026-11-10)

- Helping people out at a crash, fire or collapse: a bar fills while you hold E, so you can see it working.
- The people you rescue, the hurt one you carry and the medic are real townsfolk now, not blocks. Your hero carries the hurt one in both arms.
- The ambulance drives up the street, and after you hand the hurt one over it drives off instead of vanishing. People you got out walk away.

## 0.137 (2026-11-10)

- Fixed: after pressing Tab to pick a target, your power keys often did nothing until you moved away. Tab also put the keyboard on a button of the screen's menus, which then kept every key from the game. Tab now only picks targets.

## 0.136 (2026-11-10)

- New: a chat window, bottom left, like in City of Heroes and EverQuest. Its Local tab logs what is said near you: gangs warning you off their turf, mole folk thanking you, Hero Hall's heroes giving tips, and Commander Starling on your wrist radio, so you can read a line again after its bubble is gone.
- Press Enter (or /) to say something yourself: it floats over your hero and goes into the log. Escape cancels.
- More tabs (team, police radio, combat log) can come later.

## 0.135 (2026-11-10)

- New in the debug menu (Ctrl+Shift+F12): a Log tab. It shows every key press and what became of it, all the way to the game's server and back, with a Copy button. Also in logs/debug.log.
- You can now shoot villains over parked cars, hedges and cafe tables (and they can shoot you). Before, anything chest-high blocked the shot.

## 0.134 (2026-11-10)

- Interiors are furnished properly. Flats have a kitchen, a dining table with chairs, a sofa group on a rug, a bed with nightstands, a wardrobe, lamps, a radio or television, pictures and plants. Offices have rows of steel desks with typewriters, phones and desk lamps. Doors stand open.
- Walls and floors fit the house: striped, damask or atomic wallpaper with picture rails in older houses, painted walls in modern ones; parquet in flats, black-and-white lino in kitchens and diners, terrazzo in halls.
- Shops: a grocer, a clothes shop, an appliance store or a diner with a counter, stools, red booths and a jukebox. Narrow shop buildings now have a shop next to a small entrance hall.
- After dark the lit rooms really light up, and you see people at home, at work and shopping by the hour.

## 0.133 (2026-11-10)

- Fixed: your hero, other heroes, villains and hero taxis moved in small steps (30 a second) instead of every frame. They now glide smoothly too, and so does the camera that follows you.

## 0.132 (2026-11-10)

- Fixed: cars, hover cars and the people in them moved in little jumps, a step back and a leap forward, whenever the game clock ticked. They now glide smoothly every frame, at any frame rate.

## 0.131 (2026-11-10)

- Fixed: pressing a power again and again when it couldn't fire said nothing at all. Now every press tells you why ("Atomic Ray: can't see them from here", "out of range", ...).
- Fixed: holding the left mouse button could swallow your power keys.
- Powers that don't fire are written to logs/fights.log, so a fight that goes wrong can be traced.

## 0.130 (2026-11-10)

- Fixed: pressing a power again just after using it (the Atomic Ray, say) often did nothing. It now fires as soon as it has recharged.
- A power that can't fire always tells you why: out of range, a wall in the way, still recharging, not enough energy.

## 0.129 (2026-11-10)

- Your hero looks and moves more like a hero. Hovering, you now stand tall on the air, legs together, instead of crouching.
- Flying fast, you bank into turns like a plane (before, the body swung sideways).
- Level up and your hero punches a fist to the sky for a moment.
- Cleaner faces up close: proper eyelashes instead of dark smudges round the eyes, and smooth eyebrows.
- Coloured suits are one clean colour: no more mottled print showing through the chest.

## 0.128 (2026-11-10)

- Fixed flickering on some stairwell window sills and on the stars of the hanging shop signs.

## 0.127 (2026-11-10)

- The Doctor's quarter looks dangerous now, and you can tell it from across town: brick smokestacks with glowing red bands pour dark smoke, and searchlights sweep the sky at night.
- Patrol drones with a red eye circle over his streets, swinging a green beam over the pavement.
- His labs carry proper Tesla coils that crackle with sparks, and pipes of glowing green Aether run up their walls.
- Loudspeakers hang over the streets, and his posters are pasted everywhere: Obey the Doctor! Heroes not welcome!
- At night the quarter glows in red and green pools of light, and inside it the picture turns darker and harder instead of hazy.
- Domes all over town are smooth now, no more facets.

## 0.126 (2026-11-10)

- The Doctor's bigger groups now have roles you can tell apart at a glance:
  - **Mutant Bulwark** carries a big brass shield. Bolts from afar clang off it; get close or go round it.
  - **Lab Grenadier** lobs fizzing bombs. A red ring shows where one will burst: step out of it.
  - **Lab Orderly** in mint overalls patches up hurt friends with a green beam. Take it out first.

## 0.125 (2026-11-10)

- Daytime streets come alive. Shops put out cafe tables with striped parasols, newspaper stands and striped awnings, and old-town shops hang round neon signs over the pavement.
- Round glass phone booths, brass pneumatic post columns and bus stops with boomerang roofs line the streets.
- Little robot street sweepers trundle along the pavements, brushes spinning.
- Shopping streets are busier, and house front gardens have picket fences, iron railings or chrome rails.
- No more blank walls: gable ends, stairwells and storerooms have windows. Old houses carry glowing Aether conduits up their corners.
- Cobbles and paving look less repetitive.

## 0.124 (2026-11-10)

- New: **the Doctor's story**. Commander Starling at Hero Hall now has a case for you: seven chapters, from a street brawl with the Doctor's technicians to the robot works, the news kiosk, the colossus and the Tesla tower, and at last the Doctor himself in his lab. Each opens at a level (1, 3, 5, 8, 11, 14, 16).
- Follow the gold star on the compass and the gold light. Starling's words come over the wrist radio, and the radio shows the chapter and what to do next.
- The Doctor is a real fight: he throws lightning and charges an Aether storm when you get close. Step out of the green ring.
- Beat him and you're the Bane of the Doctor. Your statue, cast in bronze, takes the empty plinth in front of Hero Hall.
- Your progress is kept in your hero file. Playing together, the team follows the host's story.

## 0.123 (2026-11-10)

- Fights read better. The camera no longer slips into walls beside or behind your hero; it comes in close when it must and glides back out.
- Nobody fights through walls any more: not you, not villains, not sidekicks. Thin inner walls used to let blows through. Tab only picks villains you can see.
- Villains rock back when a blow lands.
- Careful work pays: win a fight without wrecking the street and you get a little extra karma.

## 0.122 (2026-11-10)

- Fixed: after the medical drone brought your hero to hospital, the hero hung stiffly in the drone's pose and played no animations any more. Walking, idling and fighting work again after a revive.

## 0.121 (2026-11-10)

- Settings, Picture: the vertical sync switch is now labelled "VSync". Switch it off to draw as many frames as your graphics card can (the picture may tear).
- The render resolution you pick in the in-game menu is now kept for the next start.

## 0.120 (2026-11-10)

- Built on the newest Engine (0.029): the graphics card no longer re-checks thousands of unused texture slots every time it draws the world, so each frame costs the processor a little less.

## 0.119 (2026-11-10)

- Built on the newest Engine (0.028). The graphics card now keeps the city's buildings and their shadow casters itself and works out on its own which ones it can see, so the computer's processor has much less to do each frame. Buildings with different facades are drawn together in one go.
- Fixed a slow leak: long sessions used to get slower and use more memory the longer you played, because the graphics library never let go of some drawing work. The game now uses Engine's repaired copy.

## 0.118 (2026-11-09)

- Built on the newest Engine (0.023): it sends many buildings to the graphics card in one go, remembers the shadows of things that don't move, draws far sun shadows on alternate frames and turns its hidden-building test on only where it helps. Busy streets should run smoother, with the same picture.
- New setting: **Render resolution** (Settings, Picture). Below 100% the world is drawn smaller and sharpened up to your window, for laptops and slower graphics cards.

## 0.117 (2026-11-09)

- Five new powers. **Freeze Ray** (tier 2) sprays a cone of frost: minions freeze in a block of ice, tougher villains slow down, and the next punch shatters the ice for double damage. Spray it at a burning house and the fire dies down.
- **Teleport** (tier 3) blinks you up to 40 m where you look, and never into a wall.
- **Rescue Bubble** (tier 3) floats a trapped person out of a fire or crash in a glowing bubble, and the hurt one straight to the ambulance.
- **Robot Sidekick** (tier 4) calls a small robot pal, chrome and red or brass and blue, who follows you, fights at your side and beams back if you leave it behind. Press it again to send it at your target.
- **Hypno Ray** (tier 5) makes a minion fight its own friends for a while.
- The power tray: twenty slots, 1 to 0 and Alt+1 to Alt+0. Drag powers from the powers window (B) onto it, swap slots by dragging, drag one off to take it away, or click a slot to use it. Your layout is remembered.

## 0.116 (2026-11-09)

- Cars have people in them: a driver at the wheel, and now and then a passenger or a whole family. Taxi drivers carry their fares in the back seat, and the flying taxis have a cabbie too.
- Wreck a car and the people inside sit stunned for a moment, climb out of their doors and run off along the pavement, then stop and look back.
- People on the pavement no longer brush through lamp posts where a street bends back on itself.

## 0.115 (2026-11-09)

- The game no longer draws buildings you cannot see. Your graphics card checks what hides behind the houses in front of you and skips it. From the street that is about three in four buildings, and in a test the picture took about a third less work. Nothing pops in or out: the picture is exactly the same.

## 0.114 (2026-11-09)

- The townsfolk need far less memory: people who wear the same clothes now share one copy of the cloth's picture instead of each carrying their own, the crowds in the distance borrow the pictures of the people up close, and the character workshop tidies away its leftovers once everyone is built. People went from about 1.6 GB to about 0.55 GB in a test, and the whole game peaked about 1.4 GB lower. They look exactly the same.
- Engine's animation and drawing now use all CPU cores.

## 0.113 (2026-11-09)

- The mad scientist now has a robot works in his quarter. Robo-sentries ride an assembly line out of a streamlined hall: a crane lowers each one's dish, welding arms seam it in a shower of sparks, a second crane hangs its gun, and on the test arch it wakes up, spins its dish and raises its gun before marching off into the dispatch shed.
- In the works' dock a walking tank sits half built on its cradle, legs chained to the frame, testing its turret and cannon while welders spark at its hips. When the colossus comes for the town, it now marches out of the works' gate.
- You hear the works as you come near: machinery, sizzling torches, clanks, hisses, crane motors and the robots' cheerful beeps.

## 0.112 (2026-11-09)

- The Weather Bureau has built its tower: a white Googie mast with swept coral fins, a saucer deck and a crown of cloud cannons round a glowing weather globe, in every town of 5 000 people or more.
- Every five minutes it makes its own weather: the cannons boom puffs of vapour into the sky, a cloud gathers and darkens over the blocks in front of it, and down comes the rain, with thunder rolling in. Then the sun breaks through and a rainbow stands over the wet streets.
- Watch the barometer on the mast swing from FAIR to RAIN, and the globe turn from gold to blue. A house fire under the rain burns slower, so you have longer to get the people out.

## 0.111 (2026-11-09)

- The mole folk have built a giant drill rig right over Molehaven: a riveted iron derrick with a huge fluted drill turning in a glowing bore, a steam boiler with a spinning flywheel, a smoking stack and glowing toadstool lamps. Taxis will take you there.
- Every half minute or so the ground rumbles, the drill races and shakes, steam spits from the vents and a whistle blows. Then the drill is hauled up and a geyser of steam roars thirty metres into the sky.
- You hear the drill grinding and chuffing as you come near, and the geyser's roar from far off.

## 0.110 (2026-11-09)

- New heroes (below level 5) now start on a street near the Chrome Jackets' corners, where small crime happens all the time: muggings and hold-ups come about every 30 seconds, usually a short run away.
- While you are on foot, trouble starts within about 350 m of you instead of 800 m.
- A crime you are running towards waits for you, and the Hero Hall heroes leave it to you.
- Knocked out as a new hero, the medical drone brings you back to your own street.

## 0.109 (2026-11-09)

- The airships are solid: you can no longer fly through the liner *Skylark* or the sky pirates' ship over the harbour. Bump into them, or land on their backs (the liner flies on without you).

## 0.108 (2026-11-09)

- An atomic plant now stands just outside town, beside a main road and by the water where it can: a white reactor dome ringed with blue light, two great cooling towers, a streamlined turbine hall with red fins, a striped stack and a spinning atom on a pylon at the gate.
- It is alive: the reactor's light breathes and surges, steam rolls up out of the towers, electrons race round the atom, the stack's beacon blinks, and every half minute or so a relief valve on the roof blows off with a roar. Come near and you hear the turbines hum and the steam rush.
- Walk in between the legs of a cooling tower and look up through the steam. Taxis go to the plant's gate.

## 0.107 (2026-11-09)

- Choose your city's size: the new **Your city** button on the title (or "Change city" when making a hero) lets you pick anything from a hamlet of 300 people to a megalopolis of two million, and the world number. Press OK and the city is built behind the title; change your mind and the half-built one is thrown away. Your choice is remembered.
- Big cities get the title up at once and are planned a little faster.

## 0.106 (2026-11-09)

- Every town now has a rocket port just past its edge: a gleaming finned rocket beside an orange launch gantry, a domed blockhouse, fuel spheres and floodlights. Take a taxi to "The rocket port".
- Every eight minutes it launches. Vapour streams off the hull, the klaxon sounds, the arms swing away and the big board on the gantry counts down from ten. Then fire and smoke roll out across the pad and the rocket climbs out of sight on a column of flame.
- A few minutes later it comes back down on its tail, braking on its flame, and settles onto the stand in a ring of dust. Between launches the board shows the minutes to the next one.

## 0.105 (2026-11-09)

- Smoother play: in single player the world (fights, physics, people, traffic) now runs on its own processor core instead of sharing one with the picture. The traffic, the minimap, the grass and what the town sounds like are worked out on other cores too, so far less waits on the main one.

## 0.104 (2026-11-09)

- The game needs less memory: the town's buildings and streets are no longer kept twice (once for the graphics card and once more in the computer's memory). About 0.7 GB less in a test run.

## 0.103 (2026-11-09)

- Every town now has an airfield just past its last houses: a red-and-white mooring mast with a glass lift, a little terminal under a boomerang roof, and a windsock.
- The silver liner *Skylark* keeps its timetable: it sails over the rooftops, glides in nose first to the mast, and while it is moored the gangway slides out, the lift runs, crates come down on the winch and a baggage cart takes them to the terminal. Then it sounds its horn, backs off and sets out on its round again. Listen for its engines droning overhead.
- Taxis go there too: "The airfield".

## 0.102 (2026-11-09)

- Behind the scenes: fresh build machines download the engine's libraries ready-built instead of compiling them, so checks start minutes sooner.

## 0.101 (2026-11-09)

- Behind the scenes: a test of playing through the online relay no longer fails at random on a busy test machine.

## 0.100 (2026-11-09)

- Feet stand on the ground you see: no more sinking a few centimetres into roads, kerbs, stairs, lawns or floors. Heroes and townspeople alike.
- Floors inside buildings sit where they are drawn; you no longer walk a hand's width under them.
- A new test walks a hero and a townsperson over streets, stairs, lawns, slopes, floors and tunnels on every update, so sinking feet stay fixed.

## 0.099 (2026-11-09)

- The light over a call no longer hangs in mid-air: it is now a glowing column that rises from the trouble itself, with a ring of light on the ground round the spot. Faint at the bottom, so it never blocks your view up close.

## 0.098 (2026-11-09)

- The underground now comes and goes with you: the tunnels, Molehaven and the deep layers are built only near you and only while you are down there or close to a way down, so the game uses less memory up on the street.
- Lift pavilions and tube kiosks still show from far along the street.

## 0.097 (2026-11-09)

- A benchmark for checking how smoothly the game runs: `scripts\bench.bat` lets the hero run along the main roads and then fly over the town for a minute each, and writes how long every frame took to the `logs` folder.

## 0.096 (2026-11-09)

- The mad scientist's Tesla tower has come alive: green arcs crackle from its dome into the yard, flicker and jump about, sparks lick off the ball on top, and a glow pulse climbs the coil.
- Every few seconds the charge builds to a great bolt that cracks down onto one of the lightning rods on the lab roof, with a flash, a shower of sparks and a thunderclap. You hear the tower humming and crackling as you come near.
- The dome is now a smooth riveted copper cap on a flared iron bell, with ribs and a rolled lip, instead of a faceted one.

## 0.095 (2026-11-09)

- Behind the scenes: everyone building the game now uses the same Rust version, so the automatic checks agree again.

## 0.094 (2026-11-09)

- Running down a sloping street, off a kerb or down stairs no longer flashes the falling pose: your hero keeps their feet on the ground and only falls where the ground really drops away. Jumping downhill works properly too.

## 0.093 (2026-11-09)

- Behind the scenes: the checks run before each update are much quicker, so new things reach you sooner. Nothing in the game changes.

## 0.092 (2026-11-09)

- Lift and Telekinesis no longer leave a crate floating over your head for ever: press the key again to throw it where you aim, or after 8 seconds it slips free and drops in front of you.

## 0.091 (2026-11-09)

- Tab now cycles through the villains around you: the nearest one in view first, then each press the next nearest you haven't picked yet, round and round. Villains behind you come after the ones you can see.

## 0.090 (2026-11-09)

- At the very start the window stays hidden while the graphics get ready, and appears once it can respond, so it no longer shows up frozen.

## 0.089 (2026-11-09)

- The title screen no longer freezes while the town loads: props, trees, landmarks, grass and the ground are made in the background and come in a few at a time, so the cover keeps moving and the window can be dragged.
- The hitch log also notes long stops and when the start reaches the first frame and has the town loaded.

## 0.088 (2026-11-09)

- Smoother walking and flying through town: a town block coming into view no longer costs a short stutter when it appears (it is made ready in the background now).
- The hitch log also says which of Engine's own steps (drawing, shadows, uploads) a stutter came from.

## 0.087 (2026-11-09)

- Houses with see-through walls, cars missing parts, far houses drawn over near ones: this was an old NVIDIA graphics driver. The game now shows a red note at the top right when your driver is known to do this; updating it from nvidia.com fixes it.
- The cut-open view (seeing inside buildings) is only in the debug menu now, so it can no longer be switched on by a stray key.
- The debug menu's World tab has drawing checks and GPU checks for hunting picture bugs, and the game can read settings from `env.txt` beside your profile (for testing).

## 0.086 (2026-11-09)

- Smoother play: town blocks coming into view and walking into a building no longer freeze the game for a moment (they are drawn in the background now).
- The steady little stutter twice a second in busy streets is gone (looking up the cars around you was slow).
- Cars, taxis and hover cars are made once at the start instead of the first time each one drives into view.
- The game keeps a hitch log: every stutter it notices goes into `logs/hitches.log` with what was going on, so it can be found and fixed. Send it to Arnd if the game ever stutters.

## 0.085 (2026-11-09)

- The day runs now: the game starts in the afternoon, dusk comes about ten minutes in, then night and a new morning.
- At night the windows light up one by one, each building on its own habits, and go dark again late at night.
- Damaged buildings keep their brick, stone and plaster when they break, instead of turning plain.
- Robots draw faster from afar: their parts get simpler with distance.

## 0.084 (2026-11-09)

- Hero kits in the hero creator: capes (short, classic, long, bat wing, pointed) with a
  standing or flared collar, masks (domino, bandit, cowl), belts (plain, buckle, utility belt
  with pouches) and a raised chest emblem with a symbol of your choice. Eight ready-made kits
  on the Simple tab; every colour, the emblem's size and a finish for each piece (satin,
  leather, rubber, gloss, metal) on the Detailed tab.
- Capes move: they swing as you walk, stream behind you when you run and fly, and billow in
  your heroic pose.

## 0.083 (2026-11-09)

- Traffic, people on the pavements, taxis and incidents now follow you across the whole
  city. Fly to the far side of a big city and the streets there fill with cars and
  passers-by too, instead of lying empty.
- The villain quarter's gangs and rooftop lookouts are all there even when you start far
  from it.

## 0.082 (2026-11-09)

- The deep underground has people now: mole folk camp in the Deeps, the Doctor's guards keep
  his secret lab, and Syndicate relic hunters prowl the buried ruins.

## 0.081 (2026-11-09)

- **Hero Hall** now stands near the Aether Spire: a round glass hall under a flying-saucer
  roof, with two red arches sweeping over it and a gold star on top. Taxis go there too.
- The town's own heroes wait on its plaza: Commander Starling, Atomic Annie, the Brass
  Badger, Lady Lumen and Rocket Rory. Walk up to them for tips.
- Trouble nobody answers no longer just waits: after a while one of them flies out and
  deals with it. They leave your fights to you.

## 0.080 (2026-11-09)

- The Doctor's lab is better lit: green enamel lamps hang from the ceiling, and you can see
  the coils, vats and the reactor across the hall.
- The phone kiosk that hides the lab's lift is now a proper 1950s newsstand, with a flying-saucer
  roof ringed with lights, chrome trim, lit windows full of magazines and a striped awning.

## 0.079 (2026-11-09)

- The town goes deeper. Under the streets runs the **Aether Tube**: cream and brass tubes along
  the main roads, with vaulted stations every 600 m or so (look for the red-and-gold
  pavilions with the station's name). In a station, press G and pick where to go: a capsule
  glides in and whisks you there.
- Somewhere under the dystopia, a phone kiosk on a back street hides a lift down to the
  Doctor's secret lab: Tesla coils, bubbling vats, a ray cannon, a reactor and guarded cells.
- Buried ruins of an older city lie under some districts: colonnaded streets, fallen columns,
  a giant stone head and a domed vault.
- Below it all are **the Deeps**: winding caves joining crystal grottos, giant-mushroom forests,
  glowing lakes and fossil halls, with mole camps here and there. Lifts lead down from some
  stations, the ruins, the lab and Molehaven.

## 0.078 (2026-11-09)

- Three new factions. The **mole folk** of Molehaven guard the lift down to their cavern, and
  sometimes surface in town, frightened: hold E near them to talk them down and Molehaven
  will like you better, or fight them.
- **Sky pirates** moor a patched airship over the harbour with lookouts on the quay, and raid
  shops from an airship hanging over the street, rope ladders down. Their captain leads.
- The **Iron-Masked Empire** lands in iron capsules and holds townsfolk captive. The really evil
  ones: masked legionaries with shock rifles and a gilded praetorian. They wait until your team
  is strong enough, and never jump an unknown hero.

## 0.077 (2026-11-09)

- Levels 6 to 20 now have powers to buy: eight new ones, two for each tier, each in two looks.
- Level 8: Super Speed (run at 65 km/h, Shift for over 110) and Mend (heal yourself and friends near).
- Level 12: Beam (a ray straight through a whole gang) and Vitality (your health comes back fast, even in a fight).
- Level 16: Meteor (call a strike down from the sky on your target's spot) and Invulnerable (every blow does half).
- Level 20: Nova (a huge blast all round you) and Rally (you and friends near hit harder and recharge faster).
- Keys 7, 8, 9 and 0 fire Mend, Beam, Meteor and Nova; the others work on their own. The powers window lists them by tier.
- The climb to level 20 takes about ten hours; health comes back faster at higher levels.

## 0.076 (2026-11-09)

- The title screen no longer stutters in: a comic cover with the logo slamming in shows
  straight away, and opens onto the city once it is ready.
- Uninvited guests on the title screen: a giant robot, a martian, a mad scientist, a space
  octopus, a flying saucer and a passing hero. Click them to punch them away. POW!
- Click the HEROWORLD letters to make them jump (try all nine), click the sky for comic
  words, and watch the twinkles follow your mouse.

## 0.075 (2026-11-09)

- Big cities start in seconds: setting up the traffic of a city of a million took five
  minutes, now it takes one second.

## 0.074 (2026-11-09)

- A debug menu for trying things out: Ctrl+Shift+F12 (single player). Jump to the town's
  notable places (landmarks, the villains' quarter, Molehaven, open calls), set your level,
  buy every power, change how the factions see you, start any incident near you, break
  buildings and cars, and change the time of day. A hero changed there is not saved.

## 0.073 (2026-11-09)

- R runs on by itself (autorun): steer with the mouse, A and D step aside, S or R stops. The
  mouse wheel zooms the camera now.
- A minimap in the bottom right corner. It turns with the camera, zooms out as you fly
  higher, and shows streets, houses, parks, water, landmarks, friends and radio calls. N hides it.
- The town has sound: busy streets by day, quieter ones at night, parks with birds, crowds,
  car engines and 1950s horns, hover cars humming past, sirens after trouble, your footsteps,
  the town clock, the wind when you fly.
- Background music that fits where you are: downtown jazz, old-town strings, a seaside tune
  by the water, creepy theremin in the villains' quarter, Molehaven's cave music and a
  soaring theme when you fly high.
- Punches, bolts, shields and the level-up fanfare have real sounds.

## 0.072 (2026-11-09)

- Cities are now built around you as you go, a district at a time, instead of all at once:
  houses, streets, street lamps, parked cars, trees and hedges appear ahead and are put away
  behind. Megacities start as fast as small towns and no longer fill the memory.
- Huge city blocks between the main roads are now divided by avenues into districts.
- Traffic lights stand at every junction of the main roads and avenues, crossings and T's too.
- Things you break stay broken while you are away, until they are repaired.

## 0.071 (2026-11-08)

- When a villain attacks you and you have no target yet, they become your target, so you
  can hit back straight away.

## 0.070 (2026-11-08)

- Housekeeping only: a guide to how the game plays today (powers, villains, incidents, the town,
  debug switches) is in docs/GAME_GUIDE.md. Nothing changes in the game.

## 0.069 (2026-11-08)

- Half-timbered houses in the old towns of the north and the middle: real oak beams that
  follow every floor, with posts beside the windows, studs, corner braces and framed gables,
  in dark oak, ox-blood red or soot black.
- Where such a house has its door or a shop, the ground floor stays stone, as in real old towns.

## 0.068 (2026-11-08)

- Real grass: lawns, verges and parks are now grass you can see blade by blade close up,
  swaying in the wind, with daisies and clover in the parks and wildflowers in the meadows.
- Many more trees: in back gardens, by the old town's lanes, in groves on the open greens and
  woods out in the country. Front gardens and parks get clipped hedges.
- Hedges are solid too, and the woods out in the country, and a hard enough blow still knocks
  a tree or a hedge down.

## 0.067 (2026-11-08)

- Houses get real surfaces: plaster, stucco and concrete now show their grain, stains, rain
  streaks and hairline cracks instead of looking like flat paint; brick and stone weather too.
- Every building is made of several materials: stone base courses, cast-stone sills and
  cornices, painted wooden frames on old houses, glossy enamel panels on the golden-age
  buildings, tar, gravel or green roofs on flat tops, slate, tile, zinc, shingle or thatch above.
- Age shows: old towns are worn, new quarters kept clean, the works sooty and the villain
  quarter filthy, with dirt splashed up the walls and dark streaks under the windowsills.
- Inside, floors are boards, stone or tiles by room, walls are plastered, and furniture is
  wood and cloth.

## 0.066 (2026-11-08)

- A lighting pass: the game now plays in the warm light of mid-afternoon, so houses have a sunny
  side and a shady side and throw long shadows down the street.
- Sun shadows reach much farther (500 m on High, 700 m on Ultra), so flying over town the
  houses below cast shadows too; more street lamps cast shadows at night.
- A colour grade for every hour: richer colours by day, golden at sunset, and blue moonlit
  nights where the lamps and lit windows glow warmer. The two moons are a little dimmer.
- Settings: each quality level now says what it shows.

## 0.065 (2026-11-08)

- Solid means solid: the plazas under the Aether Spire, the lighthouse and the Tesla tower are
  raised stone you climb by their new steps (the spire has steps up to its doors too), and
  statues, fountains, kiosks, trees, lamp posts, benches and parked cars stop you instead of
  letting you walk through them.
- No more houses standing in the middle of a street: cars no longer drive through buildings,
  parked cars or barricades, and turn round before the barricades of the villains' quarter.
- People on the pavement step round kiosks, benches and trees, and turn back at barricades.

## 0.064 (2026-11-08)

- Bring a building down and there are people in the rubble: the wrist radio calls it in, and
  you can dig them out and carry the hurt one to the ambulance.

## 0.063 (2026-11-08)

- Cars stop for people lying in the road: a knocked-down villain, a mugging's victim, someone hurt
  waiting for the ambulance.
- Cars no longer drive into each other at junctions: a car whose light just turned green waits for
  one that was too close to stop for its red.

## 0.062 (2026-11-08)

- HeroWorld can be downloaded ready to play for Windows: unzip and double-click heroworld.exe,
  no Rust or building needed (the release "windows-latest" on GitHub).

## 0.061 (2026-11-08)

- The walking tank has its own battle music: a brassy 1950s monster-attack march that starts when
  it stomps near you and fades when it falls.
- The game needs much less memory: townspeople and villains use lighter textures (they look the
  same), so big towns run on smaller PCs.
- The mutant alpha who leads a rampage finally looks the part: bald, darker, bigger tusks and
  blazing eyes.

## 0.060 (2026-11-08)

- If the host leaves a world opened online, the game goes on: another player takes over, and
  everyone comes back where they were.
- Hosting asks your router to let friends in by address too, and shows it beside the room code.
- A dedicated server (hw-headless) runs the same town as the game.
- Villains far from home no longer slow the world down on their way back.

## 0.059 (2026-11-08)

- The Chrome Jackets hang out on corners in the run-down streets round the Doctor's quarter. Like
  any gang on its own turf, they tell strangers to beat it, and fight if you don't.
- The street notices crime: people back away from a mugging or a robbery, run from a rampage, and
  turn to look when a gang shouts someone off its turf.
- The powers window (B) shows where you stand with each faction, from hostile to allied.

## 0.058 (2026-11-08)

- Cars drive smoothly now instead of jumping a few times a second.
- Far fewer people on the pavements, and how many depends on the place and the hour: busy shopping
  streets at midday, quiet back streets, nearly empty at night.
- People cross at the lights: every junction has a walk phase when all cars wait, and pedestrians
  stay on the pavement otherwise.
- Cars stop for you and for anyone standing in the road, and queue behind instead of driving through.
- Cars are solid: you bump into them and can stand on their roofs.
- Trouble is noticed. Near a fight, a mugging, a collapsing wall or an explosion, people run away,
  those further off stop and stare, and cars stop short of a fight or a collapse.

## 0.057 (2026-11-08)

- Nobody jumps a brand-new hero any more. Villains have their own business, and to them you're just
  another passer-by until your deeds say otherwise.
- Factions: townsfolk, the City Patrol, the Doctor's Lab, the Chrome Jackets (greasers) and the
  Velvet Syndicate (pinstriped gunsels). Each one's standing toward you starts like it is toward
  ordinary townsfolk and changes with what you do. Beat up enough Jackets and they'll come for you
  on sight, while their rivals start to like you.
- Gangs guard their turf: in the Doctor's quarter they shout a warning first, and fight if you walk
  right up or stay.
- Muggings have a victim: a pedestrian with their hands up, held up by two Chrome Jackets. The
  crooks leave you alone unless you step in, and the victim walks off once you've dealt with them.
- Robberies are the Velvet Syndicate's work now.

## 0.056 (2026-11-08)

- The robots got a full-quality makeover: smoother curves, finer rivets, brass and chrome, and
  sharper paint and rust close up.
- The walking tank now keeps to the main roads instead of wading through houses, with its legs
  tucked in to fit the street.
- New robot sounds: the tank's footfalls, cannon, alarm, servos, the core charging and
  discharging, parts blowing off and the crash when it goes down.

## 0.055 (2026-11-08)

- If HeroWorld ever crashes it leaves a report, and the title tells you where it is next time:
  send it to Arnd and it gets fixed.

## 0.054 (2026-11-08)

- Cars are lighter to draw: the same curves with fewer triangles, so busy streets cost less
  memory and frame time.

## 0.053 (2026-11-08)

- Escape opens a menu in the game: settings, the controls, and quit (no more quitting by accident).
- New settings: picture quality from Low to Ultra, "keep it smooth" at 60 fps, vertical sync,
  field of view, look speed and inverted mouse.

## 0.052 (2026-11-08)

- Car windows and bubble canopies are see-through tinted glass now, so you can see the seats,
  dashboards and steering wheels inside.

## 0.051 (2026-11-08)

- Hail a taxi and its bubble canopy swings up when it lands; hop in, it shuts, and it opens again
  at the stand to let you out.
- Wrecked cars' doors spring open in the crash.

## 0.050 (2026-11-08)

- The cruisers have a real cabin: two-tone bench seats, a padded dash with glowing dials and a
  big ivory steering wheel, seen through the glass.
- Their front doors and the bubble car's canopy are parts of their own now, ready to swing open.

## 0.049 (2026-11-08)

- Molehaven is alive: short, pale mole folk in goggles keep the market stalls, run errands from
  their mushroom houses, stroll round the glowing well and chat in the side caves.

## 0.048 (2026-11-08)

- Flying taxis and hover cars have a cabin you can see through the bubble: red leather benches,
  a padded dash with glowing dials and a steering wheel.
- The taxi's bubble canopy can tilt up and forward like a jet's to let a fare in.

## 0.047 (2026-11-08)

- Traffic lights work: red, amber and green change with the junction, and the cars obey them.
  Knock a light over and it goes dark.
- The ambulance at a rescue parks neatly along the kerb on a straight stretch, not on a corner.

## 0.046 (2026-11-08)

- Molehaven looks the part: mushroom houses with swelling stems, curled caps with pale spots
  and glowing gills, round doors in wooden frames, crystal clusters, a stone well under an iron
  arch with a lantern, and market stalls with striped, scalloped awnings.
- Lift pavilions have tapered chrome posts and a thin swept canopy with a lit edge; the pipes
  in the utility tunnels are round, with flanges at their ends.

## 0.045 (2026-11-08)

- Barricades rebuilt: concrete jersey barriers with a red and white band, striped sawhorses
  with a warning lamp, plump sandbag walls and ribbed oil drums with a fire in them.
- The news kiosk has a curved counter window, a glowing sign band and a saucer roof; the ad
  pillars are green iron with posters all round; the fountains have a moulded basin, a bowl and
  a glowing atom on a gilt stem.
- Traffic light lenses are dark glass when off, ready to show the real signal.

## 0.044 (2026-11-08)

- Street furniture up close: cast-iron lamp posts with glowing globes, atomic saucer lamps with
  spinning-atom tops, rounded traffic lights with hooded lenses, scrolled iron benches, ribbed
  bins, chrome-capped hydrants, rocket mailboxes with swept fins and turned bollards.

## 0.043 (2026-11-08)

- The cars got a full makeover: smooth curved bodies, chrome bumpers and grilles, whitewall tyres
  with spinning hubcaps, dual headlamps, tail fins and two-tone paint. Cruisers, bubble cars,
  hover cars and flying taxis now look like real golden-age machines up close.
- The ambulance is a proper 1950s coach-built ambulance with frosted windows, red crosses and
  twin bubble lights.

## 0.042 (2026-11-08)

- The barricades at the mad scientist's quarter are solid now: you can't walk through them, but
  you can smash them, and nobody bills you for it.

## 0.041 (2026-11-08)

- Near the mad scientist's quarter the town frays: graffiti on the walls, flickering and dead
  street lamps, and barricades half across every street that leads in.

## 0.040 (2026-11-08)

- The colossus is loose! Now and then the Doctor's walking tank strides out of the Tesla tower
  and the Hero Signal calls everyone. Shoot out its glowing knees to bring it down, then hit the
  Aether core under the hatch before it gets up again, angrier. Watch for its cannon shells,
  stomps and discharges, and the robo-sentries it drops. Best with friends.
- Robo-sentries guard some villain corners and break-outs: they shoot from range and their dish
  shields the villains around them. Knock the dish off first.
- Mutant alphas lead some gangs and rampages. When one crouches, get out of the way: it leaps.

## 0.039 (2026-11-08)

- Under the hood: a tidy-up of repeated code in town building. Towns come out exactly as before.

## 0.038 (2026-11-08)

- Make your own hero: New hero opens the hero creator. Pick a body, face, hair and costume in a
  few clicks, or go into the details with every slider. Roll the dice for a surprise.
- Six golden-age costumes to start from: circus strongman, mystery man, sky ace, rocket ranger,
  jungle queen and silver-screen sleuth, in any colours you like.
- Your hero strikes a pose on the title screen. Click them to change their looks.
- Friends who join see your hero as you made them.

## 0.037 (2026-11-08)

- The mad scientist's technicians keep watch from the rooftops of his quarter and shoot down
  at heroes in the street. Fly up and knock them off.

## 0.036 (2026-11-08)

- The last person out of a fire or a crash is hurt. Carry them to the ambulance waiting down
  the street (the red cross on your compass). If you get knocked down you drop them: hold E
  to pick them up again.

## 0.035 (2026-11-08)

- A new title theme: a swinging golden-age serial tune with a heroic trumpet and glockenspiel sparkles.

## 0.034 (2026-11-08)

- The Hero Signal: when mutants run riot or villains break out, a searchlight on the Aether
  Spire throws a star onto the sky above the trouble.
- A compass at the top of the screen points to every call, and M opens a map of the town.

## 0.033 (2026-11-08)

- Rescues: houses catch fire with people inside, and cars crash with people trapped. Get
  there, stand next to them and hold E to help them out, one by one. Being a guardian pays
  karma too.

## 0.032 (2026-11-08)

- Your wrist radio crackles: muggings, robberies, mutant rampages and lab breakouts break out
  around town. The radio says how far and which way ("at 3 o'clock"), and a beam of light
  stands over each one.
- Stop them for a karma bonus. Leave them too long and the crooks get away.

## 0.031 (2026-11-08)

- The mad scientist has moved in: every town has one quarter the villains hold, with his
  crackling Tesla tower in the middle. The air there is thick and green, the street lamps are
  dead or flickering and the neon is broken.
- His minions hang about on its street corners and at his gate, and they are tougher than
  anything elsewhere in town.

## 0.030 (2026-11-08)

- Junctions have traffic lights now: cars wait at red, take turns, give way to whoever got
  there first and keep out of a junction they could not leave. Queues form behind a wreck.
- Friends who join a game see the same cars in the same places as the host.

## 0.029 (2026-11-08)

- The town needs much less memory (about a fifth less at its peak), so big towns load more
  safely on smaller PCs. Faraway buildings are drawn more simply; up close nothing changes.

## 0.028 (2026-11-08)

- Cars on the move can be wrecked now: punch or blast one and it stops dead in a shower of
  sparks, dented, blackened and smoking, and the cars behind it wait in a jam. A tow truck
  you never see clears it once nobody is around. (Wrecks count as damage you caused.)
- In co-op, everyone now sees the street lamps, trees and parked cars a friend knocked over.

## 0.027 (2026-11-08)

- Karma and levels! Beating villains earns karma (more for tougher ones). Your lifetime karma
  sets your level, from 1 up to 20, and every level-up fills your health and energy with a
  burst of light and a fanfare.
- Powers: press B to open your powers. Spend karma on super jump, flight, energy bolt,
  shockwave, binding hold, force shield, and lift and throw, each in two looks (Atomic Ray or
  Arcane Bolt, Force Field or Guardian Aegis, Jet Pack or Soaring Cape, and more). Higher
  tiers open as you level; each power you own makes the next one dearer. Give one up and you
  get 90% back. Keys 1 to 6 use them.
- Flying is now something you earn: start on foot, buy Spring Heels to clear a house, and
  later take to the sky.
- New heroes pick an origin: lab accident, ancient relic, born mighty, sworn guardian or masked
  avenger. What you do (blasting, protecting, reviving friends) makes matching powers cheaper.
- Playing together, everyone fights at the host's level, so friends of any level can team up.
- Villains now walk round walls and houses to reach you instead of bumping into them.

## 0.026 (2026-11-08)

- There is a town below the town. Look for the glowing atom signs on the pavements beside the
  main roads: step into the lift under the canopy and hold Ctrl to sink down into concrete
  utility tunnels with pipes and a glowing Aether conduit along the ceiling. Jump in the lift
  to ride back up.
- Somewhere under the town lies Molehaven, the mole people's cavern: mushroom houses with
  round doors, glowing toadstools and crystals, a market round a glowing well. Its own lift
  has an amber sign, and a ramp leads there from the tunnels.

## 0.025 (2026-11-08)

- Traffic! Golden-age cars drive the streets, their spoked wheels turning, busier downtown and
  on the main roads. Hover cars and yellow-checkered flying taxis cruise in lanes over the main
  roads, at three heights, banking into the turns.
- Press G to hail a taxi: pick where to go (the town centre, the Aether Spire, the lighthouse,
  the waterfront, old villages, rooftop pads), and one drops out of the sky beside you. Walk up
  to it to get in; it climbs above the roofs, crosses the town and lets you out there. G again
  hops out on the way (you can fly, after all).
- Parked cars now face the way their side of the street drives.

## 0.024 (2026-11-08)

- The first fight: the mad scientist's minions wait down the street from where you start. Mutant
  brutes (green, huge, glowing eyes) rush you with big hooks you can see coming; ray-gun
  technicians in lab coats keep their distance and shoot.
- Tab picks the villain nearest your crosshair (again for the next one). Left mouse or 1
  punches, Q or 2 fires an energy bolt that costs energy and knocks villains flying. A target
  frame shows name, rank and level in its con colour; health and energy bars sit at the bottom.
- Blows land with sparks, beams, scorch marks, numbers, a jolt of the camera and a moment of
  hit-stop. Knocked villains tumble as ragdolls and get back up.
- Nobody dies: beaten villains lie in glowing energy cuffs until a police drone lifts them away.
  If you go down, a friend can revive you (hold E next to you), or press H and a medical drone
  flies you to hospital. Beaten groups come back after a while, bigger when friends play along.

## 0.023 (2026-11-08)

- Street props break too: punch a lamp post or a tree and it falls over the way you hit it, cars
  land on their roofs, benches, bins and kiosks get crushed. Broken street lamps go dark at night.
  A blast now hits the first lamp or car in its way. Bronze statues need a stronger hero.

## 0.022 (2026-11-08)

- Furnished interiors: lobbies with deco rugs, front desks and palms; offices with desks, banker's lamps and typewriters; flats with streamlined sofas, radio cabinets and rounded fridges; shops with stocked shelves; labs with glowing flasks and Aether coils; and a glowing Aether lift ring in every core.

## 0.021 (2026-11-08)

- The city breaks! Left mouse punches, Q fires an energy blast. Glass shatters, walls cave in,
  and knock out enough of a floor and everything above comes down, pancaking or toppling into
  a heap of rubble, with dust, sparks and scorch marks.
- How strong you are decides what you can break: a new hero gets through glass, plaster and
  brick, but concrete towers need a hero of higher level.
- Friends see the same ruins, even if they join later, and so does your saved world. Leave a
  wreck alone for ten minutes and the city's repair crews quietly put it back while nobody is
  looking.

## 0.020 (2026-11-08)

- At night the windows glow: about a third of the rooms have their lights on, shop windows most of all.

## 0.019 (2026-11-08)

- After dark the town lights up: street lamps cast warm pools of light, kiosks glow, and the Aether Spire bathes its plaza in cyan. Try it with `HW_HOUR=22`.

## 0.018 (2026-11-08)

- The town has people! Hundreds of citizens walk the pavements, wait at corners and chat, dressed for the golden age: suits and fedoras, flapper dresses and cloche hats, work clothes and caps.
- Your hero is a real person now, with proper animation: standing, walking, jogging, sprinting, jumping, falling and landing.
- Flying looks like flying: fist first and body flat at speed, standing up to climb, diving head first, banking into turns, and treading air when you hover.
- Press K to knock the people around you over (a test for now). They tumble and get back up.
- The first start downloads the people's clothes and bodies once (about 440 MB).

## 0.017 (2026-11-08)

- News kiosks with saucer roofs and glowing signs on the wide pavements, round advertising pillars in the old quarters.
- Bronze heroes on stone plinths in the parks, and the town's founding hero in front of the Aether Spire.

## 0.016 (2026-11-08)

- A title screen! HeroWorld now opens on its own town at golden hour, seen from a camera drifting round the Aether Spire while flying taxis cross the sky. The golden HEROWORLD letters swoop in with a whoosh, glint now and then, and Aether sparks dance around them.
- A heroic title theme plays as you arrive, with playful sounds on the buttons.
- Big friendly buttons: Play (or Continue), New hero (pick a name and a world number, or let it surprise you), Play with friends (host your world or join by room code), Settings (music, sounds, less motion), What's new and Quit.
- The town builds behind the title with a loading bar; press Play early and you start the moment it is ready, the camera swooping down to your hero.
- The game remembers your hero's name, your world and your sound settings.

## 0.015 (2026-11-08)

- Waterfronts: where a street meets a river or the sea it now ends in a granite quay wall with a stone kerb, iron mooring bollards, and steps down to a landing at the water.

## 0.014 (2026-11-08)

- Play with friends anywhere: a hosted world (`HW_HOST=1`) now gets a six-letter room code, shown top right. Friends join with `HW_JOIN=<code>`, no port forwarding needed: the game travels through GameHub when it has to.
- Dedicated hosts can list their world on GameHub too (`HW_ONLINE=1`).

## 0.013 (2026-11-08)

- Every town now has its Aether Spire: a gleaming finned tower on a paved plaza near the old centre, ringed with glowing Aether coils and crowned with a shining orb.
- Seaside towns have a red and white lighthouse on the shore.

## 0.012 (2026-11-07)

- Multiplayer is much leaner: friends now only get told what changed near them, so ten players fit easily on a home connection, and a lost packet no longer loses a key press.
- A stack of wooden crates waits on the street where you start. Run into it: crates tumble, roll and land on roofs and ledges like real boxes.
- When the host closes the game, friends are told why instead of freezing.
- Dedicated hosts (`hw-headless`) can keep a world save (`HW_SAVE`) and close cleanly by typing `quit`.

## 0.011 (2026-11-07)

- Chrome bumpers, glass canopies and shop windows now reflect the street around you.

## 0.010 (2026-11-07)

- Real surfaces: brick, stone, plaster and stucco walls; clay tile, slate, zinc and shingle roofs; asphalt roads, paving-slab pavements and cobbled lanes in the old towns.

## 0.009 (2026-11-07)

- Flying-taxi pads on the roofs of the taller golden-age buildings: round decks on stilts with a glowing rim, a big "T" and a red beacon, seen from across town.
- Neon signs on the facades now show from far away too, not only up close.

## 0.008 (2026-11-07)

- Housekeeping only: the plan now says where music, sounds and pictures come from.

## 0.007 (2026-11-07)

- Housekeeping only: nothing changes in the game. The plan of what comes next is in docs/MILESTONES.md.

## 0.006 (2026-11-07)

- The streets come alive: street lamps in the style of each quarter (iron lanterns in the old town, deco double globes on the grand roads, glowing atomic saucers in the new quarters).
- Golden-age cars park along the streets: finned two-tone cruisers, little bubble cars, and hover cars floating on a blue glow.
- Real trees line the avenues and fill the parks, with species that suit the region (lindens and birches up north, planes and chestnuts in the middle, palms and cypresses down south).
- Parks get fountains and benches; pavements get benches, bins, hydrants and rocket-shaped mailboxes; traffic lights stand at the big junctions.

## 0.005 (2026-11-07)

- Newer quarters are pure golden-age retro-future again: Googie and streamline houses, deco and streamline flats.
- The 19th-century extensions mix the old ways with the golden age, about half each.

## 0.004 (2026-11-07)

- Housekeeping only: nothing changes in the game.

## 0.003 (2026-11-07)

- Houses have real roofs now: tiled gables and hips, slate and zinc mansards, with chimneys and dormer windows.
- Each town builds in the old ways of its region: brick gables in the north, plastered stone and tiled roofs in the middle lands, stucco and terracotta in the south.
- Old towns, terraced streets and suburbs each have their own kinds of houses; the golden-age towers, works and labs stay as they were.

## 0.002 (2026-11-07)

- You now play in one of the new towns instead of the old city: hills, valleys, rivers and coasts, an old town at the core, newer quarters around it.
- Buildings stand on the slopes, on stone plinths where the ground falls away; roads follow the hills and cross the rivers on bridges.
- The ground and the sea stream in around you as you move, out to the horizon; rivers and lakes shine like water.
- `HW_POP` sets how many people live in the town (40000 by default); `HW_SEED` picks the town.

## 0.001 (2026-11-07)

- The game now has a version number, shown at the top right, and this "What's new" list.
- New town generator (maps only for now): towns grow from an old core along roads, rivers and coasts, shaped by hills, with walls, villages swallowed by the town, and quarters in many styles from crooked old lanes to grids, garden suburbs and superblocks.
- Buildings now line the streets of every block on the town maps: narrow deep houses in old towns, apartment rows, detached houses with gardens, towers, works.
