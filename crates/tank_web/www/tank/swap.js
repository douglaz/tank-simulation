import { Box3, Ray, Vector3 } from 'three';

// Picks a mesh's level of detail: by distance in the picture, the simplest for shadows and reflections.
// Between the lens and a watched shrimp it picks the material that leaves the shrimp free.
const NEAR = 3.2;
// From here a small shrimp fills the picture, and so do the things beside and behind it.
const CLOSE = [0.7, 1.4];
const [ray, room, hit] = [new Ray(), new Box3(), new Vector3()];

export class Swap {
  // `levels` runs from the closest shape to the simplest, all sharing their instance data.
  constructor(mesh, levels, bounds) {
    Object.assign(this, { mesh, levels, bounds });
    this.hide = false;
    this.fine = [];
    this.plain = mesh.material;
  }

  // For the picture seen from `eye`, in the close-up of a shrimp at `at` that is `long`.
  view(eye, at, long) {
    if (this.hide) this.mesh.visible = true;
    const away = this.bounds.distanceToPoint(eye);
    const fine = this.fine[CLOSE.findIndex((reach) => away < reach)];
    this.mesh.geometry = fine ?? this.levels[away < NEAR ? 0 : 1];
    // Moss across the room is drawn on strips, which always leave the shrimp free.
    if (!fine && this.plain.strips) this.mesh.material = this.plain.strips;
    else if (at && this.plain.open && this.crosses(eye, at, long)) this.mesh.material = this.plain.open;
  }

  // Whether the mesh reaches into the view from `eye` to `at`.
  crosses(eye, at, long) {
    ray.origin.copy(eye);
    ray.lookAt(at);
    room.copy(this.bounds).expandByScalar(long);
    return room.containsPoint(eye) || ray.intersectBox(room, hit)?.distanceTo(eye) < eye.distanceTo(at);
  }

  simple() {
    if (this.hide) this.mesh.visible = false;
    this.mesh.geometry = this.levels[this.levels.length - 1];
    this.mesh.material = this.plain;
  }
}
