#!/usr/bin/env node
// HeroWorld MetaHuman export runner.
//
// Exports game-ready MetaHuman bases (`human-f`, `human-m`), separate grooms,
// HeroWorld garments, and baked HeroWorld animation clips into local gitignored
// `assets/metahumans/`, reusing Actors' `exportMetaHumanForGame` and
// `exportMetaHumanGrooms` flow inside headless Chromium.
//
// Usage (from HeroWorld repo root):
//   node tools/metahumans/export.mjs
//   node tools/metahumans/export.mjs --presets human-f,human-m --garments core --grooms curated
//
// See tools/metahumans/README.md for options and prerequisites.

import { spawn } from "node:child_process";
import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  rmdirSync,
  statSync,
  symlinkSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import http from "node:http";
import net from "node:net";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(__dirname, "../..");

const HERO_CORE_GARMENTS = [
  "tights",
  "tank-top",
  "briefs",
  "longsleeve",
  "cuffed-boots",
  "cuffed-knee-boots",
  "biker-boots",
  "leather-boots",
  "ankle-boots",
  "leather-shoes",
  "sneakers",
  "gloves-short",
  "gloves-medium",
  "gloves-long",
  "gauntlet-gloves",
  "open-coat",
  "ga-trench-coat",
  "future-belt",
  "future-vest",
  "future-trousers",
  "future-cuffs",
  "future-mantle",
  "future-shorts",
  "future-bolero",
  "suit-tie",
  "suit-female",
  "blouse-pencil-skirt",
  "wool-pants",
  "jacket-jeans",
  "worksuit",
  "skirt",
  "shift-dress",
  "fedora",
  "dark-glasses",
  "round-glasses",
];

const EXTRA_CITIZEN_CLIPS = ["walk formal", "talk", "interact", "arms folded", "dance"];

// Iconic curated grooms per base (all IDs come from config.json's curated lists).
const CURATED_GROOMS = {
  f: {
    hair: [
      "Hair_S_Pixie",
      "Hair_S_SweptUp",
      "Hair_S_LowPonytail",
      "Hair_S_Updo",
      "Hair_S_AfroFade",
      "Hair_M_BobStraight",
      "Hair_M_BobBangs",
      "Hair_M_BobCurly",
      "Hair_M_Layered",
      "Hair_L_Straight",
      "Hair_L_AfroCurly",
    ],
    eyebrows: ["Eyebrows_M_Natural", "Eyebrows_M_SlightArch", "Eyebrows_M_Thin"],
    beard: [],
    mustache: [],
  },
  m: {
    hair: [
      "Hair_S_Clean",
      "Hair_S_SlickBack",
      "Hair_S_SideSweptFringe",
      "Hair_S_BrushCut",
      "Hair_S_Casual",
      "Hair_S_AfroFade",
      "Hair_M_Layered",
      "Hair_L_Straight",
    ],
    eyebrows: ["Eyebrows_M_Natural", "Eyebrows_M_Thick", "Eyebrows_M_FlatThick"],
    beard: ["Beard_S_Full", "Beard_L_Full", "Goatee_M_Pointed"],
    mustache: ["Mustache_S_PencilThin", "Mustache_L_Handlebar", "Mustache_S_Full"],
  },
};

const MIME = {
  ".json": "application/json; charset=utf-8",
  ".bin": "application/octet-stream",
  ".glb": "model/gltf-binary",
  ".gltf": "model/gltf+json",
  ".webp": "image/webp",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".ktx2": "image/ktx2",
  ".txt": "text/plain; charset=utf-8",
};

