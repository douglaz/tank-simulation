// Names, marks and measures of everything the tank can hold, for the page and the drawing.
// docs/SPECIES.md gives the source of each mark.

// `id` is the engine's species, whose biology the drawing stands for, and `group` its shelf in the picker.
// Adult length in cm from rostrum tip to tail fan, and a clutch: [eggs drawn, length and width of one in mm].
// `body` is measured in carapace lengths: rostrum, antennular stalk (`stalk`) and sixth segment (`six`).
// Teeth stand above (`teeth`) and below (`under`), none on the last `bare` share. The rostrum tip lies
// `rise` rostrum lengths above its root, and its middle sags by `dip`. `deep`, `wide`, `limb` and `blade`
// scale the body, its limbs and the height of the rostrum; `hump` lifts the third plate; `eye` is a radius.
// `pale` species have dark lines, which would be lost on black gravel.
const lake = { deep: 0.88, wide: 0.86, limb: 0.82, eye: 0.0205, blade: 0.7, hump: 0.012 };
export const GROUPS = {
  neo: 'Neocaridina',
  bee: 'Bee and Taiwan bee',
  tiger: 'Tiger and crosses',
  stream: 'Stream species',
  lake: 'Sulawesi lakes',
  other: 'Amano and others',
};
export const SPECIES = {
  neo: {
    id: 'neocaridina_davidi', group: 'neo', pale: true,
    latin: 'Neocaridina davidi',
    female: [2.8, 3.3],
    male: [2.2, 2.6],
    eggs: [34, 0.953, 0.7015],
  },
  bee: {
    id: 'caridina_logemanni', group: 'bee', pale: true,
    latin: 'Caridina logemanni',
    female: [2.4, 2.8],
    male: [1.9, 2.2],
    eggs: [28, 1.1, 0.72],
    body: { rostrum: 0.37, rise: -0.2, teeth: 14, under: 3, stalk: 0.53, six: 0.47 },
  },
  tiger: {
    id: 'caridina_mariae', group: 'tiger', pale: true,
    latin: 'Caridina mariae',
    female: [2.6, 3.1],
    male: [2, 2.4],
    eggs: [26, 1.2, 0.72],
    body: { rostrum: 0.36, rise: -0.2, teeth: 13, under: 2, stalk: 0.57, six: 0.48, deep: 0.97, wide: 0.95 },
  },
  hybrid: {
    id: 'caridina_logemanni', group: 'tiger', pale: true,
    latin: 'Caridina logemanni × C. mariae',
    female: [2.4, 2.9],
    male: [1.9, 2.3],
    eggs: [24, 1.15, 0.72],
    body: { rostrum: 0.37, rise: -0.2, teeth: 13, under: 2, stalk: 0.55, six: 0.48 },
  },
  conghuensis: {
    id: 'caridina_conghuensis', group: 'stream', pale: true,
    latin: 'Caridina conghuensis',
    female: [1.6, 1.85],
    male: [1.3, 1.6],
    eggs: [14, 1.15, 0.75],
    body: { rostrum: 0.42, rise: 0.06, dip: 0.05, teeth: 12, under: 3, stalk: 0.53, six: 0.48 },
  },
  trifasciata: {
    id: 'caridina_trifasciata', group: 'stream',
    latin: 'Caridina trifasciata',
    female: [1.8, 2],
    male: [1.4, 1.7],
    eggs: [18, 1.1, 0.7],
    body: { rostrum: 0.34, rise: -0.05, teeth: 12, under: 2, stalk: 0.55, six: 0.44, deep: 0.95 },
  },
  venusta: {
    id: 'caridina_venusta', group: 'stream',
    latin: 'Caridina venusta',
    female: [2, 2.4],
    male: [1.5, 1.8],
    eggs: [24, 1, 0.65],
    body: { rostrum: 0.17, rise: -0.25, teeth: 0, stalk: 0.52, six: 0.46, deep: 0.95 },
  },
  serrata: {
    id: 'caridina_serrata', group: 'stream',
    latin: 'Caridina serrata',
    female: [2.2, 2.6],
    male: [1.8, 2.1],
    eggs: [26, 0.95, 0.6],
    body: { rostrum: 0.32, rise: -0.15, teeth: 13, under: 2, stalk: 0.52, six: 0.47, deep: 0.95 },
  },
  cantonensis: {
    id: 'caridina_cantonensis', group: 'stream',
    latin: 'Caridina cantonensis',
    female: [2.3, 3],
    male: [1.8, 2.2],
    eggs: [28, 1.05, 0.68],
    body: { rostrum: 0.36, rise: -0.18, teeth: 14, under: 4, stalk: 0.52, six: 0.47 },
  },
  raccoon: {
    id: 'caridina_sp_raccoon_tiger', group: 'stream',
    latin: 'Caridina sp. Raccoon Tiger',
    female: [2.3, 2.7],
    male: [1.8, 2.1],
    eggs: [24, 1.1, 0.7],
    body: { rostrum: 0.34, rise: -0.18, teeth: 13, under: 2, stalk: 0.53, six: 0.47 },
  },
  rubropunctata: {
    id: 'caridina_rubropunctata', group: 'stream',
    latin: 'Caridina rubropunctata',
    female: [2.3, 2.8],
    male: [1.8, 2.2],
    eggs: [22, 1.1, 0.7],
    body: { rostrum: 0.35, rise: -0.15, teeth: 13, under: 2, stalk: 0.53, six: 0.47 },
  },
  haivanensis: {
    id: 'caridina_haivanensis', group: 'stream', pale: true,
    latin: 'Caridina haivanensis',
    female: [3, 3.5],
    male: [2.3, 2.7],
    eggs: [26, 1.2, 0.78],
    body: { rostrum: 0.2, rise: -0.2, teeth: 2, under: 1, stalk: 0.54, six: 0.47 },
  },
  dennerli: {
    id: 'caridina_dennerli', group: 'lake',
    latin: 'Caridina dennerli',
    female: [1.35, 1.65],
    male: [1, 1.25],
    eggs: [11, 1.1, 0.6],
    body: { ...lake, rostrum: 1.1, rise: 0.02, dip: 0.07, teeth: 19, under: 8, bare: 0.12, stalk: 1.15, six: 0.6 },
  },
  striata: {
    id: 'caridina_striata', group: 'lake',
    latin: 'Caridina striata',
    female: [1.5, 1.8],
    male: [1.05, 1.4],
    eggs: [26, 0.85, 0.5],
    body: { ...lake, rostrum: 1.1, rise: 0.12, dip: 0.07, teeth: 15, under: 7, bare: 0.25, stalk: 1.05, six: 0.6 },
  },
  woltereckae: {
    id: 'caridina_woltereckae', group: 'lake',
    latin: 'Caridina woltereckae',
    female: [1.5, 1.9],
    male: [1.2, 1.4],
    eggs: [16, 0.85, 0.55],
    body: { ...lake, rostrum: 1.3, rise: 0.1, dip: 0.06, teeth: 19, under: 7, bare: 0.2, stalk: 0.95, six: 0.6 },
  },
  spongicola: {
    id: 'caridina_spongicola', group: 'lake',
    latin: 'Caridina spongicola',
    female: [1.1, 1.35],
    male: [0.9, 1.05],
    eggs: [15, 0.85, 0.5],
    body: { ...lake, rostrum: 1.2, rise: 0.06, dip: 0.06, teeth: 20, under: 6, bare: 0.15, stalk: 1, six: 0.6, eye: 0.022 },
  },
  glaubrechti: {
    id: 'caridina_glaubrechti', group: 'lake',
    latin: 'Caridina glaubrechti',
    female: [1.4, 1.6],
    male: [1.1, 1.3],
    eggs: [20, 0.9, 0.55],
    body: { ...lake, rostrum: 1.1, rise: 0.08, dip: 0.06, teeth: 15, under: 8, bare: 0.2, stalk: 1, six: 0.7, deep: 0.92 },
  },
  ensifera: {
    id: 'caridina_ensifera', group: 'lake',
    latin: 'Caridina ensifera',
    female: [2.7, 3.2],
    male: [2.1, 2.6],
    eggs: [22, 0.95, 0.55],
    body: { ...lake, rostrum: 2, rise: 0.2, dip: 0.06, teeth: 12, under: 23, bare: 0.62, stalk: 0.95, six: 0.9, blade: 0.5, deep: 0.8 },
  },
  caerulea: {
    id: 'caridina_caerulea', group: 'lake',
    latin: 'Caridina caerulea',
    female: [2.25, 2.75],
    male: [1.8, 2.1],
    eggs: [24, 1, 0.65],
    body: { ...lake, rostrum: 2.2, rise: 0.16, dip: 0.05, teeth: 16, under: 34, bare: 0.5, stalk: 1, six: 0.7, blade: 0.5, deep: 0.82 },
  },
  spinata: {
    id: 'caridina_spinata', group: 'lake',
    latin: 'Caridina spinata',
    female: [2.05, 2.45],
    male: [1.5, 1.85],
    eggs: [24, 1.05, 0.65],
    body: { ...lake, rostrum: 1.2, rise: 0.1, dip: 0.06, teeth: 17, under: 9, bare: 0.2, stalk: 0.95, six: 0.6, deep: 0.92, wide: 0.92 },
  },
  loehae: {
    id: 'caridina_loehae', group: 'lake',
    latin: 'Caridina loehae',
    female: [1.15, 1.3],
    male: [1, 1.1],
    eggs: [14, 0.95, 0.6],
    body: { ...lake, rostrum: 0.8, rise: -0.04, dip: 0.02, teeth: 17, under: 4, stalk: 0.95, six: 0.7, eye: 0.022 },
  },
  holthuisi: {
    id: 'caridina_holthuisi', group: 'lake', pale: true,
    latin: 'Caridina holthuisi',
    female: [1.35, 1.65],
    male: [1.05, 1.3],
    eggs: [22, 0.9, 0.55],
    body: { ...lake, rostrum: 0.9, rise: -0.05, teeth: 20, under: 5, stalk: 0.9, six: 0.6, blade: 0.95, deep: 0.94 },
  },
  profundicola: {
    id: 'caridina_profundicola', group: 'lake',
    latin: 'Caridina profundicola',
    female: [2.35, 2.9],
    male: [1.6, 2.1],
    eggs: [55, 0.8, 0.5],
    body: { ...lake, rostrum: 1.9, rise: 0.14, dip: 0.05, teeth: 19, under: 20, bare: 0.3, stalk: 0.95, six: 0.8, blade: 0.6, deep: 0.82 },
  },
  multidentata: {
    id: 'caridina_multidentata', group: 'other',
    latin: 'Caridina multidentata',
    female: [5, 6],
    male: [4, 4.5],
    eggs: [130, 0.6, 0.38],
    body: { rostrum: 0.62, rise: -0.1, dip: 0.03, teeth: 22, under: 9, stalk: 0.6, six: 0.6, hump: 0.012, limb: 0.92, eye: 0.0165 },
  },
  gracilirostris: {
    id: 'caridina_gracilirostris', group: 'other',
    latin: 'Caridina gracilirostris',
    female: [3.4, 4],
    male: [2.8, 3.3],
    eggs: [130, 0.4, 0.25],
    body: { ...lake, rostrum: 1.7, rise: 0.36, dip: 0.09, teeth: 8, under: 24, bare: 0.45, stalk: 0.8, six: 0.9, hump: 0.045, deep: 0.78, limb: 0.75, eye: 0.0185, blade: 0.65 },
  },
  babaulti: {
    id: 'caridina_cf_babaulti', group: 'other',
    latin: 'Caridina cf. babaulti',
    female: [2.7, 3.3],
    male: [2, 2.5],
    eggs: [25, 0.95, 0.56],
    body: { rostrum: 0.55, rise: 0, dip: 0.03, teeth: 19, under: 5, stalk: 0.7, six: 0.62, deep: 0.94, wide: 0.92 },
  },
  serratirostris: {
    id: 'caridina_cf_serratirostris', group: 'other', pale: true,
    latin: 'Caridina cf. serratirostris',
    female: [2.6, 3],
    male: [2, 2.5],
    eggs: [130, 0.45, 0.28],
    body: { rostrum: 0.48, rise: -0.18, teeth: 24, under: 4, stalk: 0.5, six: 0.5, hump: 0.012, deep: 0.92, wide: 0.92, limb: 0.88 },
  },
  typus: {
    id: 'caridina_typus', group: 'other',
    latin: 'Caridina typus',
    female: [2.5, 3.2],
    male: [1.9, 2.3],
    eggs: [130, 0.45, 0.28],
    body: { rostrum: 0.45, rise: -0.12, teeth: 0, under: 3, stalk: 0.62, six: 0.55 },
  },
  parvidentata: {
    id: 'caridina_parvidentata', group: 'other',
    latin: 'Caridina parvidentata',
    female: [1.4, 1.7],
    male: [1.1, 1.3],
    eggs: [18, 0.9, 0.6],
    body: { rostrum: 0.25, rise: -0.1, teeth: 2, stalk: 0.6, six: 0.55, deep: 0.88, wide: 0.88, limb: 0.88 },
  },
  thambipillai: {
    id: 'caridina_thambipillai', group: 'other',
    latin: 'Caridina thambipillai',
    female: [3.4, 4],
    male: [2.8, 3.2],
    eggs: [130, 0.45, 0.28],
    body: { rostrum: 0.5, rise: -0.08, teeth: 18, under: 4, stalk: 0.6, six: 0.55, deep: 0.95 },
  },
};
export const LATIN = Object.fromEntries(Object.entries(SPECIES).map(([sp, { latin }]) => [sp, latin]));

