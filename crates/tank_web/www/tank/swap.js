// Picks a mesh's level of detail: by distance in the picture, the simplest for shadows and reflections.
const NEAR = 3.2;
// From here a small shrimp fills the picture, and so do the things beside and behind it.
const CLOSE = [0.7, 1.4];

export class Swap {
  // `levels` runs from the closest shape to the simplest, all sharing their instance data.
  constructor(mesh, levels, bounds) {
    Object.assign(this, { mesh, levels, bounds });
    this.hide = false;
    this.fine = [];
  }

  // For the picture seen from `eye`.
  view(eye) {
    if (this.hide) this.mesh.visible = true;
    const away = this.bounds.distanceToPoint(eye);
    const fine = this.fine[CLOSE.findIndex((reach) => away < reach)];
    this.mesh.geometry = fine ?? this.levels[away < NEAR ? 0 : 1];
  }

  simple() {
    if (this.hide) this.mesh.visible = false;
    this.mesh.geometry = this.levels[this.levels.length - 1];
  }
}