function parseArgs(argv) {
  const opts = {
    config: resolve(__dirname, "config.json"),
    out: resolve(REPO_ROOT, "assets/metahumans"),
    privateAssets: null,
    actors: null,
    packs: null,
    presets: ["human-f", "human-m"],
    garments: "core",
    grooms: "curated",
    clips: "default",
    samples: 300,
    batchSize: 8,
    bakeSkin: true,
    verbose: false,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const next = () => {
      if (i + 1 >= argv.length) throw new Error(`Missing value for ${a}`);
      return argv[++i];
    };
    if (a === "--config") opts.config = resolve(next());
    else if (a === "--out") opts.out = resolve(next());
    else if (a === "--private-assets") opts.privateAssets = resolve(next());
    else if (a === "--actors") opts.actors = resolve(next());
    else if (a === "--packs") opts.packs = resolve(next());
    else if (a === "--presets") opts.presets = next().split(",").filter(Boolean);
    else if (a === "--garments") opts.garments = next();
    else if (a === "--grooms") opts.grooms = next();
    else if (a === "--clips") opts.clips = next();
    else if (a === "--samples") opts.samples = Number(next());
    else if (a === "--batch-size") opts.batchSize = Math.max(1, Number(next()));
    else if (a === "--no-bake") opts.bakeSkin = false;
    else if (a === "--verbose") opts.verbose = true;
    else if (a === "--help" || a === "-h") {
      console.log(`Usage: node tools/metahumans/export.mjs [options]

Options:
  --config <path>          Path to config.json (default: tools/metahumans/config.json)
  --out <dir>              Output directory (default: assets/metahumans)
  --private-assets <dir>   PrivateAssets/metahuman directory
  --actors <dir>           Actors repo checkout directory
  --packs <dir>            Actors unpacked packs directory (default: assets/packs)
  --presets <list>         Comma-separated presets (default: human-f,human-m)
  --garments <mode>        core | all | comma-separated IDs (default: core)
  --grooms <mode>          curated | all (default: curated)
  --clips <mode>           default | coreUnion | all | comma-separated names (default: default)
  --samples <N>            Face population samples (default: 300)
  --batch-size <N>         Garments worn per batch (default: 8)
  --no-bake                Skip baking skin textures
  --verbose                Forward browser console logs
`);
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  return opts;
}

function findFreePort() {
  return new Promise((res, rej) => {
    const srv = net.createServer();
    srv.unref();
    srv.on("error", rej);
    srv.listen(0, "127.0.0.1", () => {
      const { port } = srv.address();
      srv.close(() => res(port));
    });
  });
}

function startStaticServer(rootDir) {
  return new Promise((res, rej) => {
    const rootReal = resolve(rootDir);
    const server = http.createServer((req, resp) => {
      resp.setHeader("Access-Control-Allow-Origin", "*");
      resp.setHeader("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS");
      resp.setHeader("Access-Control-Allow-Headers", "*");
      if (req.method === "OPTIONS") {
        resp.writeHead(204);
        resp.end();
        return;
      }
      if (req.method !== "GET" && req.method !== "HEAD") {
        resp.writeHead(405);
        resp.end();
        return;
      }
      const rawUrl = (req.url ?? "/").split("?")[0];
      const rel = decodeURIComponent(rawUrl).replace(/^\/+/, "");
      const filePath = resolve(rootReal, rel);
      if (!filePath.startsWith(rootReal)) {
        resp.writeHead(403);
        resp.end("Forbidden");
        return;
      }
      try {
        const st = statSync(filePath);
        if (!st.isFile()) {
          resp.writeHead(404);
          resp.end("Not found");
          return;
        }
        const mime = MIME[extname(filePath).toLowerCase()] ?? "application/octet-stream";
        resp.writeHead(200, { "Content-Type": mime, "Content-Length": st.size });
        if (req.method === "HEAD") {
          resp.end();
          return;
        }
        resp.end(readFileSync(filePath));
      } catch {
        resp.writeHead(404);
        resp.end("Not found");
      }
    });
    server.on("error", rej);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      res({ server, url: `http://127.0.0.1:${port}` });
    });
  });
}

async function waitForHttp(url, timeoutMs = 30000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const r = await fetch(url);
      if (r.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`Timed out waiting for ${url}`);
}

function findChromiumExecutable() {
  if (process.env.CHROMIUM_PATH && existsSync(process.env.CHROMIUM_PATH)) {
    return process.env.CHROMIUM_PATH;
  }
  const browsersRoot = process.env.PLAYWRIGHT_BROWSERS_PATH || "/opt/ms-playwright";
  if (existsSync(browsersRoot)) {
    const entries = readdirSync(browsersRoot)
      .filter((d) => d.startsWith("chromium-"))
      .sort()
      .reverse();
    for (const d of entries) {
      for (const rel of ["chrome-linux64/chrome", "chrome-linux/chrome"]) {
        const p = join(browsersRoot, d, rel);
        if (existsSync(p)) return p;
      }
    }
  }
  if (existsSync("/opt/pw-browsers/chromium")) return "/opt/pw-browsers/chromium";
  return undefined;
}

function resolveClips(config, mode) {
  const uniq = (a) => [...new Set(a)];
  if (mode === "default") return uniq([...config.clips.hero, ...EXTRA_CITIZEN_CLIPS]);
  if (mode === "coreUnion") return uniq(config.clips.coreUnion);
  if (mode === "all") return uniq([...config.clips.coreUnion, ...config.clips.heroTransitions]);
  return uniq(mode.split(",").map((s) => s.trim()).filter(Boolean));
}

