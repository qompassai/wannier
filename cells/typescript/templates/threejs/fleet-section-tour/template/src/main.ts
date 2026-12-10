import {
  BoxGeometry,
  CatmullRomCurve3,
  CircleGeometry,
  Color,
  CylinderGeometry,
  DirectionalLight,
  Fog,
  Group,
  HemisphereLight,
  type Material,
  Mesh,
  MeshBasicMaterial,
  MeshStandardMaterial,
  Object3D,
  PCFSoftShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  Points,
  PointsMaterial,
  Scene,
  SphereGeometry,
  TorusGeometry,
  TubeGeometry,
  Vector3,
  WebGLRenderer,
} from "three";
import {
  CHAPTER_COUNT,
  chapterIndexAt,
  chapterLocalAt,
  chapterStartAt,
  clamp,
  easeInOutCubic,
  lerp,
  smoothstep,
} from "./tour-math";

// Bounded tour contract: every numeric domain is named and clamped.
const FOV_DEGREES = 42;
const NEAR_PLANE = 0.1;
const FAR_PLANE = 120;
const PIXEL_RATIO_MAX = 2;
const DELTA_SECONDS_MAX = 0.05;
const TOUR_SECONDS = 24;
const LOOP_FADE_START = 0.97;
const BOUNDARY_FADE_WIDTH = 0.03;
const WHEEL_PROGRESS_PER_PIXEL = 0.0004;
const AUTOPLAY_RESUME_MS = 5000;
const TWEEN_MS = 800;
const RIBBON_RADIUS = 0.045;
const RIBBON_SEGMENTS = 40;
const RIBBON_REBUILD_EPSILON = 0.004;
const SCAN_POINT_SIZE = 0.035;
const HOTSPOT_COUNT = 3;

// Palette: clay diorama kit, one saturated accent, one warning accent
// (used exactly once, in chapter 4), and the scan-mode inversion.
const COLOR_BG_DAY = new Color(0xe8edf5);
const COLOR_BG_SCAN = new Color(0x04122e);
const COLOR_CLAY = 0xeef1f6;
const COLOR_CLAY_SHADE = 0xd7dee9;
const COLOR_PLATE = 0xf8fafc;
const COLOR_ACCENT = 0x2b50e0;
const COLOR_WARNING = 0xe07b2b;
const COLOR_SCAN_RIBBON = 0x7fd8ff;

interface ChapterCopy {
  readonly kicker: string;
  readonly headline: string;
  readonly body: string;
  readonly cta: string;
  readonly pill: string;
}

const CHAPTERS: readonly ChapterCopy[] = [
  {
    kicker: "Qompass AI — The Fleet at Work",
    headline: "Every ship, counted.",
    body: "The medallion is the fleet's seal of record: one needle, one hub, one rim. Before a hull moves, the census reads it, the seal binds it, and the live surface shows it. Start here — everything else in this tour hangs off this instrument.",
    cta: "See the harbour",
    pill: "The Medallion",
  },
  {
    kicker: "Chapter Two — The Harbour",
    headline: "Fourteen hulls, one harbour.",
    body: "The fleet at rest is a grid of clay and nameplates. A token walks the route the day's work will take, and the ribbon ahead of it is intent made visible: where the fleet means to go next, drawn before it moves.",
    cta: "Enter scan mode",
    pill: "The Harbour",
  },
  {
    kicker: "Chapter Three — The Census",
    headline: "Same harbour, seen honestly.",
    body: "Scan mode strips the clay to points and keeps only what can be verified: positions, counts, the route still glowing ahead of the ghost token. Nothing here is decoration — if the census cannot see it, the fleet does not claim it.",
    cta: "Approach the gate",
    pill: "The Census",
  },
  {
    kicker: "Chapter Four — The Gate",
    headline: "Nothing ships unsealed.",
    body: "Every artefact leaves through one gate. The document rides the conveyor, the seal descends, and the stamp is the last thing that happens before release. The orange crate waits beside the path — flagged, held, and never waved through.",
    cta: "Begin again",
    pill: "The Gate",
  },
];

