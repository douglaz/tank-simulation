// Picks a mesh's level of detail: by distance in the picture, the simplest for shadows and reflections.
const NEAR = 3.2;

export class Swap {
  // `levels` runs from the closest shape to the simplest, all sharing their instance data.
  constructor(mesh, levels, bounds) {
    Object.assign(this, { mesh, levels, bounds });
    this.hide = false;
  }

  // For the picture seen from `eye`.
  view(eye) {
    if (this.hide) this.mesh.visible = true;
    this.mesh.geometry = this.levels[this.bounds.distanceToPoint(eye) < NEAR ? 0 : 1];
  }

  simple() {
    if (this.hide) this.mesh.visible = false;
    this.mesh.geometry = this.levels[this.levels.length - 1];
  }
}