function resolveGarments(config, mode) {
  const uniq = (a) => [...new Set(a)];
  const presetsExpanded = Object.values(config.garments.heroCostumePresets ?? {}).flat();
  if (mode === "core") {
    return uniq([...HERO_CORE_GARMENTS, ...presetsExpanded]);
  }
  if (mode === "all") {
    return uniq([
      ...(config.garments.era ?? []),
      ...(config.garments.heroExtra ?? []),
      ...presetsExpanded,
      ...(config.garments.npcAndVillain ?? []),
      ...(config.garments.goldenAgeBonus ?? []),
    ]);
  }
  return uniq(mode.split(",").map((s) => s.trim()).filter(Boolean));
}

function resolveGrooms(config, mode, gender) {
  const cfgGrooms = config.grooms ?? {};
  const available = {
    hair: new Set(cfgGrooms.hair ?? []),
    eyebrows: new Set(cfgGrooms.eyebrows ?? []),
    beard: new Set(cfgGrooms.beard ?? []),
    mustache: new Set(cfgGrooms.mustache ?? []),
  };
  if (mode === "all") {
    return {
      hair: [...available.hair],
      eyebrows: [...available.eyebrows],
      beard: gender === "m" ? [...available.beard] : [],
      mustache: gender === "m" ? [...available.mustache] : [],
    };
  }
  const pick = CURATED_GROOMS[gender] ?? CURATED_GROOMS.f;
  return {
    hair: pick.hair.filter((g) => available.hair.has(g)),
    eyebrows: pick.eyebrows.filter((g) => available.eyebrows.has(g)),
    beard: pick.beard.filter((g) => available.beard.has(g)),
    mustache: pick.mustache.filter((g) => available.mustache.has(g)),
  };
}

function chunk(arr, size) {
  const out = [];
  for (let i = 0; i < arr.length; i += size) out.push(arr.slice(i, i + size));
  return out;
}