interface HotspotCopy {
  readonly label: string;
  readonly lines: readonly string[];
}

const HOTSPOTS: readonly HotspotCopy[] = [
  {
    label: "The Needle — Live Surface",
    lines: [
      "The needle is the live surface: it moves only when the fleet's state does.",
      "What it points at is the current verdict, not a cached one.",
      "If the needle is still, the fleet is telling the truth about being still.",
    ],
  },
  {
    label: "The Hub — The Seal",
    lines: [
      "Every reading passes through the hub, where the seal binds it.",
      "A sealed reading names its inputs, its method, and its moment.",
      "Unsealed numbers are drafts; the hub is where drafts end.",
    ],
  },
  {
    label: "The Rim — The Census",
    lines: [
      "The rim is the census boundary: inside it, everything is counted.",
      "The count is re-derived, never remembered from last time.",
      "What crosses the rim uncounted does not join the fleet.",
    ],
  },
];

interface CameraKey {
  readonly fromPos: Vector3;
  readonly toPos: Vector3;
  readonly fromTarget: Vector3;
  readonly toTarget: Vector3;
}

const CAMERA_KEYS: readonly CameraKey[] = [
  {
    fromPos: new Vector3(4.6, 2.6, 5.6),
    toPos: new Vector3(0.5, 1.85, 1.2),
    fromTarget: new Vector3(0, 1.2, 0),
    toTarget: new Vector3(0.05, 1.78, 0),
  },
  {
    fromPos: new Vector3(-7.5, 3.2, 6.5),
    toPos: new Vector3(0, 9.5, 7.5),
    fromTarget: new Vector3(0, 0.8, 0),
    toTarget: new Vector3(0, 0, 0),
  },
  {
    fromPos: new Vector3(-6.5, 4.2, 7.5),
    toPos: new Vector3(2.5, 8.5, 6),
    fromTarget: new Vector3(0, 0.6, 0),
    toTarget: new Vector3(0, 0, 0),
  },
  {
    fromPos: new Vector3(5.2, 3.6, 6.4),
    toPos: new Vector3(2.1, 1.5, 3.6),
    fromTarget: new Vector3(0, 1.1, 0),
    toTarget: new Vector3(0, 0.9, 0.4),
  },
];

function requireElement(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (element === null) {
    throw new Error(`Missing required element #${id}`);
  }
  return element;
}

function showError(errorElement: HTMLElement, error: unknown): void {
  const message = error instanceof Error ? error.message : "Unknown startup error";
  errorElement.textContent = `Failed to start the tour: ${message}`;
  errorElement.hidden = false;
  document.documentElement.dataset.threeError = "true";
}

function clay(color: number, roughness = 0.9): MeshStandardMaterial {
  return new MeshStandardMaterial({ color, roughness, metalness: 0.02 });
}

function shadowed(mesh: Mesh): Mesh {
  mesh.castShadow = true;
  mesh.receiveShadow = true;
  return mesh;
}

function groundPlane(width: number, depth: number): Mesh {
  const ground = new Mesh(new PlaneGeometry(width, depth), clay(COLOR_CLAY_SHADE, 0.98));
  ground.rotation.x = -Math.PI / 2;
  ground.receiveShadow = true;
  return ground;
}

interface Ribbon {
  readonly update: (points: readonly Vector3[]) => void;
  readonly dispose: () => void;
}

/**
 * The intent ribbon: a tube rebuilt whenever its revealed point set
 * changes by more than RIBBON_REBUILD_EPSILON of the full path.
 * Callers pass the currently revealed prefix/segment of a route.
 */
