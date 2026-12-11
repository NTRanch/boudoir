// Scan-mode material inversion: the same geometry, two worlds.
// Build a Points twin of the clay scene once, then swap by ramp.
import { Color, Group, Mesh, Points, PointsMaterial } from "three";

const COLOR_BG_DAY = new Color(0xf3ead9); // warm day register
const COLOR_BG_SCAN = new Color(0x241228); // dusk-plum scan register

function buildScanTwin(source: Group): Group {
  const scan = new Group();
  const material = new PointsMaterial({ color: 0xffffff, size: 0.035 });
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

// scanAmount: 0 = day, 1 = scan. Ramp it with smoothsteps around the
// chapter boundary; flip visibility at the midpoint so the swap
// reads as an inversion, not a crossfade of two scenes.
function applyScan(
  scanAmount: number,
  background: Color,
  dayGroup: Group,
  scanGroup: Group,
): void {
  background.lerpColors(COLOR_BG_DAY, COLOR_BG_SCAN, scanAmount);
  dayGroup.visible = scanAmount < 0.5;
  scanGroup.visible = scanAmount >= 0.5;
}

export { applyScan, buildScanTwin };
