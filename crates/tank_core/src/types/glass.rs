//! Panes that were cleaned only in part.
//!
//! What grows on a pane, in grams, stays in the habitat pools. A pane that was cleaned in part also
//! has a grid of [`GLASS_COLUMNS`] by [`GLASS_ROWS`] cells, which says how that stock lies: cells
//! with the same past share a [`GlassPatch`]. An evenly grown pane has no patches.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{find_habitat, HabitatEntry, HabitatKind, SimError};
use crate::bounds::check_range;

pub const GLASS_COLUMNS: usize = 32;
pub const GLASS_ROWS: usize = 20;
/// More differences than these on one pane are not kept: the two closest patches become one.
pub(crate) const MAX_GLASS_PATCHES: usize = 6;
/// Within an hour a pane may have more, for care that goes on. Thorough wipes never join what
/// differs here: each patch lies as it did, or as it does once wiped.
pub(crate) const MAX_PATCHES_IN_HOUR: usize = 2 * MAX_GLASS_PATCHES;
/// Patches whose algae and biofilm are this close, in g/m², are one. Deep green is 6 g/m².
const ALIKE_G_PER_M2: f64 = 0.01;

/// Cells of a pane between the bottom and the water line, one number per row from the top. The
/// lowest bit is the first column: at the left end of the tank on the front and the back pane, and
/// at the back on the left and the right one.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlassCells(pub [u32; GLASS_ROWS]);

impl GlassCells {
    pub const NONE: Self = Self([0; GLASS_ROWS]);
    pub const ALL: Self = Self([u32::MAX; GLASS_ROWS]);

    /// Whether that cell is one of them. A pane has no others than [`GLASS_COLUMNS`] by [`GLASS_ROWS`].
    pub fn has(&self, column: usize, row: usize) -> bool {
        let row = self.0.get(row);
        row.is_some_and(|row| column < GLASS_COLUMNS && row >> column & 1 == 1)
    }

    /// Part of the pane that the cells cover.
    pub fn share(&self) -> f64 {
        let cells: u32 = self.0.iter().map(|row| row.count_ones()).sum();
        f64::from(cells) / (GLASS_COLUMNS * GLASS_ROWS) as f64
    }

    pub fn and(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|row| self.0[row] & other.0[row]))
    }

    pub fn or(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|row| self.0[row] | other.0[row]))
    }

    pub fn without(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|row| self.0[row] & !other.0[row]))
    }
}

/// The part of a pane that a keeper cleans.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum GlassPart {
    #[default]
    Whole,
    /// Half the width and half the height, around the centre.
    Middle,
    UpperHalf,
    LowerHalf,
    /// Where the pane was rubbed.
    Cells(GlassCells),
}

impl GlassPart {
    /// The parts that have a name.
    pub const NAMED: [Self; 4] = [Self::Whole, Self::Middle, Self::UpperHalf, Self::LowerHalf];

    pub fn is_whole(&self) -> bool {
        *self == Self::Whole
    }

    pub fn cells(&self) -> GlassCells {
        let rows = |from: usize, to: usize, cells: u32| {
            GlassCells(std::array::from_fn(|row| {
                if (from..to).contains(&row) {
                    cells
                } else {
                    0
                }
            }))
        };
        match self {
            Self::Whole => GlassCells::ALL,
            Self::Middle => rows(GLASS_ROWS / 4, GLASS_ROWS * 3 / 4, 0x00ff_ff00),
            Self::UpperHalf => rows(0, GLASS_ROWS / 2, u32::MAX),
            Self::LowerHalf => rows(GLASS_ROWS / 2, GLASS_ROWS, u32::MAX),
            Self::Cells(cells) => *cells,
        }
    }
}

impl std::fmt::Display for GlassPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Whole => f.write_str("whole"),
            Self::Middle => f.write_str("middle"),
            Self::UpperHalf => f.write_str("upper half"),
            Self::LowerHalf => f.write_str("lower half"),
            Self::Cells(cells) => write!(f, "{:.0}% of it rubbed", cells.share() * 100.0),
        }
    }
}