function createRibbon(parent: Group, color: number): Ribbon {
  let mesh: Mesh | null = null;
  let lastCount = -1;
  const material = new MeshBasicMaterial({ color });
  const update = (points: readonly Vector3[]): void => {
    if (points.length < 2) {
      if (mesh !== null) {
        mesh.visible = false;
      }
      return;
    }
    if (
      Math.abs(points.length - lastCount) < RIBBON_REBUILD_EPSILON * RIBBON_SEGMENTS &&
      mesh !== null
    ) {
      mesh.visible = true;
      return;
    }
    lastCount = points.length;
    const curve = new CatmullRomCurve3([...points]);
    const geometry = new TubeGeometry(curve, RIBBON_SEGMENTS, RIBBON_RADIUS, 8, false);
    if (mesh === null) {
      mesh = new Mesh(geometry, material);
      parent.add(mesh);
    } else {
      mesh.geometry.dispose();
      mesh.geometry = geometry;
    }
    mesh.visible = true;
  };
  const dispose = (): void => {
    if (mesh !== null) {
      mesh.geometry.dispose();
      parent.remove(mesh);
    }
    material.dispose();
  };
  return { update, dispose };
}

/** Slice of a sampled route between two fractions, inclusive. */
function routeSlice(samples: readonly Vector3[], from: number, to: number): Vector3[] {
  const last = samples.length - 1;
  const startIndex = clamp(Math.floor(from * last), 0, last);
  const endIndex = clamp(Math.ceil(to * last), 0, last);
  const slice: Vector3[] = [];
  for (let index = startIndex; index <= endIndex; index += 1) {
    const point = samples[index];
    if (point !== undefined) {
      slice.push(point.clone());
    }
  }
  return slice;
}

interface Medallion {
  readonly group: Group;
  readonly needle: Mesh;
  readonly anchors: readonly Object3D[];
}

function buildMedallion(): Medallion {
  const group = new Group();
  const floor = new Mesh(new CircleGeometry(7, 48), clay(COLOR_CLAY_SHADE, 0.98));
  floor.rotation.x = -Math.PI / 2;
  floor.receiveShadow = true;
  group.add(floor);

  const plinth = shadowed(new Mesh(new CylinderGeometry(1.15, 1.32, 0.3, 40), clay(COLOR_CLAY)));
  plinth.position.y = 0.15;
  group.add(plinth);

  const stand = shadowed(
    new Mesh(new CylinderGeometry(0.09, 0.13, 1.15, 20), clay(COLOR_CLAY_SHADE)),
  );
  stand.position.y = 0.87;
  group.add(stand);

  const medallion = new Group();
  medallion.position.y = 1.78;
  group.add(medallion);

  const rim = shadowed(new Mesh(new TorusGeometry(0.58, 0.07, 18, 56), clay(COLOR_CLAY)));
  medallion.add(rim);

  const hub = shadowed(new Mesh(new SphereGeometry(0.14, 24, 18), clay(COLOR_CLAY_SHADE)));
  medallion.add(hub);

  const needleGeometry = new BoxGeometry(0.055, 0.92, 0.055);
  needleGeometry.translate(0, 0.3, 0);
  const needle = new Mesh(
    needleGeometry,
    new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35, metalness: 0.1 }),
  );
  needle.castShadow = true;
  medallion.add(needle);

  const needleTip = new Object3D();
  needleTip.position.set(0, 0.78, 0);
  needle.add(needleTip);
  const hubAnchor = new Object3D();
  medallion.add(hubAnchor);
  const rimAnchor = new Object3D();
  rimAnchor.position.set(0.58, 0.1, 0);
  medallion.add(rimAnchor);

  for (let index = 0; index < 8; index += 1) {
    const angle = (index / 8) * Math.PI * 2;
    const block = shadowed(new Mesh(new BoxGeometry(0.3, 0.22, 0.3), clay(COLOR_CLAY)));
    block.position.set(Math.cos(angle) * 2.1, 0.11, Math.sin(angle) * 2.1);
    block.rotation.y = -angle;
    group.add(block);
  }
  return { group, needle, anchors: [needleTip, hubAnchor, rimAnchor] };
}

