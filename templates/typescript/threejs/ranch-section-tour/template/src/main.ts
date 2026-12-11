import {
  BoxGeometry,
  CatmullRomCurve3,
  CircleGeometry,
  Color,
  ConeGeometry,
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

// Palette: warm clay diorama kit, one saturated accent (ranch red),
// one warning accent (used exactly once, in chapter 4), and the
// dusk-plum scan-mode inversion.
const COLOR_BG_DAY = new Color(0xf3ead9);
const COLOR_BG_SCAN = new Color(0x241228);
const COLOR_CLAY = 0xf7efe0;
const COLOR_CLAY_SHADE = 0xe2d3b8;
const COLOR_PLATE = 0xfdf8ec;
const COLOR_ACCENT = 0xc03a2b;
const COLOR_WARNING = 0xe07b2b;
const COLOR_SCAN_RIBBON = 0xffc98a;

interface ChapterCopy {
  readonly kicker: string;
  readonly headline: string;
  readonly body: string;
  readonly cta: string;
  readonly pill: string;
}

const CHAPTERS: readonly ChapterCopy[] = [
  {
    kicker: "Nice Thoughts Ranch — The Homestead",
    headline: "The brand is the record.",
    body: "Everything on the ranch starts at the homestead: the house keeps the records, the windmill does the work, and the well is where every claim about this place can be checked. Start here — the whole tour hangs off this yard.",
    cta: "Walk the network",
    pill: "The Homestead",
  },
  {
    kicker: "Chapter Two — The Network",
    headline: "Every building, one road.",
    body: "The barn, the silo, and the water tower are separate buildings with one road between them. The cart walks the road the day's work will take, and the ribbon ahead of it is intent made visible: where the ranch means to go next, drawn before it moves.",
    cta: "See it at dusk",
    pill: "The Network",
  },
  {
    kicker: "Chapter Three — The Provenance",
    headline: "Same ranch, seen at dusk.",
    body: "Provenance mode strips the clay to points and keeps only what can be verified: positions, counts, the road still glowing ahead of the ghost cart. Nothing here is decoration — if the record cannot see it, the ranch does not claim it.",
    cta: "Approach the barn gate",
    pill: "The Provenance",
  },
  {
    kicker: "Chapter Four — The Barn Gate",
    headline: "Nothing leaves unbranded.",
    body: "Every parcel leaves through the barn gate. The parcel rides the track, the brand descends, and the stamp is the last thing that happens before release. The orange crate waits beside the path — flagged, held, and never waved through.",
    cta: "Begin again",
    pill: "The Barn Gate",
  },
];

interface HotspotCopy {
  readonly label: string;
  readonly lines: readonly string[];
}

const HOTSPOTS: readonly HotspotCopy[] = [
  {
    label: "The Sails — The Work",
    lines: [
      "The sails are the work: they turn only when the wind — the day's actual conditions — turns them.",
      "What they drive is measured at the hub, not guessed from the yard.",
      "If the sails are still, the ranch is telling the truth about being still.",
    ],
  },
  {
    label: "The House — The Record",
    lines: [
      "Every record on the ranch passes through the house, where it is written down and kept.",
      "A kept record names its inputs, its method, and its moment.",
      "Unrecorded numbers are drafts; the house is where drafts end.",
    ],
  },
  {
    label: "The Well — The Check",
    lines: [
      "The well is the check: any claim about the ranch can be lowered here and verified.",
      "The check is re-derived, never remembered from last time.",
      "What cannot be checked at the well does not leave the yard.",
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
    toTarget: new Vector3(0.3, 1.7, 0),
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

/** A clay pyramid roof (four-sided cone), the kit's one roof shape. */
function pyramidRoof(radius: number, height: number): Mesh {
  const roof = shadowed(new Mesh(new ConeGeometry(radius, height, 4), clay(COLOR_CLAY_SHADE)));
  roof.rotation.y = Math.PI / 4;
  return roof;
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

interface Homestead {
  readonly group: Group;
  readonly sails: Group;
  readonly anchors: readonly Object3D[];
}

function buildHomestead(): Homestead {
  const group = new Group();
  const floor = new Mesh(new CircleGeometry(7, 48), clay(COLOR_CLAY_SHADE, 0.98));
  floor.rotation.x = -Math.PI / 2;
  floor.receiveShadow = true;
  group.add(floor);

  // The house: the record-keeper. Body, pyramid roof, chimney, door.
  const house = new Group();
  house.position.set(-1.15, 0, -0.35);
  group.add(house);
  const houseBody = shadowed(new Mesh(new BoxGeometry(1.5, 1.05, 1.15), clay(COLOR_CLAY)));
  houseBody.position.y = 0.525;
  house.add(houseBody);
  const houseRoof = pyramidRoof(1.28, 0.62);
  houseRoof.position.y = 1.36;
  houseRoof.scale.set(1.12, 1, 0.92);
  house.add(houseRoof);
  const chimney = shadowed(new Mesh(new BoxGeometry(0.18, 0.52, 0.18), clay(COLOR_CLAY_SHADE)));
  chimney.position.set(0.42, 1.5, -0.2);
  house.add(chimney);
  const door = shadowed(new Mesh(new BoxGeometry(0.36, 0.64, 0.05), clay(COLOR_CLAY_SHADE)));
  door.position.set(-0.2, 0.32, 0.6);
  house.add(door);
  const doorstep = shadowed(new Mesh(new BoxGeometry(0.6, 0.07, 0.3), clay(COLOR_PLATE)));
  doorstep.position.set(-0.2, 0.035, 0.72);
  house.add(doorstep);
  const doorAnchor = new Object3D();
  doorAnchor.position.set(-0.2, 0.85, 0.62);
  house.add(doorAnchor);

  // The windmill: the worker. Tapered tower, a four-sail rotor that
  // turns with chapter progress, and a tail vane.
  const mill = new Group();
  mill.position.set(1.4, 0, -0.25);
  group.add(mill);
  const tower = shadowed(new Mesh(new CylinderGeometry(0.07, 0.18, 2.2, 10), clay(COLOR_CLAY)));
  tower.position.y = 1.1;
  mill.add(tower);
  const head = new Group();
  head.position.set(0, 2.24, 0);
  mill.add(head);
  const hub = shadowed(new Mesh(new SphereGeometry(0.1, 18, 12), clay(COLOR_CLAY_SHADE)));
  hub.position.z = 0.16;
  head.add(hub);
  const sails = new Group();
  sails.position.z = 0.16;
  head.add(sails);
  for (let index = 0; index < 4; index += 1) {
    const bladePivot = new Group();
    bladePivot.rotation.z = (index / 4) * Math.PI * 2;
    const bladeGeometry = new BoxGeometry(0.17, 0.8, 0.03);
    bladeGeometry.translate(0, 0.48, 0);
    const blade = shadowed(new Mesh(bladeGeometry, clay(COLOR_CLAY)));
    bladePivot.add(blade);
    sails.add(bladePivot);
  }
  const tail = shadowed(new Mesh(new BoxGeometry(0.3, 0.22, 0.03), clay(COLOR_CLAY_SHADE)));
  tail.position.set(0, 0, -0.34);
  head.add(tail);
  const hubAnchor = new Object3D();
  hubAnchor.position.set(0, 0, 0.3);
  head.add(hubAnchor);

  // The well: the check. Stone ring, two posts, a tiny roof.
  const well = new Group();
  well.position.set(0.15, 0, 1.6);
  group.add(well);
  const wellRing = shadowed(new Mesh(new CylinderGeometry(0.32, 0.36, 0.42, 18), clay(COLOR_CLAY)));
  wellRing.position.y = 0.21;
  well.add(wellRing);
  for (const side of [-0.3, 0.3]) {
    const post = shadowed(new Mesh(new BoxGeometry(0.07, 0.85, 0.07), clay(COLOR_CLAY_SHADE)));
    post.position.set(side, 0.62, 0);
    well.add(post);
  }
  const wellRoof = pyramidRoof(0.52, 0.3);
  wellRoof.position.y = 1.2;
  well.add(wellRoof);
  const wellAnchor = new Object3D();
  wellAnchor.position.set(0, 1.05, 0);
  well.add(wellAnchor);

  // Yard fence posts ring the homestead.
  for (let index = 0; index < 8; index += 1) {
    const angle = (index / 8) * Math.PI * 2 + 0.2;
    const post = shadowed(new Mesh(new BoxGeometry(0.09, 0.52, 0.09), clay(COLOR_CLAY)));
    post.position.set(Math.cos(angle) * 2.4, 0.26, Math.sin(angle) * 2.4);
    group.add(post);
  }
  return { group, sails, anchors: [hubAnchor, doorAnchor, wellAnchor] };
}

interface Network {
  readonly group: Group;
  readonly routeSamples: readonly Vector3[];
  readonly route: CatmullRomCurve3;
  readonly token: Group;
}

function buildCart(): Group {
  const cart = new Group();
  const bed = shadowed(new Mesh(new BoxGeometry(0.46, 0.15, 0.32), clay(COLOR_CLAY)));
  bed.position.y = 0.3;
  cart.add(bed);
  for (const side of [-0.19, 0.19]) {
    const wheel = shadowed(
      new Mesh(new CylinderGeometry(0.12, 0.12, 0.05, 16), clay(COLOR_CLAY_SHADE)),
    );
    wheel.rotation.x = Math.PI / 2;
    wheel.position.set(0, 0.12, side);
    cart.add(wheel);
  }
  const mast = shadowed(
    new Mesh(new CylinderGeometry(0.03, 0.03, 0.34, 10), clay(COLOR_CLAY_SHADE)),
  );
  mast.position.y = 0.5;
  cart.add(mast);
  const ring = new Mesh(
    new TorusGeometry(0.13, 0.032, 12, 32),
    new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35 }),
  );
  ring.position.y = 0.72;
  cart.add(ring);
  return cart;
}

function buildNetwork(): Network {
  const group = new Group();
  group.add(groundPlane(17, 12.5));

  // The barn: the network's anchor building.
  const barn = new Group();
  barn.position.set(-4.4, 0, -2.6);
  group.add(barn);
  const barnBody = shadowed(new Mesh(new BoxGeometry(2.2, 1.5, 1.7), clay(COLOR_CLAY)));
  barnBody.position.y = 0.75;
  barn.add(barnBody);
  const barnRoof = pyramidRoof(1.85, 0.8);
  barnRoof.position.y = 1.9;
  barnRoof.scale.set(1.1, 1, 0.9);
  barn.add(barnRoof);
  const barnDoor = shadowed(new Mesh(new BoxGeometry(0.9, 1.1, 0.05), clay(COLOR_PLATE)));
  barnDoor.position.set(0, 0.55, 0.88);
  barn.add(barnDoor);

  // The silo: tall storage with a domed cap.
  const silo = new Group();
  silo.position.set(-0.6, 0, -3.1);
  group.add(silo);
  const siloBody = shadowed(new Mesh(new CylinderGeometry(0.55, 0.55, 2.6, 22), clay(COLOR_CLAY)));
  siloBody.position.y = 1.3;
  silo.add(siloBody);
  const siloCap = shadowed(
    new Mesh(
      new SphereGeometry(0.55, 22, 12, 0, Math.PI * 2, 0, Math.PI / 2),
      clay(COLOR_CLAY_SHADE),
    ),
  );
  siloCap.position.y = 2.6;
  silo.add(siloCap);

  // The water tower: tank on four legs.
  const towerGroup = new Group();
  towerGroup.position.set(3.4, 0, -2.8);
  group.add(towerGroup);
  for (const [legX, legZ] of [
    [-0.42, -0.42],
    [0.42, -0.42],
    [-0.42, 0.42],
    [0.42, 0.42],
  ] as const) {
    const leg = shadowed(new Mesh(new BoxGeometry(0.08, 1.7, 0.08), clay(COLOR_CLAY_SHADE)));
    leg.position.set(legX, 0.85, legZ);
    towerGroup.add(leg);
  }
  const tank = shadowed(new Mesh(new CylinderGeometry(0.62, 0.62, 0.95, 20), clay(COLOR_CLAY)));
  tank.position.y = 2.15;
  towerGroup.add(tank);
  const tankRoof = pyramidRoof(0.85, 0.45);
  tankRoof.position.y = 2.85;
  towerGroup.add(tankRoof);

  // A second, smaller homestead house closes the road.
  const houselet = new Group();
  houselet.position.set(5.6, 0, 0.9);
  group.add(houselet);
  const houseletBody = shadowed(new Mesh(new BoxGeometry(1.1, 0.8, 0.9), clay(COLOR_CLAY)));
  houseletBody.position.y = 0.4;
  houselet.add(houseletBody);
  const houseletRoof = pyramidRoof(0.95, 0.5);
  houseletRoof.position.y = 1.05;
  houseletRoof.scale.set(1.1, 1, 0.9);
  houselet.add(houseletRoof);

  // Front fence line with a gap where the road crosses.
  for (let index = 0; index <= 10; index += 1) {
    const x = -6 + index * 1.2;
    if (x > -0.6 && x < 0.7) {
      continue;
    }
    const post = shadowed(new Mesh(new BoxGeometry(0.09, 0.52, 0.09), clay(COLOR_CLAY)));
    post.position.set(x, 0.26, 2.6);
    group.add(post);
  }
  for (const railY of [0.3, 0.48]) {
    for (const [railX, railLength] of [
      [-3.6, 4.9],
      [3.65, 4.8],
    ] as const) {
      const rail = shadowed(new Mesh(new BoxGeometry(railLength, 0.05, 0.03), clay(COLOR_CLAY)));
      rail.position.set(railX, railY, 2.6);
      group.add(rail);
    }
  }

  const route = new CatmullRomCurve3([
    new Vector3(-7, 0.1, 2.4),
    new Vector3(-4.4, 0.1, -0.9),
    new Vector3(-0.6, 0.1, -1.5),
    new Vector3(3.4, 0.1, -1.1),
    new Vector3(5.6, 0.1, 2),
    new Vector3(7, 0.1, 3.2),
  ]);
  const token = buildCart();
  group.add(token);
  return { group, routeSamples: route.getSpacedPoints(RIBBON_SEGMENTS * 2), route, token };
}

/**
 * Scan twin of the network: every clay mesh becomes a Points cloud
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
  readonly parcel: Mesh;
  readonly brand: Group;
  readonly brandRing: Mesh;
  readonly ribbonSamples: readonly Vector3[];
}

function buildGate(): Gate {
  const group = new Group();
  group.add(groundPlane(15, 12));

  const track = shadowed(new Mesh(new BoxGeometry(1.5, 0.18, 7.6), clay(COLOR_CLAY_SHADE)));
  track.position.y = 0.32;
  group.add(track);

  for (const side of [-1.35, 1.35]) {
    const post = shadowed(new Mesh(new BoxGeometry(0.36, 2.7, 0.36), clay(COLOR_CLAY)));
    post.position.set(side, 1.35, 0);
    group.add(post);
  }
  const lintel = shadowed(new Mesh(new BoxGeometry(3.2, 0.42, 0.55), clay(COLOR_CLAY)));
  lintel.position.y = 2.9;
  group.add(lintel);

  const parcel = shadowed(new Mesh(new BoxGeometry(0.56, 0.56, 0.56), clay(COLOR_PLATE)));
  parcel.position.set(0, 0.7, 3.3);
  group.add(parcel);

  // The brand: an accent ring with its bar, descending as one group.
  const brand = new Group();
  brand.position.set(0, 3.1, 0);
  group.add(brand);
  const brandRing = new Mesh(
    new TorusGeometry(0.52, 0.06, 14, 44),
    new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35, metalness: 0.1 }),
  );
  brandRing.rotation.x = Math.PI / 2;
  brandRing.castShadow = true;
  brand.add(brandRing);
  const brandBar = new Mesh(
    new BoxGeometry(0.09, 0.09, 0.8),
    new MeshStandardMaterial({ color: COLOR_ACCENT, roughness: 0.35, metalness: 0.1 }),
  );
  brandBar.castShadow = true;
  brand.add(brandBar);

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
    parcel,
    brand,
    brandRing,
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

  const hemisphere = new HemisphereLight(0xffffff, 0xb08d57, 0.9);
  scene.add(hemisphere);
  const keyLight = new DirectionalLight(0xfff2dd, 2.0);
  keyLight.position.set(6, 9, 4);
  keyLight.castShadow = true;
  keyLight.shadow.mapSize.set(2048, 2048);
  keyLight.shadow.camera.left = -10;
  keyLight.shadow.camera.right = 10;
  keyLight.shadow.camera.top = 10;
  keyLight.shadow.camera.bottom = -10;
  scene.add(keyLight);

  const homestead = buildHomestead();
  scene.add(homestead.group);
  const network = buildNetwork();
  scene.add(network.group);
  network.token.traverse((object) => {
    object.userData.scanExclude = true;
  });
  const scanGroup = buildScanTwin(network.group);
  scanGroup.visible = false;
  scene.add(scanGroup);
  const ghostToken = new Mesh(
    new SphereGeometry(0.17, 20, 14),
    new MeshBasicMaterial({ color: COLOR_ACCENT, transparent: true, opacity: 0.55 }),
  );
  scanGroup.add(ghostToken);
  const gate = buildGate();
  scene.add(gate.group);

  const networkRibbon = createRibbon(network.group, COLOR_ACCENT);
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
  let calloutOpen = false;
  let lastSequenceIndex = -1;

  const openCallout = (index: number): void => {
    const copy = HOTSPOTS[index];
    if (copy === undefined) {
      return;
    }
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
      const anchor = homestead.anchors[index];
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

    homestead.group.visible = chapter === 0;
    const inNetwork = chapter === 1 || chapter === 2;
    network.group.visible = inNetwork && scanAmount < 0.5;
    scanGroup.visible = inNetwork && scanAmount >= 0.5;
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

    // Chapter 1: the windmill sails turn with the chapter.
    homestead.sails.rotation.z = lerp(-0.3, 1.9, easeInOutCubic(local));

    // Chapters 2-3: cart walks the road; the ribbon projects the
    // road ahead of it, growing with chapter-local progress.
    const tokenFraction = easeInOutCubic(local);
    const tokenPoint = network.route.getPoint(tokenFraction);
    network.token.position.copy(tokenPoint);
    ghostToken.position.copy(tokenPoint);
    const revealAhead = 0.35 * smoothstep(0, 0.6, local);
    const ribbonPoints = routeSlice(
      network.routeSamples,
      tokenFraction,
      Math.min(1, tokenFraction + revealAhead),
    );
    networkRibbon.update(ribbonPoints);
    scanRibbon.update(ribbonPoints);

    // Chapter 4: parcel rides through the gate; the brand descends
    // and stamps as it passes; the gate ribbon bends around the crate.
    gate.parcel.position.z = lerp(3.3, -3.3, easeInOutCubic(local));
    const descend = smoothstep(0.4, 0.55, local) * (1 - smoothstep(0.66, 0.8, local));
    gate.brand.position.y = lerp(3.1, 1.15, descend);
    const stamp = smoothstep(0.52, 0.58, local) * (1 - smoothstep(0.6, 0.72, local));
    gate.brandRing.scale.setScalar(1 + 0.18 * stamp);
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
    fadeElement.style.background = scanAmount >= 0.5 ? "#241228" : "#f3ead9";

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
    networkRibbon.dispose();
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