/// Cells of one pane that carry the same growth.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(from = "Kept")]
pub struct GlassPatch {
    pub(crate) cells: GlassCells,
    /// How thick the algae lie, as a multiple of the mean of the pane.
    pub algae: f64,
    /// The same of the biofilm.
    pub biofilm: f64,
    /// The share of the pane that `cells` cover, which every hour asks for many times.
    #[serde(skip)]
    share: f64,
}

/// A patch as a save has it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    cells: GlassCells,
    algae: f64,
    biofilm: f64,
}

impl From<Kept> for GlassPatch {
    fn from(kept: Kept) -> Self {
        Self::new(kept.cells, kept.algae, kept.biofilm)
    }
}

pub type GlassPatches = BTreeMap<HabitatKind, Vec<GlassPatch>>;

/// One of the two layers on a pane.
#[derive(Clone, Copy)]
pub(crate) enum Layer {
    Algae,
    Biofilm,
}

impl GlassPatch {
    pub fn new(cells: GlassCells, algae: f64, biofilm: f64) -> Self {
        Self {
            cells,
            algae,
            biofilm,
            share: cells.share(),
        }
    }

    /// They are set once, with the share that they cover.
    pub fn cells(&self) -> &GlassCells {
        &self.cells
    }

    pub fn share(&self) -> f64 {
        self.share
    }

    pub(crate) fn layer(&mut self, layer: Layer) -> &mut f64 {
        match layer {
            Layer::Algae => &mut self.algae,
            Layer::Biofilm => &mut self.biofilm,
        }
    }
}

pub(crate) fn validate(panes: &GlassPatches) -> Result<(), SimError> {
    const CELLS: f64 = (GLASS_COLUMNS * GLASS_ROWS) as f64;
    const WHOLE: std::ops::RangeInclusive<f64> = 1.0 - 1e-9..=1.0 + 1e-9;
    for (kind, patches) in panes {
        let count = patches.len() as f64;
        check_range(
            "glass_patches[*].len",
            count,
            2.0..=MAX_GLASS_PATCHES as f64,
        )?;
        let mut odd = [0; GLASS_ROWS];
        let (mut share, mut algae, mut biofilm) = (0.0, 0.0, 0.0);
        let (mut smallest, mut thinnest) = (1.0_f64, 0.0_f64);
        for patch in patches {
            for (odd, cells) in odd.iter_mut().zip(patch.cells.0) {
                *odd ^= cells;
            }
            smallest = smallest.min(patch.share);
            thinnest = thinnest.min(patch.algae).min(patch.biofilm);
            share += patch.share;
            algae += patch.share * patch.algae;
            biofilm += patch.share * patch.biofilm;
        }
        // Each cell is in an odd number of patches, and as many are taken as there are: in one each.
        let of_glass = kind.is_hard() && *kind != HabitatKind::Hardscape;
        let everywhere = odd.iter().fold(u32::MAX, |all, row| all & row) == u32::MAX;
        let covered = if of_glass && everywhere { share } else { 0.0 };
        check_range("glass_patches[*].cells", smallest, 1.0 / CELLS..=1.0)?;
        check_range("glass_patches[*].cells", covered, WHOLE)?;
        // None is negative and the mean is 1, which bounds each, and a value that is no number
        // leaves no mean.
        check_range("glass_patches[*]", thinnest, 0.0..=0.0)?;
        check_range("glass_patches[*].algae", algae, WHOLE)?;
        check_range("glass_patches[*].biofilm", biofilm, WHOLE)?;
    }
    Ok(())
}

/// Divide the patches where `wiped` ends. No patches stand for one that covers the pane.
pub(crate) fn split(patches: &mut Vec<GlassPatch>, wiped: &GlassCells) {
    if patches.is_empty() {
        patches.push(GlassPatch::new(GlassCells::ALL, 1.0, 1.0));
    }
    *patches = patches
        .iter()
        .flat_map(|patch| {
            [patch.cells.and(wiped), patch.cells.without(wiped)]
                .map(|cells| GlassPatch::new(cells, patch.algae, patch.biofilm))
        })
        .filter(|patch| patch.cells != GlassCells::NONE)
        .collect();
}

