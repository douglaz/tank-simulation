// Names and marks of everything the tank can hold, for the page and the drawing.
export const VARIETIES = [
  { id: 'wild', sp: 'neo', name: 'Wild type', mark: 'Glassy brown with dark flecks' },
  { id: 'cherry', sp: 'neo', name: 'Cherry', mark: 'Red patches on a clear body' },
  { id: 'sakura', sp: 'neo', name: 'Sakura', mark: 'Red body, clear only at the lower edge' },
  { id: 'fire', sp: 'neo', name: 'Painted Fire Red', mark: 'Solid red, legs included' },
  { id: 'mary', sp: 'neo', name: 'Bloody Mary', mark: 'Deep wine red through the flesh' },
  { id: 'yellow', sp: 'neo', name: 'Yellow Goldenback', mark: 'Yellow with a bright stripe down the back' },
  { id: 'orange', sp: 'neo', name: 'Orange Sakura', mark: 'Even orange' },
  { id: 'dream', sp: 'neo', name: 'Blue Dream', mark: 'Dense dark blue' },
  { id: 'jelly', sp: 'neo', name: 'Blue Jelly', mark: 'Pale see-through blue' },
  { id: 'black', sp: 'neo', name: 'Black Rose', mark: 'Solid black to the legs' },
  { id: 'jade', sp: 'neo', name: 'Green Jade', mark: 'Leaf green' },
  { id: 'rili', sp: 'neo', name: 'Red Rili', mark: 'Red head and tail, clear middle' },
  { id: 'carbon', sp: 'neo', name: 'Blue Rili', mark: 'Blue head and tail, clear middle' },
  { id: 'crs', sp: 'bee', name: 'Crystal Red', mark: 'Red and white bands' },
  { id: 'cbs', sp: 'bee', name: 'Crystal Black', mark: 'Black and white bands' },
  { id: 'bee', sp: 'bee', name: 'Wild bee', mark: 'Dotted body, dark bands, white flecks' },
  { id: 'bolt', sp: 'bee', name: 'Blue Bolt', mark: 'Blue front fading to white' },
  { id: 'tiger', sp: 'tiger', name: 'Tiger', mark: 'Thin dark stripes on a clear body' },
  { id: 'oebt', sp: 'tiger', name: 'Orange Eye Blue Tiger', mark: 'Dark stripes on blue, orange eyes' },
];

export const LATIN = { neo: 'Neocaridina davidi', bee: 'Caridina logemanni', tiger: 'Caridina mariae' };

export const PLANTS = {
  rotala: {
    name: 'Rotala rotundifolia',
    note: 'Two or three narrow leaves at each joint of a pink stem; red tips in strong light',
  },
  ludwigia: {
    name: 'Ludwigia repens',
    note: 'Crossed pairs of broad stalked leaves, olive to wine red',
  },
  hygrophila: {
    name: 'Hygrophila polysperma',
    note: 'Pairs of long blunt fresh green leaves with a pale midrib',
  },
  crypt: {
    name: 'Cryptocoryne wendtii',
    note: 'Rosette of long-stalked lance leaves, wavy edges, dark cross-bars',
  },
  tenellum: { name: 'Helanthium tenellum', note: 'Grass-like tufts joined by runners' },
};

export const STONES = {
  ryuoh: { name: 'Ryuoh stone', note: 'Seiryu type: slate grey limestone, sharp folds, white calcite veins' },
  ohko: { name: 'Ohko stone', note: 'Dragon stone: ochre claystone, scaled by deep pits' },
  lava: { name: 'Lava rock', note: 'Basalt scoria: rust to black, full of gas pores' },
};