// Skins, in the terms of `TERMS` in shrimp.js. `base` covers the body and each of `marks` is a colour and the
// places it is limited to, laid on in order; `dense` scales the opacity and `fan` that of the tail fan.
// `pig` colours the limbs as far as `cover`, with `legs` as marks along them; `claw`, `claws` and `clawCover`
// are the same for the claws, `blade`, `scales` and `bladeCover` for the antennal scales and stalks, which
// all follow the legs where they are not given. `whip` colours the antennae, `whips` the short antennules,
// washed out by `ring`. `male` replaces fields in males, and `eggs` is the colour of a clutch.
const neo = { eye: [0.03, 0.02, 0.018], ovary: [0.42, 0.26, 0.02], fan: 0.72, ring: 0.45, eggs: '#d9a01c' };
const cool = { ...neo, ovary: [0.1, 0.13, 0.02], eggs: '#a8a52a' };
const cari = { eye: [0.16, 0.075, 0.03], ovary: [0.12, 0.055, 0.02], cover: 0.35, eggs: '#6b3a16' };
const dark = { ...cari, eye: [0.035, 0.022, 0.018] };

const BLACK = [0.014, 0.01, 0.01];
const PITCH = [0.004, 0.003, 0.004];
const NIGHT = ['ink', BLACK, PITCH];
const BONE = [0.9, 0.88, 0.82, 0.95];
const banded = [BONE, ['fleck', 18, 9, 0.62, 0.7]];
const worn = ['worn', 40, 4, 0.55, 0.75, 0.35];
const any = (...places) => places.reduce((a, b) => ['max', a, b]);

// White and colour in turn along the body, as in Crystal shrimp: the white fields and the tail fan.
const crystal = (fan) => [
  ['snow', any(['band', 0.0925, 0.17], ['band', 0.355, 0.515], ['band', 0.6, 0.7365], ['band', 0.839, 2]), worn],
  [[...fan, 0.85], ['on', 7, 7]],
  ['snow', ['fan', -1, 0.585, 0.905]],
  ['snow', ['spot', 0.194, 0.16, 0.008, 0.03]],
];
const rili = (ink, glass) => [
  [
    ['mix', glass, [...ink, 0.9], ['dots', 60, 0.22, 0.14, 0]],
    ['along', 0.335, 0.365, 0.08, 0],
    ['until', 0.62, 0.665, 0.05, 0.16],
  ],
];
// Thin stripes of a tiger shrimp: one on each segment, three short ones on the carapace.
const stripes = (paint, k = 1) => [
  [paint, ['bars', 1, 5, 0.66, 0.1 * k, 0.55, 0.35], ['flank', 0.02, 0.94], ['worn', 22, 1, 0.62, 0.68, 0.8]],
  [paint, ['bars', 6, 6, 0.82, 0.08 * k, 0, 0.2]],
  [paint, ['bars', 6, 6, 0.3, 0.065 * k, 0.55, 0], ['flank', -1, 0.62]],
  [paint, ['bars', 0, 0, 0.93, 0.032 * k, 0.3, 0.16], ['flank', 0.13, 0.9]],
  [paint, ['bars', 0, 0, 0.814, 0.027 * k, 0.7, 0.2], ['flank', 0.43, 0.8]],
  [paint, ['bars', 0, 0, 0.42, 0.024 * k, -0.5, 0.2], ['flank', 0.25, 0.52]],
];
const glass = (a, b) => ['mottle', a, b, 18, 0.35, 0.7];
const STRIPE = [0.03, 0.014, 0.01, 0.97];
// The harlequin species: three bands on the carapace joined over the back, dark saddles, a white line below them.
const harlequin = (ink, white) => [
  [ink, ['slant', 0.115, 0.155, 0.02]],
  [ink, ['slant', 0.205, 0.245, 0.02]],
  [ink, ['band', 0.12, 0.24], ['flank', -1, 0.2]],
  [ink, ['band', 0.29, 0.325]],
  [ink, ['band', 0.372, 0.86], ['flank', -1, 0.5], ['worn', 12, 2, 0.6, 0.7, 0.6]],
  [ink, ['band', 0.366, 0.84], ['flank', 0.62, 0.78]],
  [['chalk', white], ['band', 0.37, 0.87], ['flank', 0.44, 0.6]],
  [['chalk', white], ['band', 0.333, 0.366, 0.004, 0.6]],
  [ink, ['fan', 1, 0.42, 0.66]],
  [ink, ['nose', -1, 0.5]],
];
// What both sexes of the Amano shrimp share.
const amano = [
  [['#e0d4b0', 0.8], ['spine', 0.045], ['band', 0.09, 0.88]],
  [['#5c1c10', 0.93], ['fan', 2, 0.3, 0.44], 0.9],
  [['#5c1c10', 0.93], ['fan', 1, 0.3, 0.44], 0.9],
];