/// Make the thicknesses of a layer multiples of their mean again.
pub(crate) fn scale_to_mean(patches: &mut [GlassPatch], layer: Layer) {
    let mean: f64 = patches
        .iter_mut()
        .map(|patch| patch.share * *patch.layer(layer))
        .sum();
    let scale = 1.0 / mean;
    for patch in patches {
        let thick = patch.layer(layer);
        *thick = if scale.is_finite() {
            *thick * scale
        } else {
            1.0
        };
    }
}

/// A surface that is grown over evenly: a habitat, or a patch of a pane.
#[derive(Clone, Copy)]
pub(crate) struct Surface {
    pub kind: HabitatKind,
    pub area_m2: f64,
    pub algae_g: f64,
}

pub(crate) fn algae_surfaces(
    pools: &BTreeMap<HabitatKind, f64>,
    patches: &GlassPatches,
    registry: &[HabitatEntry],
) -> Vec<Surface> {
    let more: usize = patches.values().map(Vec::len).sum();
    let mut surfaces = Vec::with_capacity(pools.len() + more);
    for (&kind, &algae_g) in pools {
        let area_m2 = find_habitat(registry, kind)
            .map_or(0.0, |habitat| habitat.colonizable_area_cm2 / 10_000.0);
        let whole = Surface {
            kind,
            area_m2,
            algae_g,
        };
        match patches.get(&kind) {
            None => surfaces.push(whole),
            Some(patches) => surfaces.extend(patches.iter().map(|patch| Surface {
                kind,
                area_m2: area_m2 * patch.share,
                algae_g: algae_g * patch.share * patch.algae,
            })),
        }
    }
    surfaces
}

/// Put back what [`algae_surfaces`] gave, in the same order.
pub(crate) fn store_algae(
    pools: &mut BTreeMap<HabitatKind, f64>,
    patches: &mut GlassPatches,
    surfaces: &[Surface],
) {
    for one in surfaces.chunk_by(|a, b| a.kind == b.kind) {
        let kind = one[0].kind;
        pools.insert(kind, one.iter().map(|surface| surface.algae_g).sum());
        if let Some(patches) = patches.get_mut(&kind) {
            for (patch, surface) in patches.iter_mut().zip(one) {
                patch.algae = surface.algae_g / patch.share;
            }
            scale_to_mean(patches, Layer::Algae);
        }
    }
}

/// Make one of patches that are alike, and of the closest while there are too many. A pane that is
/// even again loses its patches. `algae` and `biofilm` are the means of the pane, in g/m².
pub(crate) fn join_alike(patches: &mut Vec<GlassPatch>, [algae, biofilm]: [f64; 2]) {
    join(patches, [algae, biofilm], MAX_GLASS_PATCHES, ALIKE_G_PER_M2);
    // Which of two equal joins comes first is down to the last digit, where native and browser differ.
    patches.sort_unstable_by_key(|patch| patch.cells.0);
    if patches.len() == 1 {
        patches.clear();
    }
}

/// Join the closest patches while there are more than `most`, or two within `alike` g/m² (none are
/// within less than 0).
pub(crate) fn join(
    patches: &mut Vec<GlassPatch>,
    [algae, biofilm]: [f64; 2],
    most: usize,
    alike: f64,
) {
    while patches.len() > 1 {
        // What joining two would misplace, and whether they differ by more than anyone can see.
        let mut closest = (f64::INFINITY, false, 0, 0);
        for (j, b) in patches.iter().enumerate() {
            for (i, a) in patches[..j].iter().enumerate() {
                let apart = ((a.algae - b.algae) * algae).abs();
                let apart = apart.max(((a.biofilm - b.biofilm) * biofilm).abs());
                let (m, n) = (a.share, b.share);
                let cost = apart * apart * m * n / (m + n);
                let alike = apart <= alike;
                if (!alike, cost) < (!closest.1, closest.0) {
                    closest = (cost, alike, i, j);
                }
            }
        }
        let (_, alike, i, j) = closest;
        if !alike && patches.len() <= most {
            return;
        }
        let (a, b) = (patches[i], patches.swap_remove(j));
        let (m, n) = (a.share, b.share);
        let mix = |a: f64, b: f64| (a * m + b * n) / (m + n);
        let cells = a.cells.or(&b.cells);
        patches[i] = GlassPatch::new(cells, mix(a.algae, b.algae), mix(a.biofilm, b.biofilm));
    }
}