const HARBOUR_BLOCKS: readonly (readonly [number, number, number])[] = [
  [-5.5, -3.5, 1.1],
  [-3.4, -3.8, 1.9],
  [-1.2, -3.4, 0.8],
  [1.2, -3.7, 2.4],
  [3.6, -3.5, 1.4],
  [5.6, -3.8, 2.0],
  [-5.6, -0.6, 2.2],
  [-3.3, -0.9, 1.0],
  [-0.9, -0.5, 1.7],
  [1.5, -0.8, 0.9],
  [3.8, -0.6, 2.6],
  [5.7, -0.9, 1.2],
  [-4.2, 2.2, 1.5],
  [0.4, 2.4, 2.1],
];

interface Harbour {
  readonly group: Group;
  readonly routeSamples: readonly Vector3[];
  readonly route: CatmullRomCurve3;
  readonly token: Group;
}

function buildToken(accent: boolean): Group {
  const token = new Group();
  const base = shadowed(new Mesh(new CylinderGeometry(0.22, 0.26, 0.14, 24), clay(COLOR_CLAY)));
  base.position.y = 0.07;
  token.add(base);
  const ring = new Mesh(
    new TorusGeometry(0.15, 0.035, 12, 32),
    accent
      ? new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35 })
      : clay(COLOR_CLAY_SHADE),
  );
  ring.position.y = 0.32;
  token.add(ring);
  const mast = shadowed(
    new Mesh(new CylinderGeometry(0.03, 0.03, 0.3, 10), clay(COLOR_CLAY_SHADE)),
  );
  mast.position.y = 0.2;
  token.add(mast);
  return token;
}

function buildHarbour(): Harbour {
  const group = new Group();
  group.add(groundPlane(17, 12.5));

  for (const [x, z, height] of HARBOUR_BLOCKS) {
    const block = shadowed(new Mesh(new BoxGeometry(1.15, height, 1.15), clay(COLOR_CLAY)));
    block.position.set(x, height / 2, z);
    group.add(block);
    const plate = shadowed(new Mesh(new BoxGeometry(1.25, 0.14, 0.34), clay(COLOR_PLATE)));
    plate.position.set(x, 0.07, z + 0.78);
    group.add(plate);
  }

  const visit = (index: number): Vector3 => {
    const entry = HARBOUR_BLOCKS[index];
    if (entry === undefined) {
      return new Vector3();
    }
    return new Vector3(entry[0], entry[2] + 0.55, entry[1] + 0.4);
  };
  const route = new CatmullRomCurve3([
    new Vector3(-7.2, 1.1, 3.4),
    visit(1),
    visit(8),
    visit(10),
    visit(13),
    new Vector3(6.8, 1.5, 4.2),
  ]);
  const token = buildToken(true);
  group.add(token);
  return { group, routeSamples: route.getSpacedPoints(RIBBON_SEGMENTS * 2), route, token };
}

/**
 * Scan twin of the harbour: every clay mesh becomes a Points cloud
 * sampled from its own geometry, at the same transform. Built once,
 * up front — scan mode is a material inversion, not a rebuild.
 */
function buildScanTwin(source: Group): Group {
  const scan = new Group();
  const material = new PointsMaterial({ color: 0xffffff, size: SCAN_POINT_SIZE });
  source.traverse((object) => {
    if (object instanceof Mesh && object.userData.scanExclude !== true) {
      const points = new Points(object.geometry, material);
      points.position.copy(object.position);
      points.rotation.copy(object.rotation);
      points.scale.copy(object.scale);
      scan.add(points);
    }
  });
  return scan;
}

interface Gate {
  readonly group: Group;
  readonly documentCube: Mesh;
  readonly sealRing: Mesh;
  readonly ribbonSamples: readonly Vector3[];
}