const b64 = (s) => Buffer.from(s, "base64");
const MB = (n) => `${(n / 1e6).toFixed(2)} MB`;
const TO_B64 = `(buf) => { let s = ""; const u = new Uint8Array(buf); for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000)); return btoa(s); }`;

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const config = JSON.parse(readFileSync(opts.config, "utf8"));
  const privateAssetsDir = opts.privateAssets ?? resolve(REPO_ROOT, config.paths.privateAssetsDir);
  const actorsDir = opts.actors ?? resolve(REPO_ROOT, config.paths.actorsRepoDir);
  const packsDir = opts.packs ?? resolve(REPO_ROOT, config.paths.packsDir);

  if (!existsSync(join(privateAssetsDir, "index.json"))) {
    throw new Error(`PrivateAssets metahuman dir not found or missing index.json: ${privateAssetsDir}`);
  }
  if (!existsSync(join(packsDir, "human/manifest.json"))) {
    throw new Error(`Actors human pack not found: ${join(packsDir, "human/manifest.json")}`);
  }
  const pwEntry = join(actorsDir, "node_modules/playwright-core/index.mjs");
  if (!existsSync(pwEntry)) {
    throw new Error(`playwright-core not installed in ${actorsDir}. Run npm ci in ${actorsDir} first.`);
  }
  const viteBin = join(actorsDir, "node_modules/.bin/vite");
  if (!existsSync(viteBin)) {
    throw new Error(`vite not installed in ${actorsDir}. Run npm ci in ${actorsDir} first.`);
  }

  const { chromium } = await import(pathToFileURL(pwEntry).href);

  const clipList = resolveClips(config, opts.clips);
  const garmentList = resolveGarments(config, opts.garments);
  console.log(`HeroWorld MetaHuman export`);
  console.log(`  Output:   ${opts.out}`);
  console.log(`  Source:   ${privateAssetsDir}`);
  console.log(`  Actors:   ${actorsDir}`);
  console.log(`  Packs:    ${packsDir}`);
  console.log(`  Presets:  ${opts.presets.join(", ")}`);
  console.log(`  Clips:    ${clipList.length} (${clipList.join(", ")})`);
  console.log(`  Garments: ${garmentList.length} (${opts.garments})`);

  // Ensure Actors viewer public/packs points to packsDir temporarily (restored in finally).
  const viewerDir = join(actorsDir, "apps/viewer");
  const publicDir = join(viewerDir, "public");
  const publicPacksLink = join(publicDir, "packs");
  let createdPublicDir = false;
  let createdPacksLink = false;
  if (!existsSync(publicPacksLink)) {
    if (!existsSync(publicDir)) {
      mkdirSync(publicDir, { recursive: true });
      createdPublicDir = true;
    }
    symlinkSync(packsDir, publicPacksLink);
    createdPacksLink = true;
  }

  // Stage vendor/assetgenerator/packages/stage as a real directory inside Actors
  // (a symlink outside Actors makes Vite resolve `three/tsl` relative to AssetGenerator
  // instead of Actors/node_modules). Cleaned up on exit if created here.
  const vendorAgDir = join(actorsDir, "vendor/assetgenerator");
  const vendorAgPkgs = join(vendorAgDir, "packages");
  const vendorAgStage = join(vendorAgPkgs, "stage");
  const siblingAgStage = resolve(REPO_ROOT, "../AssetGenerator/packages/stage");
  let createdVendorPkgs = false;
  if (!existsSync(vendorAgStage) && existsSync(siblingAgStage)) {
    mkdirSync(vendorAgPkgs, { recursive: true });
    cpSync(siblingAgStage, vendorAgStage, { recursive: true });
    createdVendorPkgs = true;
  }

  let staticSrv = null;
  let viteProc = null;
  let browser = null;

  const cleanup = async () => {
    if (browser) {
      await browser.close().catch(() => {});
      browser = null;
    }
    if (viteProc && !viteProc.killed) {
      viteProc.kill("SIGTERM");
      await new Promise((r) => setTimeout(r, 400));
      if (!viteProc.killed) viteProc.kill("SIGKILL");
      viteProc = null;
    }
    if (staticSrv) {
      await new Promise((r) => staticSrv.close(() => r()));
      staticSrv = null;
    }
    if (createdPacksLink) {
      try {
        if (lstatSync(publicPacksLink).isSymbolicLink() && readlinkSync(publicPacksLink) === packsDir) {
          unlinkSync(publicPacksLink);
        }
      } catch {
        // ignore
      }
      createdPacksLink = false;
    }
    if (createdPublicDir) {
      try {
        rmdirSync(publicDir);
      } catch {
        // ignore if non-empty
      }
      createdPublicDir = false;
    }
    if (createdVendorPkgs) {
      try {
        rmSync(vendorAgPkgs, { recursive: true, force: true });
      } catch {
        // ignore
      }
      createdVendorPkgs = false;
    }
  };

  const onSignal = async (sig) => {
    console.error(`\nCaught ${sig}, shutting down...`);
    await cleanup();
    process.exit(130);
  };
  process.once("SIGINT", () => void onSignal("SIGINT"));
  process.once("SIGTERM", () => void onSignal("SIGTERM"));

  try {
    // 1. Start PrivateAssets static CORS HTTP server
    const srv = await startStaticServer(privateAssetsDir);
    staticSrv = srv.server;
    const mhBaseUrl = `${srv.url}/`;

    // 2. Start Vite dev server for Actors viewer
    const vitePort = await findFreePort();
    const viteUrl = `http://127.0.0.1:${vitePort}`;
    viteProc = spawn(viteBin, ["--host", "127.0.0.1", "--port", String(vitePort), "--strictPort"], {
      cwd: viewerDir,
      stdio: opts.verbose ? "inherit" : ["ignore", "pipe", "pipe"],
      env: { ...process.env },
    });
    let viteStderr = "";
    if (viteProc.stderr) {
      viteProc.stderr.on("data", (d) => {
        viteStderr += d.toString();
      });
    }
    await waitForHttp(`${viteUrl}/metahuman.html`, 30000).catch((e) => {
      throw new Error(`${e.message}\nVite stderr:\n${viteStderr}`);
    });
    console.log(`  Servers:  Vite ${viteUrl}, MetaHuman ${mhBaseUrl}`);

    // 3. Launch headless Chromium
    const executablePath = findChromiumExecutable();
    console.log(`  Chromium: ${executablePath ?? "(playwright default)"}`);
    browser = await chromium.launch({
      executablePath,
      args: [
        "--use-gl=angle",
        "--use-angle=swiftshader",
        "--enable-unsafe-swiftshader",
        "--ignore-gpu-blocklist",
      ],
    });

    mkdirSync(opts.out, { recursive: true });
    const manifestPresets = [];
    const actorsRoot = actorsDir.replace(/\/$/, "");
    const pageUrl = `${viteUrl}/metahuman.html?base=${encodeURIComponent(mhBaseUrl)}&outfit=0`;

    for (const presetId of opts.presets) {
      const m = presetId.match(/^([a-z]+)-(f|m)$/);
      if (!m) throw new Error(`Preset id must be <people>-<f|m> (got "${presetId}")`);
      const [, people, kind] = m;
      const presetRelDir = `presets/${presetId}`;
      const presetDir = join(opts.out, presetRelDir);
      const garmentsDir = join(presetDir, "garments");
      const groomsRootDir = join(presetDir, "grooms");
      mkdirSync(garmentsDir, { recursive: true });
      for (const slot of ["hair", "eyebrows", "beard", "mustache"]) {
        mkdirSync(join(groomsRootDir, slot), { recursive: true });
      }

      const page = await browser.newPage({ viewport: { width: 640, height: 640 } });
      let fatalBootError = null;
      page.on("pageerror", (e) => {
        console.error(`[${presetId} pageerror]`, e.message);
        if (!fatalBootError) fatalBootError = e.message;
      });
      page.on("response", (resp) => {
        if (resp.status() >= 500) {
          const msg = `HTTP ${resp.status()} ${resp.url()}`;
          console.error(`[${presetId} servererror]`, msg);
          if (!fatalBootError) fatalBootError = msg;
        }
      });
      if (opts.verbose) page.on("console", (msg) => console.log(`[${presetId} console]`, msg.text()));

      const t0 = Date.now();
      await page.goto(pageUrl);
      await Promise.race([
        page.waitForFunction(() => window.metahuman?.mh && window.metahuman.runtime, null, { timeout: 180000 }),
        new Promise((_, rej) => {
          const iv = setInterval(() => {
            if (fatalBootError) {
              clearInterval(iv);
              rej(new Error(`Viewer boot failed: ${fatalBootError}\nVite stderr:\n${viteStderr.slice(-2000)}`));
            }
          }, 500);
          iv.unref();
        }),
      ]);

      // 4. Create the human-f / human-m base using the exact Actors mh-peoples.mjs recipe
      const made = await page.evaluate(
        async ({ actorsRoot, people, kind, samples, bakeSkin }) => {
          const human = await import(`/@fs${actorsRoot}/packages/human/src/index.ts`);
          window.__export = await import(`/@fs${actorsRoot}/packages/three/src/metahumanExport.ts`);
          const { mh: old, set, stage } = window.metahuman;
          let s = [...`${people}-${kind}`].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);
          const r = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296;
          const woman = kind === "f";
          const masc = woman ? 1.0 : -1.1;
          const settings = { race: people, race2: null, mix: 0.5, size: 0.5 };
          const look = human.randomMetaHumanRaceLook(settings, r, woman);
          const style = human.RACE_STYLES[people];

          const values = [];
          for (let i = 0; i < samples; i++) values.push(set.simpleValues(set.attractiveFace(r, masc)));
          const names = set.simpleSliders.map((x) => x.name);
          const mean = Object.fromEntries(
            names.map((n) => [n, values.reduce((a, v) => a + (v[n] ?? 0), 0) / values.length]),
          );
          const face = set.withSimple(set.attractiveFace(r, masc), mean);
          const population = { mean: {}, sd: {}, min: {}, max: {} };
          for (const n of names) {
            const d = values.map((v) => (v[n] ?? 0) - mean[n]);
            population.mean[n] = 0;
            population.sd[n] = Math.sqrt(d.reduce((a, x) => a + x * x, 0) / d.length);
            population.min[n] = Math.min(...d);
            population.max[n] = Math.max(...d);
          }

          const height = woman ? 167 : 181;
          const body = {
            "Masculine/Feminine": masc,
            Height: height,
            Inseam: height * 0.475,
            Fat: -0.3,
            Muscularity: woman ? 0.1 : 0.7,
          };
          const smooth = set.skinLibrary.filter((t) => t.wrinkles === undefined || t.wrinkles < 0.35);
          const pick = (a) => a[Math.floor(r() * a.length)];
          const spec = {
            face,
            body,
            race: people === "human" ? undefined : human.metaHumanRace(settings, woman),
            skin: smooth.length ? { texture: pick(smooth).id, ...look.skin } : undefined,
            eyes: {
              iris: pick(set.eyeLibrary)?.id,
              colour: look.eyes.colour,
              glow: look.eyes.glow,
              pupil: look.eyes.pupil,
            },
            outfit: false,
          };
          const mh = await old.constructor.create(set, spec);
          const parts = {
            ...(look.parts ?? {
              seed: r(),
              scale: 1,
              horns: "none",
              hornSize: 0,
              hornColor: [0.78, 0.74, 0.64],
              tusks: 0,
              tail: "none",
              tailLength: 0,
              beard: "none",
            }),
            hair: "none",
          };
          mh.setParts((b) => human.buildParts(b, parts));
          old.object.visible = false;
          window.__mhRemove?.();
          window.__mhRemove = stage.add({ object: mh.object, update: (dt) => mh.update(dt) });
          mh.setOutfit(false);
          window.metahuman.mh = mh;

          const measure = () => {
            mh.stop();
            mh.object.updateMatrixWorld(true);
            let lo = Infinity;
            let hi = -Infinity;
            mh.object.traverse((o) => {
              if (!o.isMesh || !/^(head|skin_body)$/.test([].concat(o.material)[0]?.name)) return;
              const P = o.geometry.getAttribute("position");
              const e = o.matrixWorld.elements;
              for (let i = 0; i < P.count; i++) {
                const y = e[1] * P.getX(i) + e[5] * P.getY(i) + e[9] * P.getZ(i) + e[13];
                lo = Math.min(lo, y);
                hi = Math.max(hi, y);
              }
            });
            return hi - lo;
          };
          if (people === "human") {
            for (let k = 0; k < 3; k++) {
              const now = measure();
              if (Math.abs(now * 100 - height) < 0.5) break;
              const h = mh.body.Height * (height / (now * 100));
              mh.setBody({ Height: h, Inseam: h * 0.475 });
            }
          }
          spec.body = { ...mh.body };
          const measuredHeight = measure();
          window.__base = { mh, look, hairColour: look.hair };
          window.__bakeSkin = bakeSkin;
          return {
            look,
            population,
            face,
            spec: { ...spec, parts },
            height: measuredHeight,
            beardChance: style.beardChance[woman ? 1 : 0],
            style: { skin: style.skin, hair: style.hair, eyes: style.eyes },
            availableGrooms: set.hairLibrary.map((g) => g.groom),
          };
        },
        { actorsRoot, people, kind, samples: opts.samples, bakeSkin: opts.bakeSkin },
      );
      console.log(`\n[${presetId}] base created in ${((Date.now() - t0) / 1000).toFixed(1)}s (${made.height.toFixed(3)} m)`);

      // 5. Export character.glb with nothing worn (so skin is un-shrunk) + clips + 22 face morphs
      const charRes = await page.evaluate(
        async ({ clipList, TO_B64 }) => {
          const { runtime } = window.metahuman;
          const { mh } = window.__base;
          await mh.wear(runtime, []);
          for (const k of ["hair", "eyebrows", "beard", "mustache"]) await mh.setHair(k, null);
          const list = [];
          for (const name of clipList) {
            list.push({ name, clip: await runtime.loadClip(name) });
          }
          const out = await window.__export.exportMetaHumanForGame(mh, {
            clips: list,
            character: true,
            faceMorphs: true,
            grooms: "separate",
            bakeSkin: window.__bakeSkin,
          });
          const enc = eval(TO_B64);
          return {
            character: enc(out.character),
            joints: out.joints,
            morphs: out.morphs,
          };
        },
        { clipList, TO_B64 },
      );
      const charBuf = b64(charRes.character);
      writeFileSync(join(presetDir, "character.glb"), charBuf);
      console.log(
        `[${presetId}] character.glb ${MB(charBuf.length)}, ${charRes.joints.length} joints, ${charRes.morphs.length} morphs, ${clipList.length} clips (${((Date.now() - t0) / 1000).toFixed(1)}s)`,
      );

      // 6. Export HeroWorld garments in batches
      const exportedGarments = [];
      const doneGarments = new Set();
      const garmentBatches = chunk(garmentList, opts.batchSize);
      for (let bi = 0; bi < garmentBatches.length; bi++) {
        const batch = garmentBatches[bi];
        const batchRes = await page.evaluate(
          async ({ batch, TO_B64 }) => {
            const { runtime } = window.metahuman;
            const { mh } = window.__base;
            const valid = batch.filter((n) => runtime.manifest.meshes.some((m) => m.name === n));
            await mh.wear(runtime, valid);
            for (let i = 0; i < 100; i++) {
              let ok = true;
              mh.object.traverse((o) => {
                if (o.isMesh) {
                  for (const m of [].concat(o.material)) {
                    if (m.map && !m.map.image) ok = false;
                  }
                }
              });
              if (ok) break;
              await new Promise((res) => setTimeout(res, 100));
            }
            const out = await window.__export.exportMetaHumanForGame(mh, {
              clips: [],
              character: false,
              faceMorphs: false,
              grooms: "separate",
              bakeSkin: false,
            });
            const enc = eval(TO_B64);
            return out.garments.map((g) => ({ id: g.id, glb: enc(g.glb), info: g.info }));
          },
          { batch, TO_B64 },
        );
        for (const f of batchRes) {
          if (doneGarments.has(f.id)) continue;
          doneGarments.add(f.id);
          const buf = b64(f.glb);
          writeFileSync(join(garmentsDir, `${f.id}.glb`), buf);
          writeFileSync(join(garmentsDir, `${f.id}.json`), JSON.stringify(f.info) + "\n");
          exportedGarments.push(f.id);
        }
        console.log(
          `[${presetId}] garment batch ${bi + 1}/${garmentBatches.length}: ${exportedGarments.length}/${garmentList.length} (${((Date.now() - t0) / 1000).toFixed(1)}s)`,
        );
      }

      // 7. Export grooms in slot-paired batches (1 hair + 1 eyebrows + 1 beard + 1 mustache per pass)
      await page.evaluate(async () => {
        const { mh } = window.__base;
        await mh.wear(window.metahuman.runtime, []);
        for (const k of ["hair", "eyebrows", "beard", "mustache"]) await mh.setHair(k, null);
      });

      const haveGrooms = new Set(made.availableGrooms);
      const wantedGrooms = resolveGrooms(config, opts.grooms, kind);
      for (const slot of ["hair", "eyebrows", "beard", "mustache"]) {
        wantedGrooms[slot] = wantedGrooms[slot].filter((g) => haveGrooms.has(g));
      }
      const maxSlots = Math.max(
        wantedGrooms.hair.length,
        wantedGrooms.eyebrows.length,
        wantedGrooms.beard.length,
        wantedGrooms.mustache.length,
      );
      const exportedHairMeta = [];
      const exportedGroomsByKind = { hair: [], eyebrows: [], beard: [], mustache: [] };
      const seenGrooms = new Set();

      for (let i = 0; i < maxSlots; i++) {
        const slotBatch = {};
        for (const slot of ["hair", "eyebrows", "beard", "mustache"]) {
          slotBatch[slot] = wantedGrooms[slot][i] ?? null;
        }
        const groomRes = await page.evaluate(
          async ({ slotBatch, TO_B64 }) => {
            const { mh, hairColour } = window.__base;
            for (const slot of ["hair", "eyebrows", "beard", "mustache"]) {
              const g = slotBatch[slot];
              if (g) {
                await mh.setHair(slot, {
                  groom: g,
                  melanin: 0.5,
                  redness: 0.2,
                  white: 0,
                  roughness: 0.4,
                  dye: hairColour,
                });
              } else {
                await mh.setHair(slot, null);
              }
            }
            const out = await window.__export.exportMetaHumanGrooms(mh, { faceMorphs: true });
            const enc = eval(TO_B64);
            return out.map((x) => ({ kind: x.kind, groom: x.groom, glb: enc(x.glb) }));
          },
          { slotBatch, TO_B64 },
        );
        for (const g of groomRes) {
          const key = `${g.kind}/${g.groom}`;
          if (seenGrooms.has(key)) continue;
          seenGrooms.add(key);
          const relFile = `grooms/${g.kind}/${g.groom}.glb`;
          const buf = b64(g.glb);
          writeFileSync(join(presetDir, relFile), buf);
          exportedGroomsByKind[g.kind].push(g.groom);
          exportedHairMeta.push({ id: g.groom, kind: g.kind, file: relFile, material: g.kind });
        }
        console.log(
          `[${presetId}] groom pass ${i + 1}/${maxSlots}: ${exportedHairMeta.length} grooms (${((Date.now() - t0) / 1000).toFixed(1)}s)`,
        );
      }

      // 8. Write presets/<id>/look.json (same schema as Actors mh-peoples.mjs)
      const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
      const hex = (rgb) =>
        "#" +
        rgb
          .map((x) => Math.round(Math.max(0, Math.min(1, x)) * 255).toString(16).padStart(2, "0"))
          .join("");
      const rgbOf = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
      const lum = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
      const held = (c) => c.map((x) => x * Math.min(1, 0.7 / Math.max(lum(c), 1e-3)));
      const skinPalette = [...made.style.skin]
        .sort((a, b) => b[1] - a[1])
        .map(([c]) => (made.look.skin.tint ? held(c) : c));
      const targetLum = 0.83 - ((made.look.skin.tone - 0.05) / 0.9) * 0.64;
      const baked = made.look.skin.tint
        ? rgbOf(made.look.skin.tint)
        : skinPalette.reduce((best, c) =>
            Math.abs(lum(c) - targetLum) < Math.abs(lum(best) - targetLum) ? c : best,
          );
      const ratio3 = (c, base) =>
        c.map((x, i) => Math.round((lin(x) / Math.max(lin(base[i]), 1e-4)) * 1000) / 1000);
      const faceMorphs = charRes.morphs.filter((n) => n.startsWith("face:"));
      const pickFirst = (k) => exportedHairMeta.find((h) => h.kind === k)?.id ?? "";
      const beardFirst =
        exportedHairMeta.find((h) => h.kind === "beard" || h.kind === "mustache")?.id ?? "";

      const lookJson = {
        people,
        body: kind,
        height_m: Math.round(made.height * 1000) / 1000,
        face: faceMorphs.map((morph) => {
          const slider = morph.slice(5);
          const p = made.population;
          const r3 = (x) => Math.round(x * 1000) / 1000;
          return {
            slider,
            morph,
            mean: r3(p.mean[slider]),
            sd: r3(p.sd[slider]),
            min: r3(p.min[slider]),
            max: r3(p.max[slider]),
          };
        }),
        expressions: charRes.morphs.filter((n) => !n.startsWith("face:")),
        hair: exportedHairMeta.map(({ id, kind: k, file }) => ({ id, kind: k, file })),
        default: {
          hair: pickFirst("hair"),
          eyebrows: pickFirst("eyebrows"),
          beard: made.beardChance >= 0.5 ? beardFirst : "",
        },
        colours: {
          skin: hex(baked),
          hair: made.look.hair,
          eyes: made.look.eyes.colour,
        },
        materials: {
          skin: ["skin_body", "head"],
          hair: [...new Set(exportedHairMeta.map((h) => h.material))],
          iris: ["eyeL", "eyeR"],
        },
        palettes: {
          skin: skinPalette.map((c) => ({ colour: hex(c), factor: ratio3(c, baked) })),
          hair: [...made.style.hair]
            .sort((a, b) => b[1] - a[1])
            .map(([c]) => ({ colour: hex(c), factor: ratio3(c, rgbOf(made.look.hair)) })),
          iris: [...made.style.eyes]
            .sort((a, b) => b[1] - a[1])
            .map(([c]) => ({ colour: hex(c), factor: ratio3(c, rgbOf(made.look.eyes.colour)) })),
        },
        pattern: made.look.skin.pattern,
        spec: made.spec,
      };
      writeFileSync(join(presetDir, "look.json"), JSON.stringify(lookJson, null, 2) + "\n");

      manifestPresets.push({
        id: presetId,
        gender: kind,
        label: kind === "f" ? "MetaHuman (Female)" : "MetaHuman (Male)",
        character: `${presetRelDir}/character.glb`,
        look: `${presetRelDir}/look.json`,
        garmentsDir: `${presetRelDir}/garments`,
        groomsDir: `${presetRelDir}/grooms`,
        garments: exportedGarments,
        grooms: exportedGroomsByKind,
      });

      console.log(
        `[${presetId}] complete in ${((Date.now() - t0) / 1000).toFixed(1)}s: ${exportedGarments.length} garments, ${exportedHairMeta.length} grooms`,
      );
      await page.close();
    }

    // 9. Write top-level manifest.json (merging any already-exported complete presets on disk)
    const byId = new Map(manifestPresets.map((p) => [p.id, p]));
    const presetsParent = join(opts.out, "presets");
    if (existsSync(presetsParent)) {
      for (const id of readdirSync(presetsParent).sort()) {
        if (byId.has(id)) continue;
        const m = id.match(/^([a-z]+)-(f|m)$/);
        if (!m) continue;
        const pDir = join(presetsParent, id);
        if (!existsSync(join(pDir, "character.glb")) || !existsSync(join(pDir, "look.json"))) continue;
        const gDir = join(pDir, "garments");
        const garments = existsSync(gDir)
          ? readdirSync(gDir)
              .filter((f) => f.endsWith(".glb"))
              .map((f) => f.slice(0, -4))
              .sort()
          : [];
        const grooms = { hair: [], eyebrows: [], beard: [], mustache: [] };
        for (const slot of ["hair", "eyebrows", "beard", "mustache"]) {
          const sDir = join(pDir, "grooms", slot);
          if (existsSync(sDir)) {
            grooms[slot] = readdirSync(sDir)
              .filter((f) => f.endsWith(".glb"))
              .map((f) => f.slice(0, -4))
              .sort();
          }
        }
        const kind = m[2];
        byId.set(id, {
          id,
          gender: kind,
          label: kind === "f" ? "MetaHuman (Female)" : "MetaHuman (Male)",
          character: `presets/${id}/character.glb`,
          look: `presets/${id}/look.json`,
          garmentsDir: `presets/${id}/garments`,
          groomsDir: `presets/${id}/grooms`,
          garments,
          grooms,
        });
      }
    }
    const orderedPresets = [...byId.values()].sort((a, b) => a.id.localeCompare(b.id));
    const manifest = {
      version: 1,
      clips: clipList,
      presets: orderedPresets,
    };
    const manifestPath = join(opts.out, "manifest.json");
    writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + "\n");
    console.log(`\nWrote ${manifestPath} (${orderedPresets.map((p) => p.id).join(", ")})`);
  } finally {
    await cleanup();
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
