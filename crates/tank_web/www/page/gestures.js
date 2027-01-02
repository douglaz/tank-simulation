// Look around the tank: drag to turn or slide, pinch or wheel to zoom, tap to
// pick a shrimp, and the same from the keyboard. While `rub` gives a function, one
// pointer rubs the glass instead of turning the view. Two fingers then also move the
// view along and up and down, and so does one that starts beside the pane. Returns a
// function that ends the stroke. The fingers still count until they lift, but none does
// anything alone.
const TAP_PX = 8;

export function gestures(canvas, { tank, tap, moved, rub }) {
  const down = new Map();
  let travel = 0;
  let spread = 0;
  let pinched = false;
  // Whether the page has ended what the pointers did.
  let over = false;
  // Where a stroke goes on from.
  let stroke = null;
  // Whether a lone pointer moves the view.
  let looks = false;
  const point = ({ clientX: x, clientY: y }) => ({ x, y });

  const move = (act) => {
    if (!tank()) return;
    act(tank());
    moved();
  };
  const drag = (dx, dy) =>
    move((view) => {
      if (rub()) return view.move(dx, dy);
      if (view.panRoom) view.slide((-dx * 1.6) / innerWidth);
      else view.turn(-dx * 0.0022, 0);
      view.turn(0, dy * 0.0015);
    });

  canvas.addEventListener('pointerdown', (event) => {
    if (event.button) return;
    canvas.setPointerCapture(event.pointerId);
    if (!down.size) [travel, pinched, over] = [0, false, false];
    down.set(event.pointerId, event);
    if (down.size > 1) pinched = true;
    spread = 0;
    looks = down.size === 1 && (!rub() || !!tank()?.beside(point(event)));
    stroke = down.size === 1 && !looks ? point(event) : null;
  });
  canvas.addEventListener('pointermove', (event) => {
    const last = down.get(event.pointerId);
    if (!last) return;
    down.set(event.pointerId, event);
    const [dx, dy] = [event.clientX - last.clientX, event.clientY - last.clientY];
    travel += Math.abs(dx) + Math.abs(dy);
    if (over && down.size === 1) return;
    if (stroke && down.size === 1) {
      // The first finger of two may move a little before the second comes down.
      if (travel < TAP_PX) return;
      rub()?.(stroke, point(event));
      stroke = point(event);
      return;
    }
    // The finger that stays after a pinch does not move the view while rubbing is on.
    if (down.size === 1) return looks || !rub() ? drag(dx, dy) : undefined;
    stroke = null;
    pinched = true;
    const [a, b] = [...down.values()];
    const apart = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);
    if (spread) move((view) => view.zoom(apart / spread));
    // Each of the two moves the point between them by half its way.
    if (rub()) drag(dx / 2, dy / 2);
    spread = apart;
  });
  const up = (event) => {
    if (!down.delete(event.pointerId)) return;
    spread = 0;
    if (event.type === 'pointerup' && !down.size && !pinched && !over && travel < TAP_PX)
      if (stroke) rub()?.(stroke, point(event));
      // Two fingers that touch without a move are no stroke, and choose no shrimp while rubbing is on.
      else if (!rub()) tap(event.clientX, event.clientY);
    if (!down.size) stroke = null;
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  // The mouse click that a browser makes of a tap comes after it, and would press whatever the tap has made appear there.
  // Without it a tap still has to bring the focus here.
  canvas.addEventListener(
    'touchend',
    (event) => {
      // One that ends a scroll cannot be held back, and makes no click.
      if (event.cancelable) event.preventDefault();
      if (!down.size && !pinched && !over && travel < TAP_PX) canvas.focus({ preventScroll: true });
    },
    { passive: false },
  );
  canvas.addEventListener(
    'wheel',
    (event) => {
      event.preventDefault();
      move((view) => view.zoom(Math.exp(-event.deltaY * 0.0012)));
    },
    { passive: false },
  );
  const KEYS = {
    ArrowLeft: () => drag(60, 0),
    ArrowRight: () => drag(-60, 0),
    ArrowUp: () => drag(0, 60),
    ArrowDown: () => drag(0, -60),
    '+': () => move((view) => view.zoom(1.2)),
    '=': () => move((view) => view.zoom(1.2)),
    '-': () => move((view) => view.zoom(1 / 1.2)),
    0: () => move((view) => view.home()),
  };
  canvas.addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey || !KEYS[event.key]) return;
    event.preventDefault();
    KEYS[event.key]();
  });
  return () => {
    over = true;
    stroke = null;
  };
}