function buildGate(): Gate {
  const group = new Group();
  group.add(groundPlane(15, 12));

  const conveyor = shadowed(new Mesh(new BoxGeometry(1.5, 0.18, 7.6), clay(COLOR_CLAY_SHADE)));
  conveyor.position.y = 0.32;
  group.add(conveyor);

  for (const side of [-1.35, 1.35]) {
    const post = shadowed(new Mesh(new BoxGeometry(0.36, 2.7, 0.36), clay(COLOR_CLAY)));
    post.position.set(side, 1.35, 0);
    group.add(post);
  }
  const lintel = shadowed(new Mesh(new BoxGeometry(3.2, 0.42, 0.55), clay(COLOR_CLAY)));
  lintel.position.y = 2.9;
  group.add(lintel);

  const documentCube = shadowed(new Mesh(new BoxGeometry(0.56, 0.56, 0.56), clay(COLOR_PLATE)));
  documentCube.position.set(0, 0.7, 3.3);
  group.add(documentCube);

  const sealRing = new Mesh(
    new TorusGeometry(0.52, 0.06, 14, 44),
    new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35, metalness: 0.1 }),
  );
  sealRing.rotation.x = Math.PI / 2;
  sealRing.position.set(0, 3.1, 0);
  sealRing.castShadow = true;
  group.add(sealRing);

  // The single warning accent in the whole tour: one held crate.
  const crate = shadowed(
    new Mesh(
      new BoxGeometry(0.72, 0.72, 0.72),
      new MeshStandardMaterial({ color: COLOR_WARNING, roughness: 0.7 }),
    ),
  );
  crate.position.set(1.75, 0.36, 1.5);
  crate.rotation.y = 0.4;
  group.add(crate);

  const ribbonCurve = new CatmullRomCurve3([
    new Vector3(0, 0.85, 3.6),
    new Vector3(0, 0.85, 0.7),
    new Vector3(0.9, 0.8, 1.1),
    new Vector3(2.45, 0.8, 1.65),
    new Vector3(2.5, 0.8, 0.55),
    new Vector3(1.4, 0.8, -0.6),
  ]);
  return {
    group,
    documentCube,
    sealRing,
    ribbonSamples: ribbonCurve.getSpacedPoints(RIBBON_SEGMENTS * 2),
  };
}

interface TourHandles {
  readonly dispose: () => void;
}

interface TourWindow extends Window {
  __setProgress?: (progress: number) => void;
}