export const VARIETIES = [
  {
    id: 'wild', sp: 'neo', name: 'Wild type', mark: 'Glassy brown with dark flecks',
    skin: {
      ...neo,
      base: ['mottle', [0.42, 0.36, 0.2, 0.42], [0.24, 0.16, 0.06, 0.8], 20, 0.34, 0.66],
      marks: [
        [[0.1, 0.06, 0.03, 0.9], any(['dots', 70, 0.26, 0.5, 0], ['dots', 120, 0.24, 0.5, 3]), 0.85],
        [[0.09, 0.055, 0.035, 0.8], ['hem', 0.8, 0.97, 0.35], ['fall', 0.6, 0.98, 'w'], 0.7],
        [[0.62, 0.5, 0.28, 0.75], ['back', 0.085], 0.55],
      ],
      pig: [0.3, 0.2, 0.1],
      cover: 0.35,
    },
  },
  {
    id: 'cherry', sp: 'neo', name: 'Cherry', mark: 'Red patches on a clear body',
    skin: {
      ...neo,
      base: ['solid', [0.7, 0.055, 0.028], [0.42, 0.012, 0.012], 0.53, 0.1, 0.3, 0.9, 0.5],
      pig: [0.62, 0.07, 0.04],
      cover: 0.28,
    },
  },
  {
    id: 'sakura', sp: 'neo', name: 'Sakura', mark: 'Red body, clear only at the lower edge',
    skin: {
      ...neo,
      base: ['solid', [0.62, 0.034, 0.024], [0.4, 0.012, 0.011], 0.74, 0.1, 0.6, 1, 1],
      pig: [0.66, 0.045, 0.03],
      cover: 0.72,
    },
  },
  {
    id: 'fire', sp: 'neo', name: 'Painted Fire Red', mark: 'Solid red, legs included',
    skin: {
      ...neo,
      base: ['solid', [0.66, 0.014, 0.012], [0.42, 0.004, 0.006], 2, 0.35],
      dense: 1.03125,
      pig: [0.62, 0.014, 0.012],
      cover: 1,
    },
  },
  {
    id: 'mary', sp: 'neo', name: 'Bloody Mary', mark: 'Deep wine red through the flesh',
    skin: {
      ...neo,
      base: ['solid', [0.4, 0.008, 0.014], [0.17, 0.002, 0.006], 2, 0.06],
      dense: 0.9375,
      pig: [0.34, 0.008, 0.012],
      cover: 0.95,
    },
  },
  {
    id: 'yellow', sp: 'neo', name: 'Yellow Goldenback', mark: 'Yellow with a bright stripe down the back',
    skin: {
      ...neo,
      base: ['solid', [0.9, 0.56, 0.012], [0.7, 0.36, 0.006], 0.76, 0.24, 0.6, 1, 0.5],
      marks: [
        [
          [1, 0.82, 0.16, 1],
          ['fall', 0.07, 0.13, 'w + e * .05'],
          ['along', 0.1, 0.2, 0, 0],
          ['until', 0.8, 0.93, 0, 0],
        ],
      ],
      pig: [0.86, 0.52, 0.02],
      cover: 0.22,
    },
  },
  {
    id: 'orange', sp: 'neo', name: 'Orange Sakura', mark: 'Even orange',
    skin: {
      ...neo,
      base: ['solid', [0.92, 0.27, 0.012], [0.72, 0.13, 0.006], 0.76, 0.12, 0.6, 1, 0.7],
      pig: [0.86, 0.26, 0.02],
      cover: 0.6,
    },
  },
  {
    id: 'dream', sp: 'neo', name: 'Blue Dream', mark: 'Dense dark blue',
    skin: {
      ...cool,
      base: ['solid', [0.01, 0.052, 0.235], [0.003, 0.014, 0.075], 0.95, 0.25],
      marks: [[[0.004, 0.01, 0.04], ['cloud', 13, 5, 0.52, 0.7], 0.7]],
      pig: [0.01, 0.05, 0.2],
      cover: 0.8,
    },
  },
  {
    id: 'jelly', sp: 'neo', name: 'Blue Jelly', mark: 'Pale see-through blue',
    skin: {
      ...cool,
      base: ['solid', [0.17, 0.42, 0.66], [0.07, 0.24, 0.46], 0.56, 0.2],
      marks: [[[0.2, 0.46, 0.68, 0.4], 0.45]],
      dense: 0.85,
      pig: [0.2, 0.44, 0.64],
      cover: 0.3,
    },
  },
  {
    id: 'black', sp: 'neo', name: 'Black Rose', mark: 'Solid black to the legs',
    skin: {
      ...cool,
      base: ['solid', [0.03, 0.024, 0.026], [0.008, 0.007, 0.009], 0.95, 0.22],
      pig: [0.03, 0.025, 0.03],
      cover: 0.8,
    },
  },
  {
    id: 'jade', sp: 'neo', name: 'Green Jade', mark: 'Leaf green',
    skin: {
      ...cool,
      base: ['solid', [0.05, 0.17, 0.03], [0.018, 0.075, 0.016], 0.72, 0.5],
      pig: [0.06, 0.16, 0.03],
      cover: 0.6,
    },
  },
  {
    id: 'rili', sp: 'neo', name: 'Red Rili', mark: 'Red head and tail, clear middle',
    skin: {
      ...neo,
      base: ['solid', [0.74, 0.036, 0.022], [0.46, 0.01, 0.01], 0.8, 0.6],
      marks: rili([0.74, 0.036, 0.022], [0.66, 0.6, 0.55, 0.16]),
      pig: [0.68, 0.04, 0.025],
      cover: 0.45,
    },
  },
  {
    id: 'carbon', sp: 'neo', name: 'Blue Rili', mark: 'Blue head and tail, clear middle',
    skin: {
      ...cool,
      base: ['solid', [0.014, 0.06, 0.26], [0.004, 0.014, 0.07], 0.8, 0.6],
      marks: rili([0.014, 0.06, 0.26], [0.3, 0.52, 0.7, 0.26]),
      pig: [0.02, 0.07, 0.26],
      cover: 0.45,
    },
  },

  // Bee shrimp, and the lines bred from them.
  {
    id: 'crs', sp: 'bee', name: 'Crystal Red', mark: 'Red and white bands',
    skin: {
      ...cari,
      base: ['ink', [0.6, 0.01, 0.01], [0.36, 0.004, 0.006]],
      marks: [
        ...crystal([0.4, 0.02, 0.02]),
        [[0.62, 0.16, 0.04, 0.95], ['on', 0, 0], ['step', 0.6, 'w'], ['dots', 95, 0.3, 0.55, 0], 0.6],
      ],
      pig: [0.5, 0.02, 0.015],
      cover: 0.6,
      legs: [banded],
    },
  },
  {
    id: 'cbs', sp: 'bee', name: 'Crystal Black', mark: 'Black and white bands',
    skin: {
      ...cari,
      base: NIGHT,
      marks: [
        ...crystal([0.2, 0.1, 0.06]),
        [[0.25, 0.08, 0.024, 0.95], ['on', 0, 0], ['step', 0.6, 'w'], ['dots', 95, 0.3, 0.55, 0], 0.6],
      ],
      pig: '#8c4a20',
      cover: 0.6,
      legs: [banded],
      whip: '#c8803c',
    },
  },
  {
    id: 'bee', sp: 'bee', name: 'Wild bee', mark: 'Dotted body, dark bands, white flecks',
    skin: {
      ...cari,
      base: [
        'mix',
        [0.4, 0.3, 0.2, 0.55],
        [...PITCH, 0.96],
        any(['fall', 0.15, 0.35, 'w'], ['dots', 62, 0.4, 0.95, 0], ['along', 0.4, 0.52, 0, 0]),
      ],
      marks: [
        [
          'snow',
          any(['band', 0.0925, 0.17], ['band', 0.355, 0.515], ['band', 0.66, 0.7365, 0.035, 1], ['band', 0.839, 2]),
          worn,
          ['fall', 0.4, 0.62, 'fb(q * 24.) + .12 * w'],
        ],
        [[0.2, 0.1, 0.06, 0.85], ['on', 7, 7]],
        ['snow', ['fan', 1, 0.5, 0.93]],
        ['snow', ['fan', 2, 0.5, 0.93]],
      ],
      pig: [0.42, 0.18, 0.06],
      legs: [banded],
    },
  },
  {
    id: 'snow', sp: 'bee', name: 'Snow White', mark: 'White all over, faintly pink',
    skin: {
      ...dark,
      base: ['mix', ['ink', '#e9d8cf', '#cfaea3'], 'snow', ['cloud', 16, 2, 0.3, 0.55]],
      marks: [
        [['#eab9a6', 0.85], ['band', 0.366, 0.9], ['cloud', 20, 4, 0.36, 0.6], 0.7],
        [['#e0a48e', 0.8], ['on', 0, 0], ['flank', 0.72, 1.2], 0.45],
      ],
      pig: '#e3cdc2',
      cover: 0.75,
      ovary: '#b98a70',
      eggs: '#a8714e',
    },
  },
  {
    id: 'golden', sp: 'bee', name: 'Golden', mark: 'Even cream to pale gold',
    skin: {
      ...dark,
      base: ['ink', '#ecd09a', '#cc9c5a'],
      marks: [['#f6e8c8', ['cloud', 40, 6, 0.4, 0.8], 0.45], [['#e0a868', 0.7], ['on', 0, 0], ['flank', 0.66, 1.2], 0.5]],
      pig: '#dfb67c',
      cover: 0.75,
      ovary: '#a96c34',
      eggs: '#9a5f30',
    },
  },
  {
    id: 'kong', sp: 'bee', name: 'King Kong', mark: 'Black, with one small white saddle',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        ['snow', ['spot', 0.425, 0.04, 0.045, 0.24]],
        ['snow', ['fan', 1, 0.66, 0.9]],
        ['snow', ['fan', 2, 0.62, 0.9]],
      ],
      pig: BLACK,
      cover: 1,
      eggs: '#1c1a24',
    },
  },
  {
    id: 'panda', sp: 'bee', name: 'Panda', mark: 'Glossy black, two wide white belts, black legs',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        ['snow', ['band', 0.098, 0.158]],
        ['snow', ['band', 0.366, 0.5]],
        ['snow', ['band', 0.688, 0.752]],
        ['snow', ['fan', -1, 0.6, 0.9]],
      ],
      pig: BLACK,
      cover: 1,
      eggs: '#1c1a24',
    },
  },
  {
    id: 'shadow', sp: 'bee', name: 'Shadow Panda', mark: 'Black with belts of ice blue',
    skin: {
      ...dark,
      base: ['mix', ['ink', '#141a2c', '#06080f'], ['#1f3a78', 0.95], ['cloud', 20, 3, 0.55, 0.9]],
      marks: [
        [['chalk', '#9ccbe8'], ['band', 0.098, 0.158]],
        [['chalk', '#9ccbe8'], ['band', 0.366, 0.55]],
        [['chalk', '#9ccbe8'], ['band', 0.66, 0.75]],
        ['#3f86c4', ['band', 0.366, 0.75], ['cloud', 34, 8, 0.44, 0.62], 0.75],
        [['ink', '#141a2c', '#06080f'], ['band', 0.55, 0.66]],
        [['chalk', '#c4e0f0'], ['fan', -1, 0.6, 0.9]],
      ],
      pig: '#14233f',
      cover: 1,
      eggs: '#1c1a24',
    },
  },
  {
    id: 'wine', sp: 'bee', name: 'Wine Red', mark: 'Burgundy with two white belts',
    skin: {
      ...dark,
      base: ['ink', [0.36, 0.005, 0.014], [0.17, 0.001, 0.006]],
      marks: [
        [[0.05, 0.001, 0.003], ['cloud', 14, 5, 0.52, 0.72], 0.7],
        ['snow', ['band', 0.1, 0.142], ['flank', -1, 0.6]],
        ['snow', ['band', 0.372, 0.49]],
        ['snow', ['band', 0.69, 0.748]],
        ['snow', ['fan', -1, 0.6, 0.9]],
      ],
      pig: [0.26, 0.004, 0.01],
      cover: 1,
      eggs: '#4a1016',
    },
  },
  {
    id: 'ruby', sp: 'bee', name: 'Red Ruby', mark: 'Solid ruby red, one small white saddle',
    skin: {
      ...dark,
      base: ['ink', [0.44, 0.006, 0.012], [0.22, 0.002, 0.006]],
      marks: [
        ['snow', ['spot', 0.425, 0.04, 0.045, 0.26]],
        ['snow', ['fan', 1, 0.68, 0.9]],
        ['snow', ['fan', 2, 0.64, 0.9]],
      ],
      pig: [0.38, 0.006, 0.01],
      cover: 1,
      eggs: '#4a1016',
    },
  },
  {
    id: 'bolt', sp: 'bee', name: 'Blue Bolt', mark: 'Blue all over, paler behind the head',
    skin: {
      ...cari,
      base: ['ink', [0.1, 0.34, 0.66], [0.05, 0.2, 0.48]],
      marks: [
        [[0.03, 0.14, 0.46], ['on', 0, 0], ['cloud', 18, 4, 0.42, 0.7], 0.6],
        [[0.26, 0.52, 0.78, 0.97], ['along', 0.34, 0.6, 0.1, 0]],
        [[0.55, 0.72, 0.84], ['along', 0.34, 0.5, 0.1, 0], ['cloud', 60, 0, 0.45, 0.72], 0.85],
        [[0.6, 0.76, 0.86, 0.97], ['fan', -1, 0.3, 0.92]],
      ],
      pig: [0.12, 0.34, 0.62],
      cover: 0.8,
      eggs: '#2a2c3c',
    },
  },

  // Tiger shrimp.
  {
    id: 'tiger', sp: 'tiger', name: 'Tiger', mark: 'Thin dark stripes on a clear body',
    skin: {
      ...cari,
      base: glass([0.56, 0.53, 0.38, 0.34], [0.62, 0.5, 0.22, 0.45]),
      marks: [
        ...stripes(STRIPE),
        [STRIPE, ['spot', 0.25, 0.8, 0.03, 0.09], ['cloud', 40, 3, 0.3, 0.5], 0.9],
        [[0.62, 0.26, 0.03, 0.72], ['on', 7, 7], ['smoothstep', 0, 0.3, 'lt']],
        [[0.62, 0.26, 0.03, 0.7], ['nose', -1, 2], 0.6],
      ],
      pig: [0.62, 0.28, 0.05],
    },
  },
  {
    id: 'super', sp: 'tiger', name: 'Super Tiger', mark: 'Broad black stripes, orange nose and tail fan',
    skin: {
      ...cari,
      base: glass([0.62, 0.6, 0.5, 0.4], [0.7, 0.62, 0.42, 0.55]),
      marks: [
        [[...BLACK, 0.98], ['bars', 1, 5, 0.62, 0.21, 0.3, 0.28], ['flank', -1, 0.9]],
        [[...BLACK, 0.98], ['bars', 6, 6, 0.55, 0.24, 0.1, 0.2], ['flank', -1, 0.95]],
        [[...BLACK, 0.98], ['bars', 0, 0, 0.93, 0.085, 0.2, 0.16], ['flank', -1, 0.92]],
        [[...BLACK, 0.98], ['bars', 0, 0, 0.66, 0.055, 0.5, 0.2], ['flank', 0.3, 0.9]],
        [[...BLACK, 0.95], ['bars', 0, 0, 0.36, 0.04, -0.5, 0.2], ['flank', 0.2, 0.62]],
        [['#f08a10', 0.94], ['on', 7, 7], ['smoothstep', 0, 0.16, 'lt']],
        [['#f08a10', 0.95], ['nose', -1, 2]],
        [['#e8a040', 0.6], ['band', 0.02, 0.1], 0.7],
      ],
      pig: '#c98a3a',
      cover: 0.5,
      blade: '#e8901c',
      bladeCover: 0.8,
      whip: '#e8a040',
    },
  },
  {
    id: 'redtiger', sp: 'tiger', name: 'Red Tiger', mark: 'Bright red stripes on a clear body',
    skin: {
      ...cari,
      base: glass([0.66, 0.56, 0.42, 0.34], [0.72, 0.5, 0.28, 0.45]),
      marks: [
        ...stripes([0.55, 0.018, 0.01, 0.97], 1.35),
        [[0.55, 0.018, 0.01, 0.97], ['spot', 0.25, 0.8, 0.03, 0.09], ['cloud', 40, 3, 0.3, 0.5], 0.9],
        [[0.7, 0.18, 0.03, 0.78], ['on', 7, 7], ['smoothstep', 0, 0.3, 'lt']],
        [[0.6, 0.06, 0.02, 0.85], ['nose', -1, 2]],
      ],
      pig: [0.66, 0.16, 0.05],
      cover: 0.45,
    },
  },
  {
    id: 'blacktiger', sp: 'tiger', name: 'Black Tiger', mark: 'Stripes merged into black, orange eyes',
    skin: {
      ...cari,
      eye: [0.95, 0.3, 0.01],
      base: ['ink', [0.03, 0.026, 0.03], [0.006, 0.006, 0.009]],
      marks: [
        [['#6e6450', 0.5], ['bars', 1, 5, 0.1, 0.075, 0.45, 0.35], ['flank', 0.28, 1.2], ['worn', 22, 1, 0.5, 0.6, 1]],
        [['#6e6450', 0.5], ['bars', 0, 0, 0.56, 0.035, 0.4, 0.3], ['flank', 0.45, 1.2]],
        [['#4a4038', 0.7], ['fan', -1, 0.1, 0.92]],
      ],
      pig: [0.045, 0.035, 0.035],
      cover: 0.85,
    },
  },
  {
    id: 'bluetiger', sp: 'tiger', name: 'Blue Tiger', mark: 'Dark stripes on see-through blue, dark eyes',
    skin: {
      ...dark,
      base: glass([0.1, 0.27, 0.48, 0.5], [0.12, 0.34, 0.6, 0.72]),
      marks: [
        ...stripes([0.006, 0.01, 0.028, 0.97], 1.1),
        [[0.006, 0.01, 0.028, 0.97], ['spot', 0.25, 0.8, 0.03, 0.09], ['cloud', 40, 3, 0.3, 0.5], 0.9],
        [[0.6, 0.3, 0.08, 0.72], ['on', 7, 7], ['smoothstep', 0, 0.4, 'lt']],
      ],
      pig: [0.12, 0.26, 0.42],
      cover: 0.45,
    },
  },
  {
    id: 'oebt', sp: 'tiger', name: 'Orange Eye Blue Tiger', mark: 'Dark stripes on blue, orange eyes',
    skin: {
      ...cari,
      eye: [0.95, 0.3, 0.01],
      base: glass([0.03, 0.085, 0.24, 0.88], [0.05, 0.14, 0.36, 0.92]),
      marks: [
        ...stripes([0.004, 0.006, 0.02, 0.97]),
        [[0.1, 0.1, 0.22, 0.8], ['on', 7, 7], ['smoothstep', 0, 0.3, 'lt']],
      ],
      pig: [0.05, 0.09, 0.24],
      cover: 0.45,
      ring: 0.45,
      eggs: '#23202c',
    },
  },
  {
    id: 'tangerine', sp: 'tiger', name: 'Tangerine Tiger', mark: 'Golden orange with few thin marks',
    skin: {
      ...dark,
      base: ['solid', '#f0920f', '#cf6a08', 0.95, 0.25, 0.7, 1, 0.3],
      marks: stripes(['#4a1c0a', 0.85], 0.5).map((mark) => [...mark, ['worn', 14, 6, 0.4, 0.55, 0.9]]),
      pig: '#ec8a14',
      cover: 0.7,
      ovary: '#8a3a08',
      eggs: '#8a4a14',
    },
  },

  // Bee crossed with tiger.
  {
    id: 'fancy', sp: 'hybrid', name: 'Fancy Tiger', mark: 'Forked black stripes on white, banded legs',
    skin: {
      ...cari,
      base: ['mix', 'snow', ['#cdbfae', 0.85], ['flank', 0.75, 1.4]],
      marks: [
        [[...BLACK, 0.98], ['bars', 1, 5, 0.62, 0.13, 0.35, 0.35], ['flank', -1, 0.86]],
        [[...BLACK, 0.98], ['bars', 1, 5, 0.42, 0.07, -0.55, 0.3], ['flank', 0.24, 0.8]],
        [[...BLACK, 0.98], ['bars', 6, 6, 0.6, 0.2, 0.2, 0.2]],
        [[...BLACK, 0.98], ['bars', 0, 0, 0.9, 0.07, 0.25, 0.2], ['flank', -1, 0.9]],
        [[...BLACK, 0.98], ['bars', 0, 0, 0.62, 0.045, 0.5, 0.25], ['flank', 0.2, 0.86]],
        [[...BLACK, 0.98], ['bars', 0, 0, 0.36, 0.05, -0.45, 0.25], ['flank', -1, 0.66]],
        [['#e8821c', 0.92], ['on', 7, 7]],
        ['snow', ['fan', -1, 0.72, 0.92]],
      ],
      pig: BLACK,
      cover: 1,
      legs: [[BONE, ['rings', 4, 0.5, 0.1]]],
      whip: '#e8883c',
    },
  },
  {
    id: 'tibee', sp: 'hybrid', name: 'Tibee', mark: 'Glassy dark head, white striped abdomen, orange tail',
    skin: {
      ...cari,
      base: ['mix', glass([0.16, 0.12, 0.08, 0.6], [0.08, 0.06, 0.045, 0.8]), 'snow', ['along', 0.345, 0.37, 0.05, 0]],
      marks: [
        [[...BLACK, 0.97], ['dots', 55, 0.3, 0.5, 0], ['on', 0, 0], 0.8],
        ['snow', ['band', 0.1, 0.135], ['flank', 0.1, 0.5], ['cloud', 30, 2, 0.4, 0.55]],
        [[...BLACK, 0.98], ['bars', 1, 5, 0.68, 0.13, 0.5, 0.4], ['flank', -1, 0.92]],
        [[...BLACK, 0.97], ['bars', 6, 6, 0.5, 0.26, 0.2, 0.2]],
        [['#e07a18', 0.9], ['on', 7, 7]],
        [['#d88a3c', 0.85], ['nose', -1, 2], 0.7],
      ],
      pig: '#8a4c1c',
      cover: 0.55,
      legs: [banded],
      whip: '#e8883c',
    },
  },
  {
    id: 'pinto', sp: 'hybrid', name: 'Spotted Head Pinto', mark: 'Black head with large white spots, white back',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        ['snow', ['along', 0.35, 0.37, 0.05, 0], ['fall', 0.86, 0.98, 'w + e * .6']],
        [[...BLACK, 0.98], ['bars', 1, 5, 0.86, 0.075, 0.1, 0.6], ['flank', 0.42, 1.2], ['worn', 16, 3, 0.45, 0.6, 1]],
        ['snow', ['on', 0, 0], ['dots', 15, 0.4, 0.9, 0.44], ['flank', -1, 0.66]],
        [['#c8a888', 0.92], ['on', 0, 0], ['flank', 0.68, 1.2]],
        [[...BLACK, 0.96], ['on', 0, 0], ['flank', 0.62, 1.2], ['dots', 62, 0.36, 0.95, 0]],
        ['snow', ['fan', -1, 0.5, 0.92]],
      ],
      pig: BLACK,
      cover: 0.7,
      legs: [[BONE, ['rings', 3, 0.45, 0.1]]],
      eggs: '#1c1a24',
    },
  },
  {
    id: 'zebra', sp: 'hybrid', name: 'Zebra Pinto', mark: 'Black with a white bar on each plate',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        ['snow', ['bars', 1, 5, 0.42, 0.17, 0.25, 0.12], ['flank', -1, 0.72]],
        ['snow', ['bars', 6, 6, 0.42, 0.12, 0, 0.1], ['flank', -1, 0.6]],
        ['snow', ['fan', -1, 0.72, 0.93]],
      ],
      pig: BLACK,
      cover: 1,
      eggs: '#1c1a24',
    },
  },
  {
    id: 'galaxy', sp: 'hybrid', name: 'Galaxy Pinto', mark: 'Fine white dots on the cheeks, white bars',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        [BONE, ['on', 0, 0], ['dots', 52, 0.3, 0.75, 0.6], ['flank', 0.2, 0.95]],
        ['snow', ['band', 0.366, 0.43], ['flank', -1, 0.78]],
        ['snow', ['bars', 3, 3, 0.4, 0.16, 0.2, 0.1], ['flank', -1, 0.62]],
        ['snow', ['band', 0.69, 0.75], ['flank', -1, 0.78]],
        ['snow', ['fan', -1, 0.62, 0.92]],
      ],
      pig: BLACK,
      cover: 1,
      legs: [[BONE, ['rings', 3, 0.28, 0.3]]],
      eggs: '#1c1a24',
    },
  },
  {
    id: 'fishbone', sp: 'hybrid', name: 'Galaxy Fishbone', mark: 'White stripe down the back with ribs',
    skin: {
      ...dark,
      base: NIGHT,
      marks: [
        [BONE, ['on', 0, 0], ['dots', 52, 0.3, 0.75, 0.6], ['flank', 0.24, 0.95]],
        ['snow', ['spine', 0.23], ['band', 0.09, 0.87]],
        ['snow', ['bars', 1, 6, 0.5, 0.1, 0.35, 0.12], ['flank', -1, 0.68]],
        ['snow', ['fan', -1, 0.62, 0.92]],
      ],
      pig: BLACK,
      cover: 1,
      legs: [[BONE, ['rings', 4, 0.4, 0.3]]],
      eggs: '#1c1a24',
    },
  },

  // Other species of cool soft water.
  {
    id: 'conghuensis', sp: 'conghuensis', name: 'Conghuensis', mark: 'Blue-black with faint white hoops',
    skin: {
      ...dark,
      base: ['ink', '#121a30', '#060810'],
      marks: [
        [['#aab6c6', 0.85], ['hem', 0.8, 0.92, 0.2], ['worn', 30, 5, 0.4, 0.66, 0.85], 0.6],
        [['#aab6c6', 0.85], ['band', 0.338, 0.352, 0.004, 0.6], ['worn', 30, 5, 0.4, 0.66, 0.85], 0.6],
        [['#c6d0dc', 0.95], ['nose', 0.3, 0.62], 0.85],
        [['#c6d0dc', 0.95], ['fan', -1, 0.36, 0.5], 0.75],
        [['#c6d0dc', 0.95], ['fan', -1, 0.82, 0.93], 0.75],
      ],
      pig: '#1c2740',
      cover: 0.8,
      eggs: '#2c2a30',
      male: { base: ['solid', '#2a3450', '#0e1420', 0.55, 0.2], cover: 0.4 },
    },
  },
  {
    id: 'trifasciata', sp: 'trifasciata', name: 'Trifasciata', mark: 'Three dark blue bands on a clear body',
    skin: {
      ...dark,
      base: glass([0.52, 0.52, 0.44, 0.26], [0.5, 0.47, 0.36, 0.38]),
      marks: [
        [['#2a1c10', 0.7], ['dots', 90, 0.22, 0.25, 0], 0.6],
        [['#0c1a38', 0.97], ['band', 0.318, 0.366, 0.005, 0.5], ['flank', -1, 0.86]],
        [['#0c1a38', 0.97], ['fall', 0.85, 1.15, 'abs(u - .562) / max(.001, .042 * (1.05 - w)) + e * .3']],
        [['#0c1a38', 0.97], ['fall', 0.85, 1.15, 'abs(u - .815) / max(.001, .05 * (1.15 - w)) + e * .3']],
      ],
      pig: '#6a5a40',
      eggs: '#5a4a2c',
    },
  },
  {
    id: 'venusta', sp: 'venusta', name: 'Bumblebee', mark: 'Dark head, middle and tail on white',
    skin: {
      ...dark,
      base: ['chalk', '#ded6c8'],
      marks: [
        [['ink', '#2e140c', '#120604'], ['band', 0.17, 0.358, 0.004, 0.5]],
        [['ink', '#2e140c', '#120604'], ['band', 0.52, 0.64, 0.004, 0.5]],
        [['#3a1a10', 0.9], ['spot', 0.125, 0.3, 0.014, 0.08]],
        [['ink', '#2e140c', '#120604'], ['nose', -1, 2]],
        [['ink', '#2e140c', '#120604'], ['fan', 0, -1, 0.5]],
        [['ink', '#2e140c', '#120604'], ['fan', 1, 0.3, 0.62]],
        [['ink', '#2e140c', '#120604'], ['fan', 2, 0.3, 0.62]],
      ],
      pig: '#5c3826',
      cover: 0.5,
      legs: [banded],
    },
  },
  {
    id: 'serrata', sp: 'serrata', name: 'Dalmatian', mark: 'Clear, sown with small black dots',
    skin: {
      ...dark,
      base: glass([0.56, 0.56, 0.42, 0.34], [0.5, 0.48, 0.3, 0.48]),
      marks: [
        [['#24425e', 0.7], ['bars', 3, 3, 0.55, 0.22, 0.1, 0.3], ['flank', -1, 0.7], 0.6],
        [['#100c10', 0.97], any(['dots', 54, 0.22, 0.9, 0], ['dots', 90, 0.22, 0.5, 3])],
        [['#d9772a', 0.8], ['on', 7, 7], ['smoothstep', 0, 0.5, 'lt']],
        [['#100c10', 0.95], ['on', 7, 7], ['dots', 60, 0.24, 0.6, 1]],
      ],
      pig: '#8a6a3c',
      legs: [[['#181010', 0.9], ['rings', 7, 0.2, 0]]],
    },
  },
  {
    id: 'cantonensis', sp: 'cantonensis', name: 'Cantonensis', mark: 'Plain and see-through, dark spots low on the side',
    skin: {
      ...dark,
      base: glass([0.52, 0.48, 0.34, 0.3], [0.44, 0.36, 0.2, 0.48]),
      marks: [
        [['#20120a', 0.92], ['rows', 9, 34, 0, 0.0034], ['flank', 0.42, 0.95]],
        [['#2c1a0e', 0.85], ['dots', 90, 0.2, 0.3, 0], 0.7],
        [['#b4682a', 0.75], ['on', 7, 7], ['smoothstep', 0, 0.4, 'lt']],
      ],
      pig: '#8a6438',
    },
  },
  {
    id: 'raccoon', sp: 'raccoon', name: 'Raccoon Tiger', mark: 'Bold dark bands on a pale body with white specks',
    skin: {
      ...dark,
      base: glass([0.68, 0.58, 0.5, 0.5], [0.72, 0.6, 0.5, 0.66]),
      marks: [
        [['#efe4da', 0.95], ['dots', 74, 0.26, 0.45, 2]],
        [['#b0452a', 0.9], ['dots', 88, 0.22, 0.2, 5]],
        [['ink', '#2c140e', '#100605'], ['slant', 0.165, 0.225, 0.09], ['flank', 0.3, 0.95]],
        [['ink', '#2c140e', '#100605'], ['slant', 0.325, 0.368, 0.07], ['flank', -1, 0.92]],
        [['ink', '#2c140e', '#100605'], ['slant', 0.545, 0.592, 0.05], ['flank', -1, 0.72]],
        [['ink', '#2c140e', '#100605'], ['spot', 0.565, 0.9, 0.016, 0.07]],
        [['ink', '#2c140e', '#100605'], ['slant', 0.725, 0.775, 0.03]],
        [['#2c140e', 0.8], ['fan', -1, 0.02, 0.2]],
      ],
      pig: '#7a3c28',
      cover: 0.55,
      legs: [banded],
    },
  },
  {
    id: 'leopard', sp: 'rubropunctata', name: 'Vietnam Leopard', mark: 'Even red-brown spots, orange nose and tail',
    skin: {
      ...dark,
      base: glass([0.62, 0.56, 0.46, 0.44], [0.64, 0.54, 0.42, 0.58]),
      marks: [
        [['#34100a', 0.97], ['dots', 42, 0.31, 0.92, 0]],
        [['#e8781c', 0.9], ['on', 7, 7], ['smoothstep', 0, 0.3, 'lt']],
        [['#e8781c', 0.92], ['nose', -1, 2]],
        [['#e8883c', 0.6], ['band', 0.02, 0.095], 0.8],
      ],
      pig: '#b06a34',
      blade: '#e8781c',
      bladeCover: 0.7,
      whip: '#e8e0d4',
      whips: '#f4efe8',
      ring: 0,
      eggs: '#7a4a24',
    },
  },
  {
    id: 'princess', sp: 'haivanensis', name: 'Princess Bee', mark: 'Freckled black front, white belts, no teeth',
    skin: {
      ...dark,
      base: ['mix', ['ink', '#1c1512', '#080605'], ['#6a5444', 0.75], ['on', 0, 0]],
      marks: [
        [['#0c0807', 0.97], ['on', 0, 0], ['dots', 58, 0.42, 0.97, 0]],
        [['#0c0807', 0.97], ['band', 0.31, 0.36]],
        [['chalk', '#ece6da'], ['band', 0.372, 0.42]],
        [['chalk', '#ece6da'], ['band', 0.452, 0.512]],
        [['chalk', '#ece6da'], ['band', 0.69, 0.74]],
        [['chalk', '#ece6da'], ['fan', -1, 0.62, 0.92]],
        [['chalk', '#ece6da'], ['band', 0.1, 0.125], ['flank', 0.05, 0.4]],
      ],
      pig: '#2c2019',
      cover: 0.8,
      legs: [banded],
    },
  },

  // The ancient lakes of Sulawesi.
  {
    id: 'dennerli', sp: 'dennerli', name: 'Cardinal', mark: 'Dark red with white dots, bright white claws',
    skin: {
      ...dark,
      base: ['ink', [0.27, 0.004, 0.014], [0.1, 0.001, 0.01]],
      marks: [
        [[0.04, 0.001, 0.014], ['along', 0.3, 0.6, 0.05, 0], ['cloud', 14, 5, 0.2, 0.6], 0.75],
        [['#e6ecf6', 0.98], ['dots', 27, 0.2, 0.75, 0.35], ['flank', 0.16, 0.9], ['band', 0.16, 0.76]],
        [['#f4f6fa', 0.99], ['spot', 0.835, 0.04, 0.02, 0.16]],
        [['#e6ecf6', 0.97], ['fan', 1, 0.72, 0.94]],
        [['#e6ecf6', 0.97], ['fan', 2, 0.72, 0.94]],
      ],
      pig: [0.3, 0.008, 0.012],
      cover: 1,
      claw: '#f2f2f2',
      claws: [[[0.3, 0.008, 0.012, 0.95], ['reach', -1, 0.4]]],
      blade: '#e4d4cc',
      scales: [[[0.36, 0.01, 0.012, 0.9], ['reach', 0.05, 0.42]]],
      whip: '#f2efec',
      whips: [0.42, 0.02, 0.016],
      ring: 0,
      eggs: '#4a0a10',
    },
  },
  {
    id: 'striata', sp: 'striata', name: 'Red Line', mark: 'Red with fine white lines along the side',
    skin: {
      ...dark,
      base: ['ink', [0.46, 0.012, 0.01], [0.24, 0.004, 0.005]],
      marks: [
        [['#f2e8e4', 0.97], ['lines', 9, 0.13, 0.5], ['flank', 0.16, 0.97], ['band', 0.075, 0.87]],
        [['#f2e8e4', 0.97], ['dots', 30, 0.26, 0.6, 0.2], ['flank', -1, 0.14], ['band', 0.09, 0.86]],
        [['#f4eeea', 0.97], ['fan', 1, 0.45, 0.7]],
        [['#f4eeea', 0.97], ['fan', 2, 0.45, 0.7]],
      ],
      pig: [0.46, 0.014, 0.012],
      cover: 0.95,
      claw: '#f2efec',
      claws: [[[0.46, 0.014, 0.012, 0.95], ['reach', -1, 0.3]]],
      whip: '#e8d8d0',
      ring: 0,
      eggs: '#5a1410',
    },
  },
  {
    id: 'woltereckae', sp: 'woltereckae', name: 'Towuti Harlequin', mark: 'Red-brown bands and a white side stripe',
    skin: {
      ...dark,
      base: ['chalk', '#e6d9cc'],
      marks: harlequin(['ink', '#6a1812', '#340806'], '#f6f2ec'),
      pig: '#7a2a20',
      cover: 0.8,
      legs: [[BONE, ['rings', 3, 0.35, 0.2]]],
      claw: '#f6f4f0',
      claws: [],
      whip: '#e0cfc4',
      eggs: '#3a1c12',
    },
  },
  {
    id: 'spongicola', sp: 'spongicola', name: 'Harlequin', mark: 'Tiny, chocolate bands on white',
    skin: {
      ...dark,
      base: ['chalk', '#eee6d8'],
      marks: [
        ...harlequin(['ink', '#3c2014', '#1a0c07'], '#f8f4ec'),
        [['chalk', '#f8f4ec'], ['spot', 0.565, 0.0, 0.03, 0.2]],
        [['#e8e4da', 0.35], ['fan', 0, -1, 1]],
      ],
      pig: '#6a4630',
      cover: 0.7,
      legs: [[BONE, ['rings', 3, 0.4, 0.2]]],
      claw: '#f6f4f0',
      claws: [[['#4a2a1a', 0.95], ['rings', 3, 0.22, 0.4]]],
      whip: '#e0d4c4',
      eggs: '#3a1c12',
    },
  },
  {
    id: 'glaubrechti', sp: 'glaubrechti', name: 'Red Orchid', mark: 'Brown-red under a white network',
    skin: {
      ...dark,
      eye: [0.2, 0.03, 0.02],
      base: ['ink', '#6e1f14', '#3a0d08'],
      marks: [
        [['#efe2d8', 0.95], ['net', 44, 3, 0.03], 0.8],
        [['#efe2d8', 0.95], ['bars', 1, 5, 0.9, 0.06, 0.1, 0.5], ['flank', -1, 0.5], ['worn', 26, 5, 0.5, 0.66, 1]],
        [['#efe2d8', 0.95], ['dots', 70, 0.26, 0.4, 0.4]],
        [['chalk', '#f4ece4'], ['band', 0.765, 0.815, 0.005, 1]],
        [['#efe2d8', 0.95], ['fan', -1, 0.72, 0.93]],
      ],
      pig: '#74241a',
      cover: 1,
      legs: [[BONE, ['rings', 6, 0.32, 0.2]]],
      whip: '#c89a88',
      eggs: '#4a2415',
    },
  },
  {
    id: 'spinata', sp: 'spinata', name: 'Goldflake', mark: 'Crimson with yellow belts and claws',
    skin: {
      ...dark,
      base: ['ink', [0.26, 0.004, 0.01], [0.1, 0.001, 0.004]],
      marks: [
        [['chalk', '#ffc61a'], ['band', 0.34, 0.36, 0.003, 0.5], ['flank', -1, 0.62]],
        [['chalk', '#ffc61a'], ['band', 0.512, 0.534, 0.003, 0.5], ['flank', -1, 0.55]],
        [['chalk', '#ffc61a'], ['band', 0.8, 0.84, 0.004, 1], ['flank', -1, 0.8]],
        [['chalk', '#ffc61a'], ['spot', 0.165, 0.55, 0.016, 0.09]],
        [['#ffc61a', 0.97], ['dots', 30, 0.17, 0.16, 0.7], ['flank', 0.3, 0.95]],
        [['chalk', '#ffc61a'], ['fan', 1, 0.72, 0.94]],
        [['chalk', '#ffc61a'], ['fan', 2, 0.72, 0.94]],
      ],
      pig: [0.46, 0.03, 0.01],
      cover: 1,
      claw: '#ffa51e',
      claws: [[[0.4, 0.008, 0.01, 0.95], ['reach', -1, 0.45]]],
      whips: '#f0ebe4',
      eggs: '#7a1410',
    },
  },
  {
    id: 'loehae', sp: 'loehae', name: 'Loehae', mark: 'Orange-red with three white belts',
    skin: {
      ...dark,
      base: ['ink', '#c43c18', '#7a1c0a'],
      marks: [
        [['chalk', '#f6eee4'], ['band', 0.34, 0.36, 0.003, 0.6], ['flank', -1, 0.6]],
        [['chalk', '#f6eee4'], ['band', 0.534, 0.556, 0.003, 0.6], ['flank', -1, 0.6]],
        [['chalk', '#f6eee4'], ['band', 0.806, 0.832, 0.003, 0.6]],
        [['#f6eee4', 0.96], ['dots', 74, 0.22, 0.4, 0.4]],
        [['#f6eee4', 0.97], ['fan', 1, 0.72, 0.94]],
        [['#f6eee4', 0.97], ['fan', 2, 0.72, 0.94]],
      ],
      pig: '#c24420',
      cover: 0.95,
      claws: [[BONE, ['reach', 0.75, 1.2]]],
      eggs: '#8a1c10',
    },
  },
  {
    id: 'holthuisi', sp: 'holthuisi', name: 'Matano Tiger', mark: 'Black-brown with cream hoops and mottling',
    skin: {
      ...cari,
      eye: [0.6, 0.22, 0.04],
      base: ['ink', '#22130e', '#0a0504'],
      marks: [
        [['chalk', '#ecdcbc'], ['bars', 1, 6, 0.42, 0.13, 0.15, 0.2], ['flank', -1, 0.86]],
        [['chalk', '#ecdcbc'], ['on', 0, 0], ['net', 20, 6, 0.05]],
        [['chalk', '#ecdcbc'], ['band', 0.335, 0.352, 0.004, 1]],
        [['chalk', '#ecdcbc'], ['fan', -1, 0.6, 0.92]],
      ],
      pig: '#6a2a18',
      cover: 1,
      legs: [[['#ecdcbc', 0.95], ['rings', 5, 0.42, 0.2]]],
      whip: '#a8744c',
      eggs: '#3a1c12',
    },
  },
  {
    id: 'ensifera', sp: 'ensifera', name: 'Ensifera', mark: 'Clear with a red spot on each side of the tail',
    skin: {
      ...dark,
      base: glass([0.64, 0.58, 0.38, 0.3], [0.66, 0.5, 0.24, 0.42]),
      marks: [
        [['#efe8d8', 0.9], ['dots', 46, 0.2, 0.3, 0.4]],
        [['#a8541c', 0.9], ['dots', 64, 0.22, 0.4, 4]],
        [['#d6160e', 0.98], ['fan', 2, 0.44, 0.78]],
      ],
      pig: '#b0a078',
      cover: 0.25,
      whips: '#c04a2c',
      whip: '#c8b48c',
      eggs: '#7a5a24',
    },
  },
  {
    id: 'caerulea', sp: 'caerulea', name: 'Blue Morph', mark: 'Clear pink-orange with blue legs and tail spots',
    skin: {
      ...dark,
      base: glass([0.8, 0.36, 0.2, 0.44], [0.8, 0.32, 0.14, 0.58]),
      marks: [
        [['#1c100c', 0.8], ['spot', 0.22, 0.42, 0.035, 0.16], 0.8],
        [['#2a70d8', 0.95], ['fan', 1, 0.3, 0.86]],
        [['#4a86d8', 0.92], ['nose', -1, 2]],
        [['#e07a40', 0.6], ['on', 7, 7], ['smoothstep', 0, 0.2, 'lt'], ['fan', 2, 0.1, 0.92], 0.7],
      ],
      pig: '#5c90cc',
      cover: 0.95,
      blade: '#7aa0d0',
      whips: '#e8762c',
      whip: '#d8a080',
      eggs: '#7a5a34',
    },
  },
  {
    id: 'profundicola', sp: 'profundicola', name: 'Profundicola', mark: 'Clear yellowish with two yellow belts',
    skin: {
      ...dark,
      base: glass([0.76, 0.56, 0.22, 0.4], [0.78, 0.5, 0.14, 0.54]),
      marks: [
        [['#f0bc18', 0.88], ['band', 0.53, 0.55, 0.005, 0.8], ['flank', -1, 0.86]],
        [['#f0bc18', 0.88], ['band', 0.735, 0.757, 0.005, 0.8], ['flank', -1, 0.86]],
        [['#e8d070', 0.7], ['dots', 60, 0.18, 0.25, 0], 0.7],
      ],
      pig: '#c8ae5c',
      cover: 0.3,
      eggs: '#2f7040',
    },
  },

  // Other species, some of them with larvae that need salt water.
  {
    id: 'amano', sp: 'multidentata', name: 'Amano', mark: 'Large and glassy, rows of red-brown dashes or dots',
    skin: {
      ...dark,
      base: glass([0.58, 0.56, 0.44, 0.29], [0.56, 0.52, 0.36, 0.41]),
      marks: [
        [['#3c100a', 0.97], ['rows', 6, 24, 0.016, 0.0038], ['flank', 0.3, 0.95], ['band', 0.09, 0.87]],
        ...amano,
      ],
      pig: '#8a6a44',
      cover: 0.3,
      whip: '#a8683c',
      eggs: '#5a6428',
      male: {
        marks: [
          [['#3c100a', 0.97], ['rows', 6, 28, 0, 0.0054], ['flank', 0.3, 0.95], ['band', 0.09, 0.87]],
          ...amano,
        ],
      },
    },
  },
  {
    id: 'rednose', sp: 'gracilirostris', name: 'Red Nose', mark: 'Glass-clear with a long red upturned rostrum',
    skin: {
      ...dark,
      base: glass([0.6, 0.62, 0.46, 0.2], [0.58, 0.58, 0.38, 0.28]),
      marks: [
        [['#e6dcae', 0.85], ['spine', 0.05], ['band', 0.09, 0.88]],
        [['#c02a18', 0.9], ['fall', 0.03, 0.05, 'abs(w - .6 + e * .08)'], ['band', 0.12, 0.88]],
        [['#d42012', 0.97], ['nose', -1, 2]],
        [['#c8402c', 0.7], ['on', 7, 7], ['smoothstep', 0.3, 0.7, 'lt'], 0.6],
      ],
      pig: '#b0a888',
      cover: 0.15,
      whip: '#c86a50',
      eggs: '#8a9a4c',
    },
  },
  {
    id: 'babaulti', sp: 'babaulti', name: 'Green Babaulti', mark: 'Bright yellow-green, see-through',
    skin: {
      ...cari,
      eye: [0.22, 0.09, 0.02],
      base: ['solid', '#9cb41e', '#658c14', 0.86, 0.3, 0.55, 1, 0.3],
      marks: [[['#c4cc3c', 0.85], ['spine', 0.09], ['band', 0.09, 0.9], 0.6]],
      dense: 0.92,
      pig: '#9ab028',
      cover: 0.7,
      ovary: '#9aa820',
      eggs: '#a8b42c',
    },
  },
  {
    id: 'babstripes', sp: 'babaulti', name: 'Babaulti Stripes', mark: 'Broad brown bands on a pale body, orange eyes',
    skin: {
      ...cari,
      eye: [0.95, 0.3, 0.01],
      base: glass([0.68, 0.58, 0.5, 0.6], [0.7, 0.58, 0.48, 0.74]),
      marks: [
        [['#2e180e', 0.95], ['bars', 1, 5, 0.62, 0.19, 0.15, 0.25], ['flank', -1, 0.86]],
        [['#2e180e', 0.95], ['bars', 6, 6, 0.32, 0.12, 0, 0.2]],
        [['#2e180e', 0.95], ['bars', 6, 6, 0.8, 0.1, 0, 0.2]],
        [['#2e180e', 0.94], ['slant', 0.2, 0.335, 0.12], ['flank', -1, 0.56]],
        [['#2e180e', 0.85], ['dots', 66, 0.28, 0.6, 0], ['on', 0, 0]],
        [['#4a2a18', 0.85], ['fan', -1, 0.36, 0.56]],
      ],
      pig: '#8a5c38',
      cover: 0.5,
      eggs: '#6a5a24',
    },
  },
  {
    id: 'ninja', sp: 'serratirostris', name: 'Ninja', mark: 'Deep red or brown with a cream belt, changes at will',
    skin: {
      ...dark,
      base: ['mix', ['ink', '#7a1c14', '#3a0c0a'], ['ink', '#4a2a1a', '#22120c'], ['cloud', 8, 4, 0.42, 0.62]],
      marks: [
        [['#ead9b8', 0.95], ['spine', 0.2], ['band', 0.07, 0.3], ['cloud', 26, 3, 0.36, 0.5]],
        [['#ead9b8', 0.95], ['band', 0.567, 0.592, 0.004, 1.2], ['flank', -1, 0.8]],
        [['#ead9b8', 0.9], ['hem', 0.82, 0.92, 0.5], ['worn', 24, 5, 0.42, 0.55, 1], ['flank', 0.3, 1.2]],
        [['#ead9b8', 0.9], ['dots', 60, 0.24, 0.3, 0.4], ['on', 0, 0]],
        [['#ead9b8', 0.9], ['fan', -1, 0.62, 0.9]],
      ],
      pig: '#6a2418',
      cover: 0.7,
      legs: [[['#ead9b8', 0.9], ['rings', 5, 0.35, 0.2]]],
      eggs: '#5c4a24',
    },
  },
  {
    id: 'typus', sp: 'typus', name: 'Typus', mark: 'Speckled brown with a pale back stripe, smooth rostrum',
    skin: {
      ...dark,
      base: ['mottle', [0.5, 0.36, 0.24, 0.48], [0.26, 0.15, 0.09, 0.76], 16, 0.36, 0.66],
      marks: [
        [['#2a140c', 0.93], any(['dots', 60, 0.24, 0.5, 0], ['dots', 120, 0.24, 0.5, 3])],
        [['#e2cfa8', 0.88], ['spine', 0.08], ['band', 0.07, 0.89]],
      ],
      pig: '#7a4a2c',
      cover: 0.45,
      eggs: '#5c4a24',
    },
  },
  {
    id: 'malawa', sp: 'parvidentata', name: 'Malawa', mark: 'Small and clear with narrow dark hoops',
    skin: {
      ...dark,
      base: glass([0.56, 0.54, 0.44, 0.28], [0.5, 0.46, 0.34, 0.4]),
      marks: [
        [['#1c1410', 0.92], ['bars', 1, 6, 0.78, 0.075, 0.1, 0.2], ['flank', -1, 0.86], ['worn', 30, 3, 0.55, 0.7, 0.8]],
        [['#ece6da', 0.88], ['bars', 1, 6, 0.6, 0.06, 0.1, 0.2], ['flank', -1, 0.7], ['worn', 30, 5, 0.5, 0.66, 0.9]],
        [['#1c1410', 0.92], ['band', 0.335, 0.352, 0.004, 1], ['flank', -1, 0.86]],
        [['#1c1410', 0.9], ['dots', 74, 0.24, 0.45, 0], ['on', 0, 0]],
        [['#1c1410', 0.85], ['fan', -1, 0.3, 0.44]],
      ],
      pig: '#6a5a48',
      legs: [[['#1c1410', 0.85], ['rings', 5, 0.25, 0.2]]],
      eggs: '#5a5228',
    },
  },
  {
    id: 'mandarin', sp: 'thambipillai', name: 'Mandarin', mark: 'Bright even orange, large',
    skin: {
      ...dark,
      base: ['solid', '#f2721a', '#d04e0c', 0.95, 0.2, 0.7, 1, 0.1],
      dense: 0.92,
      pig: '#ee7420',
      cover: 0.8,
      whips: '#efe2d4',
      ovary: '#a8400c',
      eggs: '#b0561a',
    },
  },
];

// The moss that keepers put with shrimp of soft water, and with the others.
export const mossOf = (kind) => (kind === 'soft' ? 'christmas' : 'java');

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
  java: {
    name: 'Taxiphyllum barbieri',
    note: 'Java moss: loose, unevenly branched shoots on wood and stone, bright at the tips',
  },
  christmas: {
    name: 'Vesicularia montagnei',
    note: 'Christmas moss: hanging fronds like small fir branches that lie over each other',
  },
};

export const STONES = {
  ryuoh: { name: 'Ryuoh stone', note: 'Seiryu type: slate grey limestone, sharp folds, white calcite veins' },
  ohko: { name: 'Ohko stone', note: 'Dragon stone: ochre claystone, scaled by deep pits' },
  lava: { name: 'Lava rock', note: 'Basalt scoria: rust to black, full of gas pores' },
};