function createTour(container: HTMLElement, status: HTMLElement): TourHandles {
  const renderer = new WebGLRenderer({ antialias: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, PIXEL_RATIO_MAX));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFSoftShadowMap;
  container.appendChild(renderer.domElement);

  const scene = new Scene();
  const background = new Color();
  background.copy(COLOR_BG_DAY);
  scene.background = background;
  scene.fog = new Fog(COLOR_BG_DAY, 18, 42);

  const camera = new PerspectiveCamera(FOV_DEGREES, 1, NEAR_PLANE, FAR_PLANE);

  const hemisphere = new HemisphereLight(0xffffff, 0x8fa3c7, 0.9);
  scene.add(hemisphere);
  const keyLight = new DirectionalLight(0xffffff, 2.0);
  keyLight.position.set(6, 9, 4);
  keyLight.castShadow = true;
  keyLight.shadow.mapSize.set(2048, 2048);
  keyLight.shadow.camera.left = -10;
  keyLight.shadow.camera.right = 10;
  keyLight.shadow.camera.top = 10;
  keyLight.shadow.camera.bottom = -10;
  scene.add(keyLight);

  const medallion = buildMedallion();
  scene.add(medallion.group);
  const harbour = buildHarbour();
  scene.add(harbour.group);
  harbour.token.traverse((object) => {
    object.userData.scanExclude = true;
  });
  const scanGroup = buildScanTwin(harbour.group);
  scanGroup.visible = false;
  scene.add(scanGroup);
  const ghostToken = new Mesh(
    new SphereGeometry(0.17, 20, 14),
    new MeshBasicMaterial({ color: COLOR_ACCENT, transparent: true, opacity: 0.55 }),
  );
  scanGroup.add(ghostToken);
  const gate = buildGate();
  scene.add(gate.group);

  const harbourRibbon = createRibbon(harbour.group, COLOR_ACCENT);
  const scanRibbon = createRibbon(scanGroup, COLOR_SCAN_RIBBON);
  const gateRibbon = createRibbon(gate.group, COLOR_ACCENT);

  // DOM annotation layer.
  const typeColumn = requireElement("typecol");
  const kickerElement = requireElement("kicker");
  const headlineElement = requireElement("headline");
  const bodyElement = requireElement("body");
  const columnCta = requireElement("cta");
  const primaryCta = requireElement("primary-cta");
  const fadeElement = requireElement("fade");
  const callout = requireElement("callout");
  const calloutLabel = requireElement("callout-label");
  const calloutBody = requireElement("callout-body");
  const pillElements: HTMLElement[] = [];
  for (let index = 0; index < CHAPTER_COUNT; index += 1) {
    pillElements.push(requireElement(`pill-${index}`));
  }
  const hotspotButtons: HTMLElement[] = [];
  for (let index = 0; index < HOTSPOT_COUNT; index += 1) {
    hotspotButtons.push(requireElement(`hotspot-${index}`));
  }

  let progress = 0;
  let lastChapter = -1;
  let activeHotspot = -1;
  let calloutOpen = false;
  let lastSequenceIndex = -1;

  const openCallout = (index: number): void => {
    const copy = HOTSPOTS[index];
    if (copy === undefined) {
      return;
    }
    activeHotspot = index;
    calloutLabel.textContent = copy.label;
    calloutBody.textContent = copy.lines.join(" ");
    callout.hidden = false;
    calloutOpen = true;
    for (let i = 0; i < HOTSPOT_COUNT; i += 1) {
      hotspotButtons[i]?.classList.toggle("active", i === index);
    }
  };
  const closeCallout = (): void => {
    callout.hidden = true;
    calloutOpen = false;
    activeHotspot = -1;
    for (const button of hotspotButtons) {
      button.classList.remove("active");
    }
  };
  requireElement("callout-close").addEventListener("click", closeCallout);
  for (let index = 0; index < HOTSPOT_COUNT; index += 1) {
    hotspotButtons[index]?.addEventListener("click", () => openCallout(index));
  }

  const setChapterCopy = (chapter: number): void => {
    const copy = CHAPTERS[chapter];
    if (copy === undefined) {
      return;
    }
    kickerElement.textContent = copy.kicker;
    headlineElement.textContent = copy.headline;
    bodyElement.textContent = copy.body;
    columnCta.textContent = copy.cta;
    primaryCta.textContent = copy.cta;
    for (let index = 0; index < CHAPTER_COUNT; index += 1) {
      pillElements[index]?.classList.toggle("active", index === chapter);
    }
    typeColumn.classList.remove("swap");
    void typeColumn.offsetWidth;
    typeColumn.classList.add("swap");
    if (chapter !== 0) {
      closeCallout();
      lastSequenceIndex = -1;
    }
  };

  const projected = new Vector3();
  const projectHotspots = (chapter: number, local: number): void => {
    const width = container.clientWidth;
    const height = container.clientHeight;
    const sequenceIndex = Math.min(HOTSPOT_COUNT - 1, Math.floor(local * HOTSPOT_COUNT));
    if (chapter === 0 && sequenceIndex !== lastSequenceIndex) {
      lastSequenceIndex = sequenceIndex;
      if (!calloutOpen) {
        openCallout(sequenceIndex);
      }
    }
    for (let index = 0; index < HOTSPOT_COUNT; index += 1) {
      const button = hotspotButtons[index];
      const anchor = medallion.anchors[index];
      if (button === undefined || anchor === undefined) {
        continue;
      }
      if (chapter !== 0) {
        button.hidden = true;
        continue;
      }
      projected.setFromMatrixPosition(anchor.matrixWorld).project(camera);
      if (projected.z > 1) {
        button.hidden = true;
        continue;
      }
      button.hidden = false;
      button.style.left = `${((projected.x * 0.5 + 0.5) * width).toFixed(1)}px`;
      button.style.top = `${((-projected.y * 0.5 + 0.5) * height).toFixed(1)}px`;
    }
  };

  const applyState = (p: number): void => {
    progress = clamp(p, 0, 1);
    const chapter = chapterIndexAt(progress);
    const local = chapterLocalAt(progress);
    if (chapter !== lastChapter) {
      lastChapter = chapter;
      setChapterCopy(chapter);
    }

    // Scan inversion: ramps in across the chapter 2 -> 3 boundary and
    // back out across 3 -> 4. Same geometry, two material worlds.
    const scanAmount = smoothstep(0.47, 0.53, progress) * (1 - smoothstep(0.72, 0.78, progress));
    background.lerpColors(COLOR_BG_DAY, COLOR_BG_SCAN, scanAmount);
    scene.fog?.color.copy(background);

    medallion.group.visible = chapter === 0;
    const inHarbour = chapter === 1 || chapter === 2;
    harbour.group.visible = inHarbour && scanAmount < 0.5;
    scanGroup.visible = inHarbour && scanAmount >= 0.5;
    gate.group.visible = chapter === 3;
    pillElements[2]?.classList.toggle("scan", scanAmount >= 0.5);
    document.body.classList.toggle("scan", scanAmount >= 0.5);

    const key = CAMERA_KEYS[chapter] ?? CAMERA_KEYS[0];
    if (key !== undefined) {
      const eased = smoothstep(0, 1, local);
      camera.position.lerpVectors(key.fromPos, key.toPos, eased);
      projected.lerpVectors(key.fromTarget, key.toTarget, eased);
      camera.lookAt(projected);
    }

    // Chapter 1: the needle sweeps its dial.
    medallion.needle.rotation.z = lerp(0.95, -0.95, easeInOutCubic(local));

    // Chapters 2-3: token walks the route; the ribbon projects the
    // route ahead of it, growing with chapter-local progress.
    const tokenFraction = easeInOutCubic(local);
    const tokenPoint = harbour.route.getPoint(tokenFraction);
    harbour.token.position.copy(tokenPoint);
    ghostToken.position.copy(tokenPoint);
    const revealAhead = 0.35 * smoothstep(0, 0.6, local);
    const ribbonPoints = routeSlice(
      harbour.routeSamples,
      tokenFraction,
      Math.min(1, tokenFraction + revealAhead),
    );
    harbourRibbon.update(ribbonPoints);
    scanRibbon.update(ribbonPoints);

    // Chapter 4: document rides through the gate; the seal descends
    // and stamps as it passes; the gate ribbon bends around the crate.
    gate.documentCube.position.z = lerp(3.3, -3.3, easeInOutCubic(local));
    const descend = smoothstep(0.4, 0.55, local) * (1 - smoothstep(0.66, 0.8, local));
    gate.sealRing.position.y = lerp(3.1, 1.15, descend);
    const stamp = smoothstep(0.52, 0.58, local) * (1 - smoothstep(0.6, 0.72, local));
    gate.sealRing.scale.setScalar(1 + 0.18 * stamp);
    gateRibbon.update(routeSlice(gate.ribbonSamples, 0, smoothstep(0.08, 0.9, local)));

    // Fade-through-background at chapter boundaries, and the loop
    // fade: the last LOOP_FADE_START..1 of progress fades to the
    // background so the sequence can restart on its first frame.
    let fade = 0;
    for (const boundary of [0.25, 0.5, 0.75]) {
      fade = Math.max(fade, 1 - smoothstep(0, BOUNDARY_FADE_WIDTH, Math.abs(progress - boundary)));
    }
    if (progress > LOOP_FADE_START) {
      fade = Math.max(fade, (progress - LOOP_FADE_START) / (1 - LOOP_FADE_START));
    }
    fadeElement.style.opacity = fade.toFixed(3);
    fadeElement.style.background = scanAmount >= 0.5 ? "#04122e" : "#e8edf5";

    projectHotspots(chapter, local);
  };

  const resize = (): void => {
    const width = container.clientWidth;
    const height = container.clientHeight;
    if (width <= 0 || height <= 0) {
      return;
    }
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    renderer.setSize(width, height, false);
  };
  resize();
  window.addEventListener("resize", resize);

  // Progress drivers: autoplay, wheel scrub, eased chapter jumps —
  // all feed the single applyState(progress) path.
  const renderMode = window.location.search.includes("render");
  let tween: { readonly from: number; readonly to: number; readonly startedAt: number } | null =
    null;
  let pausedUntilMs = 0;
  const jumpToChapter = (index: number): void => {
    const target = chapterStartAt(clamp(index, 0, CHAPTER_COUNT - 1));
    tween = { from: progress, to: target, startedAt: performance.now() };
  };
  const stepChapter = (direction: number): void => {
    const current = chapterIndexAt(progress);
    jumpToChapter((current + direction + CHAPTER_COUNT) % CHAPTER_COUNT);
  };
  requireElement("prev").addEventListener("click", () => stepChapter(-1));
  requireElement("next").addEventListener("click", () => stepChapter(1));
  columnCta.addEventListener("click", () => stepChapter(1));
  primaryCta.addEventListener("click", () => stepChapter(1));
  for (let index = 0; index < CHAPTER_COUNT; index += 1) {
    pillElements[index]?.addEventListener("click", () => jumpToChapter(index));
  }
  const onWheel = (event: WheelEvent): void => {
    tween = null;
    pausedUntilMs = performance.now() + AUTOPLAY_RESUME_MS;
    progress = clamp(progress + event.deltaY * WHEEL_PROGRESS_PER_PIXEL, 0, 0.999);
    applyState(progress);
  };
  window.addEventListener("wheel", onWheel, { passive: true });

  applyState(0);

  let firstFrameRendered = false;
  const renderFrame = (): void => {
    renderer.render(scene, camera);
    if (!firstFrameRendered) {
      firstFrameRendered = true;
      document.documentElement.dataset.threeReady = "true";
      status.textContent = "Tour ready.";
    }
  };

  if (renderMode) {
    // Deterministic render hook: state is a pure function of the
    // supplied progress; one synchronous frame per call.
    const tourWindow = window as unknown as TourWindow;
    tourWindow.__setProgress = (value: number): void => {
      applyState(value);
      renderFrame();
    };
    renderFrame();
  } else {
    const clock = { last: performance.now() };
    renderer.setAnimationLoop(() => {
      const now = performance.now();
      const deltaSeconds = Math.min((now - clock.last) / 1000, DELTA_SECONDS_MAX);
      clock.last = now;
      if (tween !== null) {
        const t = clamp((now - tween.startedAt) / TWEEN_MS, 0, 1);
        progress = lerp(tween.from, tween.to, easeInOutCubic(t));
        if (t >= 1) {
          tween = null;
        }
        applyState(progress);
      } else if (now >= pausedUntilMs) {
        progress = (progress + deltaSeconds / TOUR_SECONDS) % 1;
        applyState(progress);
      }
      renderFrame();
    });
  }

  const dispose = (): void => {
    renderer.setAnimationLoop(null);
    window.removeEventListener("resize", resize);
    window.removeEventListener("wheel", onWheel);
    harbourRibbon.dispose();
    scanRibbon.dispose();
    gateRibbon.dispose();
    scene.traverse((object) => {
      if (object instanceof Mesh || object instanceof Points) {
        object.geometry.dispose();
        const material: Material | Material[] = object.material;
        if (Array.isArray(material)) {
          for (const entry of material) {
            entry.dispose();
          }
        } else {
          material.dispose();
        }
      }
    });
    renderer.dispose();
    renderer.domElement.remove();
  };
  return { dispose };
}

function main(): void {
  const container = requireElement("app");
  const status = requireElement("status");
  const errorElement = requireElement("error");
  try {
    const handles = createTour(container, status);
    window.addEventListener("pagehide", () => handles.dispose(), { once: true });
  } catch (error) {
    status.textContent = "Startup failed.";
    showError(errorElement, error);
  }
}

main();
