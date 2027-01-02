use serde::{Deserialize, Deserializer, Serialize};

use super::{
    TankState, DEFAULT_SHRIMP_BODY_CARBON_MG_PER_G_WET_MASS,
    DEFAULT_SHRIMP_BODY_NITROGEN_MG_PER_G_WET_MASS,
};

/// Wet mass of a full-grown shrimp (grams).
pub const ADULT_SHRIMP_BIOMASS_G: f64 = 0.12;
/// Wet mass at which a shrimp is grown up (grams).
///
/// *Neocaridina davidi* shows ovaries from about 40 mg on, and first eggs at 60 to 120 mg, from day 50 on (Tropea and
/// others 2015, doi:10.1371/journal.pone.0119468). This lies between them.
pub const MATURE_SHRIMP_BIOMASS_G: f64 = 0.05;
/// Wet mass at which a juvenile becomes a sub-adult (grams), about where the curve of growth has it after three
/// fifths of the days to maturity.
pub const SUB_ADULT_SHRIMP_BIOMASS_G: f64 = 0.024;
/// Average wet mass of one juvenile shrimp (grams).
pub const JUVENILE_SHRIMP_BIOMASS_G: f64 = 0.0002;

/// Nitrogen of plants that lack none: mg N per modeled gram of dry plant biomass.
pub const PLANT_N_MG_PER_G_BIOMASS: f64 = 28.0;
/// Algae nitrogen content: mg N per gram wet biomass.
pub const ALGAE_N_MG_PER_G_BIOMASS: f64 = 35.0;

/// Phosphorus content in mg P per gram of algae biomass, and of plants that lack none.
pub const PLANT_P_MG_PER_G_BIOMASS: f64 = 4.0;
pub const ALGAE_P_MG_PER_G_BIOMASS: f64 = 5.0;
/// Nitrogen and phosphorus of a gram of plant that lacks none, mg.
pub const FULL_PLANT_TISSUE: [f64; 2] = [PLANT_N_MG_PER_G_BIOMASS, PLANT_P_MG_PER_G_BIOMASS];
/// The least that a gram of plant lives with, mg. Growth ends there.
pub const LEAST_PLANT_TISSUE: [f64; 2] = [10.0, 0.8];
/// Approximate 60:1 molar microbial C:P at 172.4 mg C per modeled gram.
pub const MICROBE_P_MG_PER_G_BIOMASS: f64 = 7.4;

/// Dry macrophyte tissue at 18 mol C per mol N, converted to mg N per mg C.
pub const PLANT_N_TO_C_RATIO: f64 = 14.007 / (18.0 * 12.011);
/// Algal tissue mass ratio, independent of feed composition.
pub const ALGAE_N_TO_C_RATIO: f64 = 0.16;
/// All microbial guilds share the legacy live-biomass composition.
pub const MICROBE_N_TO_C_RATIO: f64 = 0.16;

/// Provenance for code-resident composition constants, outside the saved presets.
pub fn composition_param_meta() -> std::collections::BTreeMap<String, super::ParamMeta> {
    let mut meta: std::collections::BTreeMap<_, _> = ["algae_n_to_c_ratio", "microbe_n_to_c_ratio"]
        .into_iter()
        .map(|name| {
            (
            name.to_owned(),
            super::ParamMeta {
                unit: Some("mg N/mg C".into()),
                confidence: Some(super::ConfidenceLevel::Heuristic),
                source: Some(
                    "v0.6 default tissue projection, retained for v0.7 W0 (docs/impl_spec_v0.7.md)"
                        .into(),
                ),
                notes: Some("Compatibility value pending independent tissue data.".into()),
                valid_range: None,
            },
        )
        })
        .collect();
    meta.insert("plant_n_to_c_ratio".into(), super::ParamMeta {
        unit: Some("mg N/mg C".into()),
        confidence: Some(super::ConfidenceLevel::Heuristic),
        source: Some("Duarte (1992), Nutrient concentration of aquatic plants: patterns across species, Limnology and Oceanography 37:882–889, doi:10.4319/lo.1992.37.4.0882".into()),
        notes: Some("18 mol C/mol N is a representative macrophyte value in the 15–30 design band. Convert to N:C by mass as 14.007 / (18 × 12.011). A model gram is dry plant tissue. Species and nutrient supply affect the ratio.".into()),
        valid_range: Some([14.007 / (30.0 * 12.011), 14.007 / (15.0 * 12.011)]),
    });
    for (name, source, notes) in [
        ("plant_p_mg_per_g_biomass", "docs/impl_spec_v0.7.md, W1b", "P of macrophytes that lack none; inherited uptake coefficient."),
        ("algae_p_mg_per_g_biomass", "docs/impl_spec_v0.7.md, W1b", "Fixed algae tissue P; inherited uptake coefficient."),
        ("microbe_p_mg_per_g_biomass", "Cleveland & Liptzin (2007), Biogeochemistry 85:235–252", "Soil microbial C:P is a proxy for aquarium guilds. 60 mol C/mol P at 172.4 mg C per model gram gives 7.4 mg P."),
    ] {
        meta.insert(name.into(), super::ParamMeta {
            unit: Some("mg P/g biomass".into()),
            confidence: Some(super::ConfidenceLevel::Heuristic),
            source: Some(source.into()),
            notes: Some(notes.into()),
            valid_range: None,
        });
    }
    for (name, unit, range) in [
        (
            "least_plant_n_mg_per_g_biomass",
            "mg N/g biomass",
            [7.0, 13.0],
        ),
        (
            "least_plant_p_mg_per_g_biomass",
            "mg P/g biomass",
            [0.5, 1.3],
        ),
    ] {
        meta.insert(name.into(), super::ParamMeta {
            unit: Some(unit.into()),
            confidence: Some(super::ConfidenceLevel::Literature),
            source: Some("PCLake 6.13.16, parameters cNDVegMin and cPDVegMin of submerged plants (github.com/pcmodel/PCModel)".into()),
            notes: Some("Growth follows (1 - least/held) / (1 - least/full) of the scarcer element, as there. The range reaches from below the model's value to the 1.3% N and 0.13% P under which growth falls short (Gerloff & Krombholz 1966, abstract).".into()),
            valid_range: Some(range),
        });
    }
    meta
}

/// Independent organic inventory in elemental milligrams.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct OrganicMass {
    pub n_mg: f64,
    pub c_mg: f64,
    pub p_mg: f64,
}

impl OrganicMass {
    pub fn from_nc(n_mg: f64, c_mg: f64) -> Self {
        Self {
            n_mg,
            c_mg,
            p_mg: 0.0,
        }
    }

    /// Project N and C of a new feed input or a legacy scalar.
    pub fn from_grams(mass_g: f64, n_to_c_ratio: f64) -> Self {
        let nitrogen_mg = organic_nitrogen_mg(mass_g, n_to_c_ratio);
        let carbon_mg = organic_carbon_mg(mass_g, n_to_c_ratio);
        if mass_g.is_finite() {
            // Saturate a finite scalar at the component's representable limit.
            // Tank admission applies its substantially smaller inventory bounds.
            Self::from_nc(nitrogen_mg.min(f64::MAX), carbon_mg.min(f64::MAX))
        } else {
            Self::from_nc(nitrogen_mg, carbon_mg)
        }
    }

    pub fn feed(grams: f64, params: &super::ProcessParams) -> Self {
        Self {
            p_mg: grams.max(0.0) * params.feed_phosphorus_mg_per_g,
            ..Self::from_grams(grams, params.feed_n_to_c_ratio)
        }
    }

    /// Initialize a legacy or synthetic reserve derived from N and C alone.
    /// Its P can fund the same wet body mass as the existing N and C.
    #[must_use]
    pub fn with_shrimp_reserve_phosphorus(self, params: &super::ShrimpRuntimeParams) -> Self {
        let body = Self::shrimp(1.0, params);
        Self {
            p_mg: (self.n_mg / body.n_mg).min(self.c_mg / body.c_mg) * body.p_mg,
            ..self
        }
    }

    /// Wet body that this can build, by the element that is scarcest in it.
    pub(crate) fn shrimp_body_g(self, params: &super::ShrimpRuntimeParams) -> f64 {
        let body = Self::shrimp(1.0, params);
        (self.n_mg / body.n_mg)
            .min(self.c_mg / body.c_mg)
            .min(self.p_mg / body.p_mg)
    }

    /// Of plants with so much nitrogen and phosphorus in a gram, mg.
    pub fn plant(biomass_g: f64, tissue_mg_per_g: [f64; 2]) -> Self {
        let [n_mg, p_mg] = tissue_mg_per_g.map(|content| biomass_g.max(0.0) * content);
        Self {
            n_mg,
            c_mg: plant_carbon_mg(biomass_g),
            p_mg,
        }
    }

    pub fn algae(biomass_g: f64) -> Self {
        Self {
            n_mg: algae_nitrogen_mg(biomass_g),
            c_mg: algae_carbon_mg(biomass_g),
            p_mg: algae_phosphorus_mg(biomass_g),
        }
    }

    pub fn microbe(biomass_g: f64) -> Self {
        Self {
            n_mg: live_biomass_nitrogen_mg(biomass_g, MICROBE_N_TO_C_RATIO),
            c_mg: live_biomass_carbon_mg(biomass_g, MICROBE_N_TO_C_RATIO),
            p_mg: biomass_g.max(0.0) * MICROBE_P_MG_PER_G_BIOMASS,
        }
    }

    pub fn shrimp(biomass_g: f64, params: &super::ShrimpRuntimeParams) -> Self {
        Self {
            n_mg: shrimp_body_nitrogen_mg(biomass_g, params.body_nitrogen_mg_per_g_wet_mass),
            c_mg: shrimp_body_carbon_mg(biomass_g, params.body_carbon_mg_per_g_wet_mass),
            p_mg: biomass_g.max(0.0) * params.body_phosphorus_mg_per_g_wet_mass,
        }
    }

    /// Legacy organic gram view counts only nitrogen and carbon.
    pub fn dry_mass_g(&self) -> f64 {
        (self.n_mg + self.c_mg) / 1000.0
    }

    #[must_use]
    pub fn scale(self, fraction: f64) -> Self {
        let f = fraction.clamp(0.0, 1.0);
        Self {
            n_mg: self.n_mg * f,
            c_mg: self.c_mg * f,
            p_mg: self.p_mg * f,
        }
    }

    /// Return (kept, removed), computing the remainder by subtraction.
    pub fn split(self, removed_fraction: f64) -> (Self, Self) {
        let removed = self.scale(removed_fraction);
        (self - removed, removed)
    }

    pub fn take_fraction(&mut self, fraction: f64) -> Self {
        let (kept, removed) = self.split(fraction);
        *self = kept;
        removed
    }

    pub fn is_finite(&self) -> bool {
        self.n_mg.is_finite() && self.c_mg.is_finite() && self.p_mg.is_finite()
    }

    pub fn has_negative(&self) -> bool {
        self.n_mg < 0.0 || self.c_mg < 0.0 || self.p_mg < 0.0
    }
}

impl std::ops::Add for OrganicMass {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            n_mg: self.n_mg + rhs.n_mg,
            c_mg: self.c_mg + rhs.c_mg,
            p_mg: self.p_mg + rhs.p_mg,
        }
    }
}

impl std::ops::AddAssign for OrganicMass {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl std::ops::Sub for OrganicMass {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            n_mg: self.n_mg - rhs.n_mg,
            c_mg: self.c_mg - rhs.c_mg,
            p_mg: self.p_mg - rhs.p_mg,
        }
    }
}

/// Fraction of wet mass that is metabolizable organic matter for generic
/// live-biomass bookkeeping. Shrimp body biomass now uses species-specific
/// composition fields from `ShrimpRuntimeParams`; this constant still governs
/// generic microbe biomass accounting.
pub const LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G: f64 = 0.20;

/// Default shrimp body N content: mg N per gram wet mass.
pub const SHRIMP_N_MG_PER_G_WET_MASS: f64 = DEFAULT_SHRIMP_BODY_NITROGEN_MG_PER_G_WET_MASS;

/// Default shrimp body C content: mg C per gram wet mass.
pub const SHRIMP_C_MG_PER_G_WET_MASS: f64 = DEFAULT_SHRIMP_BODY_CARBON_MG_PER_G_WET_MASS;

const DEFAULT_N_TO_C_RATIO: f64 = 0.16;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct ElementBudget {
    pub in_mg: f64,
    pub out_mg: f64,
}

impl ElementBudget {
    pub fn from_delta(delta_mg: f64) -> Self {
        if delta_mg >= 0.0 {
            Self {
                in_mg: delta_mg,
                out_mg: 0.0,
            }
        } else {
            Self {
                in_mg: 0.0,
                out_mg: -delta_mg,
            }
        }
    }

    pub fn net_mg(&self) -> f64 {
        self.in_mg - self.out_mg
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum BudgetRecordingKind {
    #[default]
    Snapshot,
    Explicit,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct BudgetDelta {
    pub nitrogen: ElementBudget,
    pub carbon: ElementBudget,
    pub oxygen: ElementBudget,
    #[serde(default)]
    pub phosphorus: ElementBudget,
}

impl BudgetDelta {
    pub(crate) fn organic_transfer(mass: OrganicMass, direction: f64) -> Self {
        Self {
            nitrogen: ElementBudget::from_delta(direction * mass.n_mg),
            carbon: ElementBudget::from_delta(direction * mass.c_mg),
            phosphorus: ElementBudget::from_delta(direction * mass.p_mg),
            ..Self::default()
        }
    }

    pub fn between(before: BudgetTotals, after: BudgetTotals) -> Self {
        Self {
            nitrogen: ElementBudget::from_delta(after.nitrogen_mg - before.nitrogen_mg),
            carbon: ElementBudget::from_delta(after.carbon_mg - before.carbon_mg),
            oxygen: ElementBudget::from_delta(after.oxygen_mg - before.oxygen_mg),
            phosphorus: ElementBudget::from_delta(after.phosphorus_mg - before.phosphorus_mg),
        }
    }

    pub(crate) fn from_snapshots(before: &BudgetSnapshot, after: &BudgetSnapshot) -> Self {
        Self {
            nitrogen: gross_element_budget(&before.nitrogen_components, &after.nitrogen_components),
            carbon: gross_element_budget(&before.carbon_components, &after.carbon_components),
            phosphorus: gross_element_budget(
                &before.phosphorus_components,
                &after.phosphorus_components,
            ),
            oxygen: ElementBudget::from_delta(after.totals.oxygen_mg - before.totals.oxygen_mg),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct BudgetTotals {
    pub nitrogen_mg: f64,
    pub carbon_mg: f64,
    pub oxygen_mg: f64,
    #[serde(default)]
    pub phosphorus_mg: f64,
}

impl BudgetTotals {
    pub fn from_state(state: &TankState) -> Self {
        BudgetSnapshot::from_state(state).totals
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BudgetComponent {
    pub label: &'static str,
    pub amount_mg: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BudgetSnapshot {
    pub totals: BudgetTotals,
    pub nitrogen_components: [BudgetComponent; 27],
    pub phosphorus_components: [BudgetComponent; 22],
    pub carbon_components: [BudgetComponent; 22],
}

impl BudgetSnapshot {
    pub fn from_state(state: &TankState) -> Self {
        let nitrogen_components = nitrogen_budget_components(state);
        let carbon_components = carbon_budget_components(state);
        let phosphorus_components = phosphorus_budget_components(state);
        Self {
            totals: BudgetTotals {
                nitrogen_mg: sum_components_mg(&nitrogen_components),
                carbon_mg: sum_components_mg(&carbon_components),
                phosphorus_mg: sum_components_mg(&phosphorus_components),
                // Negative DO discarded by normalization is recorded separately.
                oxygen_mg: state.water.dissolved_oxygen_mg_total.max(0.0),
            },
            nitrogen_components,
            carbon_components,
            phosphorus_components,
        }
    }
}

/// Unit tag for scalar budget metrics that sit alongside the conserved element
/// ledger.
///
/// `ElementBudget` tracks elemental mass in mg.
/// Scalar diagnostics such as alkalinity therefore use
/// `BudgetMetric` plus an explicit unit tag instead of overloading the element
/// budget surface.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum BudgetMetricUnit {
    #[default]
    Unitless,
    Milligrams,
    MilliEquivalents,
    Grams,
    Centimeters,
}

impl BudgetMetricUnit {
    pub fn infer_from_label(label: &str) -> Self {
        if label.contains("_meq") || label.contains(".alkalinity_meq.") {
            Self::MilliEquivalents
        } else if label.contains("_mg") {
            Self::Milligrams
        } else if label.ends_with("_g") {
            Self::Grams
        } else if label.ends_with("_cm") {
            Self::Centimeters
        } else {
            Self::Unitless
        }
    }
}

/// Optional per-stage scalar diagnostics that complement element budgets.
///
/// These are for tracked quantities that matter for attribution and debugging
/// but are not part of the conserved N/C/O element ledger, such as alkalinity
/// deltas or future denitrification return bookkeeping.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BudgetMetric {
    pub label: String,
    pub value: f64,
    pub unit: BudgetMetricUnit,
}

impl<'de> Deserialize<'de> for BudgetMetric {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct BudgetMetricRepr {
            label: String,
            value: f64,
            #[serde(default)]
            unit: Option<BudgetMetricUnit>,
        }

        let repr = BudgetMetricRepr::deserialize(deserializer)?;
        let unit = repr
            .unit
            .unwrap_or_else(|| BudgetMetricUnit::infer_from_label(&repr.label));

        Ok(Self {
            label: repr.label,
            value: repr.value,
            unit,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BudgetEntry {
    pub label: String,
    pub delta: BudgetDelta,
    #[serde(default)]
    pub recording_kind: BudgetRecordingKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metrics: Vec<BudgetMetric>,
}

impl BudgetEntry {
    pub fn metric(&self, label: &str) -> Option<&BudgetMetric> {
        self.metrics.iter().find(|metric| metric.label == label)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TickBudgetRecord {
    pub tick_index: usize,
    pub day: u32,
    pub hour: u32,
    pub before: BudgetTotals,
    pub after: BudgetTotals,
    pub net_delta: BudgetDelta,
    pub entries: Vec<BudgetEntry>,
}

impl TickBudgetRecord {
    pub fn start(state: &TankState, tick_index: usize) -> Self {
        let totals = BudgetTotals::from_state(state);
        Self {
            tick_index,
            day: state.environment.day,
            hour: u32::from(state.environment.hour_of_day),
            before: totals,
            after: totals,
            net_delta: BudgetDelta::default(),
            entries: Vec::new(),
        }
    }

    pub fn record_stage(
        &mut self,
        label: &str,
        before: BudgetTotals,
        after: BudgetTotals,
        delta: BudgetDelta,
        recording_kind: BudgetRecordingKind,
        metrics: Vec<BudgetMetric>,
    ) {
        debug_assert!(delta_net_matches_totals(delta, before, after));
        self.after = after;
        self.net_delta = BudgetDelta::between(self.before, after);
        self.entries.push(BudgetEntry {
            label: label.to_owned(),
            delta,
            recording_kind,
            metrics,
        });
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BudgetLedger {
    pub ticks: Vec<TickBudgetRecord>,
}

impl BudgetLedger {
    pub fn push_tick(&mut self, tick: TickBudgetRecord) {
        self.ticks.push(tick);
    }
}

/// Elemental P inventory in mg across water, substrate, tissue and organic pools.
// The hatchling body components include saltwater larvae at the same
// per-animal mass. Their counts never enter the freshwater juvenile cohort.
pub fn phosphorus_budget_components(state: &TankState) -> [BudgetComponent; 22] {
    [
        BudgetComponent {
            label: "water.phosphate_mg_p_total",
            amount_mg: state.water.phosphate_mg_p_total,
        },
        BudgetComponent {
            label: "substrate_layers[*].nutrient_store_mg_p_total",
            amount_mg: state
                .substrate_layers
                .iter()
                .map(|layer| layer.nutrient_store_mg_p_total)
                .sum(),
        },
        BudgetComponent {
            label: "plant_guilds[*].biomass_g",
            amount_mg: state
                .plant_guilds
                .iter()
                .map(|plant| plant.biomass_g * plant.tissue_mg_per_g[1])
                .sum(),
        },
        BudgetComponent {
            label: "algae.suspended_biomass_g",
            amount_mg: algae_phosphorus_mg(state.algae.suspended_biomass_g),
        },
        BudgetComponent {
            label: "algae.periphyton_biomass_g",
            amount_mg: algae_phosphorus_mg(state.algae.periphyton_biomass_g),
        },
        BudgetComponent {
            label: "microbe.decomposer_biomass_g",
            amount_mg: state.microbe.decomposer_biomass_g * MICROBE_P_MG_PER_G_BIOMASS,
        },
        BudgetComponent {
            label: "microbe.surface_film_biomass_g",
            amount_mg: state.microbe.surface_film_biomass_g * MICROBE_P_MG_PER_G_BIOMASS,
        },
        BudgetComponent {
            label: "microbe.ammonia_oxidizer_biomass_g",
            amount_mg: state.microbe.ammonia_oxidizer_biomass_g * MICROBE_P_MG_PER_G_BIOMASS,
        },
        BudgetComponent {
            label: "microbe.nitrite_oxidizer_biomass_g",
            amount_mg: state.microbe.nitrite_oxidizer_biomass_g * MICROBE_P_MG_PER_G_BIOMASS,
        },
        BudgetComponent {
            label: "microbe.comammox_biomass_g",
            amount_mg: state.microbe.comammox_biomass_g * MICROBE_P_MG_PER_G_BIOMASS,
        },
        BudgetComponent {
            label: "animal.adult.body",
            amount_mg: f64::from(state.animal.adult.count)
                * state.shrimp_params.mature_mass_g
                * state.shrimp_params.body_phosphorus_mg_per_g_wet_mass,
        },
        BudgetComponent {
            label: "animal.sub_adult.body",
            amount_mg: f64::from(state.animal.sub_adult.count)
                * state.shrimp_params.sub_adult_mass_g
                * state.shrimp_params.body_phosphorus_mg_per_g_wet_mass,
        },
        BudgetComponent {
            label: "animal.juvenile.body",
            amount_mg: f64::from(
                state.animal.juvenile.count + state.animal.saltwater_larvae_count(),
            ) * state.shrimp_params.juvenile_mass_g
                * state.shrimp_params.body_phosphorus_mg_per_g_wet_mass,
        },
        BudgetComponent {
            label: "animal.reserve_g",
            amount_mg: state.animal.total_reserve().p_mg,
        },
        BudgetComponent {
            label: "microfauna.reserve_g",
            amount_mg: state.microfauna.reserve.p_mg,
        },
        BudgetComponent {
            label: "animal.digesting_g_total",
            amount_mg: state.animal.digesting.p_mg,
        },
        BudgetComponent {
            label: "animal.digesting_given_g_total",
            amount_mg: state.animal.digesting_given.p_mg,
        },
        BudgetComponent {
            label: "microfauna.digesting_g_total",
            amount_mg: state.microfauna.digesting.p_mg,
        },
        BudgetComponent {
            label: "animal.shells_g_total",
            amount_mg: state.animal.shell_matter().p_mg,
        },
        BudgetComponent {
            label: "substrate_layers[*].organic_matter_g_total",
            amount_mg: state
                .substrate_layers
                .iter()
                .map(|layer| layer.organic_matter.p_mg)
                .sum(),
        },
        BudgetComponent {
            label: "detritus.particulate_organics_g_total",
            amount_mg: state.detritus.particulate_organics.p_mg,
        },
        BudgetComponent {
            label: "detritus.fine_detritus_g_total",
            amount_mg: state.detritus.fine_detritus.p_mg,
        },
    ]
}

pub fn total_phosphorus_mg(state: &TankState) -> f64 {
    sum_components_mg(&phosphorus_budget_components(state))
}

/// Canonical nitrogen-bearing TankState components for conservation checks,
/// diagnostics, and budget snapshots.
///
/// The structural coverage test auto-discovers expected fields by naming
/// convention (`*_mg_n_total`, `*biomass_g`, plus shared detritus/count pools).
/// When adding a new explicit nitrogen-bearing field, update this function in
/// the same change. If the field uses a non-standard name, also extend the
/// budget-path discovery rules used by the coverage test.
pub fn nitrogen_budget_components(state: &TankState) -> [BudgetComponent; 27] {
    let n_to_c_ratio = MICROBE_N_TO_C_RATIO;
    let substrate_n_mg: f64 = state
        .substrate_layers
        .iter()
        .map(|layer| layer.nutrient_store_mg_n_total)
        .sum();
    let substrate_exchangeable_nh4_mg: f64 = state
        .substrate_layers
        .iter()
        .map(|layer| layer.exchangeable_ammonia_mg_n_total)
        .sum();
    let plant_n_mg: f64 = state
        .plant_guilds
        .iter()
        .map(|plant| plant.biomass_g * plant.tissue_mg_per_g[0])
        .sum();

    [
        BudgetComponent {
            label: "water.ammonia_total_mg_n_total",
            amount_mg: state.water.ammonia_total_mg_n_total,
        },
        BudgetComponent {
            label: "water.nitrite_mg_n_total",
            amount_mg: state.water.nitrite_mg_n_total,
        },
        BudgetComponent {
            label: "water.nitrate_mg_n_total",
            amount_mg: state.water.nitrate_mg_n_total,
        },
        BudgetComponent {
            label: "water.dissolved_organic_nitrogen_mg_n_total",
            amount_mg: state.water.dissolved_organic_nitrogen_mg_n_total,
        },
        BudgetComponent {
            label: "substrate_layers[*].nutrient_store_mg_n_total",
            amount_mg: substrate_n_mg,
        },
        BudgetComponent {
            label: "substrate_layers[*].exchangeable_ammonia_mg_n_total",
            amount_mg: substrate_exchangeable_nh4_mg,
        },
        BudgetComponent {
            label: "plant_guilds[*].biomass_g",
            amount_mg: plant_n_mg,
        },
        BudgetComponent {
            label: "algae.suspended_biomass_g",
            amount_mg: algae_nitrogen_mg(state.algae.suspended_biomass_g),
        },
        BudgetComponent {
            label: "algae.periphyton_biomass_g",
            amount_mg: algae_nitrogen_mg(state.algae.periphyton_biomass_g),
        },
        BudgetComponent {
            label: "microbe.decomposer_biomass_g",
            amount_mg: live_biomass_nitrogen_mg(state.microbe.decomposer_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "microbe.surface_film_biomass_g",
            amount_mg: live_biomass_nitrogen_mg(state.microbe.surface_film_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "microbe.ammonia_oxidizer_biomass_g",
            amount_mg: live_biomass_nitrogen_mg(
                state.microbe.ammonia_oxidizer_biomass_g,
                n_to_c_ratio,
            ),
        },
        BudgetComponent {
            label: "microbe.nitrite_oxidizer_biomass_g",
            amount_mg: live_biomass_nitrogen_mg(
                state.microbe.nitrite_oxidizer_biomass_g,
                n_to_c_ratio,
            ),
        },
        BudgetComponent {
            label: "microbe.comammox_biomass_g",
            amount_mg: live_biomass_nitrogen_mg(state.microbe.comammox_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "animal.adult.count",
            amount_mg: shrimp_body_nitrogen_mg(
                f64::from(state.animal.adult.count) * state.shrimp_params.mature_mass_g,
                state.shrimp_params.body_nitrogen_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.sub_adult.count",
            amount_mg: shrimp_body_nitrogen_mg(
                f64::from(state.animal.sub_adult.count) * state.shrimp_params.sub_adult_mass_g,
                state.shrimp_params.body_nitrogen_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.juvenile.count",
            amount_mg: shrimp_body_nitrogen_mg(
                f64::from(state.animal.juvenile.count + state.animal.saltwater_larvae_count())
                    * state.shrimp_params.juvenile_mass_g,
                state.shrimp_params.body_nitrogen_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.reserve_g",
            amount_mg: state.animal.total_reserve().n_mg,
        },
        BudgetComponent {
            label: "microfauna.reserve_g",
            amount_mg: state.microfauna.reserve.n_mg,
        },
        BudgetComponent {
            label: "animal.digesting_g_total",
            amount_mg: state.animal.digesting.n_mg,
        },
        BudgetComponent {
            label: "animal.digesting_given_g_total",
            amount_mg: state.animal.digesting_given.n_mg,
        },
        BudgetComponent {
            label: "microfauna.digesting_g_total",
            amount_mg: state.microfauna.digesting.n_mg,
        },
        BudgetComponent {
            label: "animal.shells_g_total",
            amount_mg: state.animal.shell_matter().n_mg,
        },
        BudgetComponent {
            label: "substrate_layers[*].organic_matter_g_total",
            amount_mg: state
                .substrate_layers
                .iter()
                .map(|layer| layer.organic_matter.n_mg)
                .sum(),
        },
        BudgetComponent {
            label: "detritus.particulate_organics_g_total",
            amount_mg: state.detritus.particulate_organics.n_mg,
        },
        BudgetComponent {
            label: "detritus.fine_detritus_g_total",
            amount_mg: state.detritus.fine_detritus.n_mg,
        },
        BudgetComponent {
            label: "cumulative_n2_export_mg_n",
            amount_mg: state.cumulative_n2_export_mg_n,
        },
    ]
}

/// Canonical carbon-bearing TankState components for conservation checks,
/// diagnostics, and budget snapshots.
///
/// The structural coverage test auto-discovers expected fields by naming
/// convention (`*_mg_c_total`, `*biomass_g`, plus shared detritus/count pools).
/// When adding a new explicit carbon-bearing field, update this function in the
/// same change. If the field uses a non-standard name, also extend the
/// budget-path discovery rules used by the coverage test.
pub fn carbon_budget_components(state: &TankState) -> [BudgetComponent; 22] {
    let n_to_c_ratio = MICROBE_N_TO_C_RATIO;
    let plant_c_mg: f64 = state
        .plant_guilds
        .iter()
        .map(|plant| plant_carbon_mg(plant.biomass_g))
        .sum();

    [
        BudgetComponent {
            label: "water.dissolved_inorganic_carbon_mg_c_total",
            amount_mg: state.water.dissolved_inorganic_carbon_mg_c_total,
        },
        BudgetComponent {
            label: "water.dissolved_organic_carbon_mg_c_total",
            amount_mg: state.water.dissolved_organic_carbon_mg_c_total,
        },
        BudgetComponent {
            label: "plant_guilds[*].biomass_g",
            amount_mg: plant_c_mg,
        },
        BudgetComponent {
            label: "algae.suspended_biomass_g",
            amount_mg: algae_carbon_mg(state.algae.suspended_biomass_g),
        },
        BudgetComponent {
            label: "algae.periphyton_biomass_g",
            amount_mg: algae_carbon_mg(state.algae.periphyton_biomass_g),
        },
        BudgetComponent {
            label: "microbe.decomposer_biomass_g",
            amount_mg: live_biomass_carbon_mg(state.microbe.decomposer_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "microbe.surface_film_biomass_g",
            amount_mg: live_biomass_carbon_mg(state.microbe.surface_film_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "microbe.ammonia_oxidizer_biomass_g",
            amount_mg: live_biomass_carbon_mg(
                state.microbe.ammonia_oxidizer_biomass_g,
                n_to_c_ratio,
            ),
        },
        BudgetComponent {
            label: "microbe.nitrite_oxidizer_biomass_g",
            amount_mg: live_biomass_carbon_mg(
                state.microbe.nitrite_oxidizer_biomass_g,
                n_to_c_ratio,
            ),
        },
        BudgetComponent {
            label: "microbe.comammox_biomass_g",
            amount_mg: live_biomass_carbon_mg(state.microbe.comammox_biomass_g, n_to_c_ratio),
        },
        BudgetComponent {
            label: "animal.adult.count",
            amount_mg: shrimp_body_carbon_mg(
                f64::from(state.animal.adult.count) * state.shrimp_params.mature_mass_g,
                state.shrimp_params.body_carbon_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.sub_adult.count",
            amount_mg: shrimp_body_carbon_mg(
                f64::from(state.animal.sub_adult.count) * state.shrimp_params.sub_adult_mass_g,
                state.shrimp_params.body_carbon_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.juvenile.count",
            amount_mg: shrimp_body_carbon_mg(
                f64::from(state.animal.juvenile.count + state.animal.saltwater_larvae_count())
                    * state.shrimp_params.juvenile_mass_g,
                state.shrimp_params.body_carbon_mg_per_g_wet_mass,
            ),
        },
        BudgetComponent {
            label: "animal.reserve_g",
            amount_mg: state.animal.total_reserve().c_mg,
        },
        BudgetComponent {
            label: "microfauna.reserve_g",
            amount_mg: state.microfauna.reserve.c_mg,
        },
        BudgetComponent {
            label: "animal.digesting_g_total",
            amount_mg: state.animal.digesting.c_mg,
        },
        BudgetComponent {
            label: "animal.digesting_given_g_total",
            amount_mg: state.animal.digesting_given.c_mg,
        },
        BudgetComponent {
            label: "microfauna.digesting_g_total",
            amount_mg: state.microfauna.digesting.c_mg,
        },
        BudgetComponent {
            label: "animal.shells_g_total",
            amount_mg: state.animal.shell_matter().c_mg,
        },
        BudgetComponent {
            label: "substrate_layers[*].organic_matter_g_total",
            amount_mg: state
                .substrate_layers
                .iter()
                .map(|layer| layer.organic_matter.c_mg)
                .sum(),
        },
        BudgetComponent {
            label: "detritus.particulate_organics_g_total",
            amount_mg: state.detritus.particulate_organics.c_mg,
        },
        BudgetComponent {
            label: "detritus.fine_detritus_g_total",
            amount_mg: state.detritus.fine_detritus.c_mg,
        },
    ]
}

pub fn total_nitrogen_mg(state: &TankState) -> f64 {
    sum_components_mg(&nitrogen_budget_components(state))
}

pub fn total_carbon_mg(state: &TankState) -> f64 {
    sum_components_mg(&carbon_budget_components(state))
}

fn sum_components_mg(components: &[BudgetComponent]) -> f64 {
    components.iter().map(|component| component.amount_mg).sum()
}

pub fn plant_nitrogen_mg(biomass_g: f64) -> f64 {
    biomass_g.max(0.0) * PLANT_N_MG_PER_G_BIOMASS
}

pub fn plant_carbon_mg(biomass_g: f64) -> f64 {
    carbon_from_nitrogen_mg(plant_nitrogen_mg(biomass_g), PLANT_N_TO_C_RATIO)
}

pub fn algae_nitrogen_mg(biomass_g: f64) -> f64 {
    biomass_g.max(0.0) * ALGAE_N_MG_PER_G_BIOMASS
}

pub fn algae_carbon_mg(biomass_g: f64) -> f64 {
    carbon_from_nitrogen_mg(algae_nitrogen_mg(biomass_g), ALGAE_N_TO_C_RATIO)
}

pub fn algae_phosphorus_mg(biomass_g: f64) -> f64 {
    biomass_g.max(0.0) * ALGAE_P_MG_PER_G_BIOMASS
}

pub fn algae_detrital_mass_g(biomass_g: f64) -> f64 {
    if biomass_g <= f64::EPSILON {
        return 0.0;
    }

    (algae_nitrogen_mg(biomass_g) + algae_carbon_mg(biomass_g)) / 1000.0
}

pub fn live_biomass_nitrogen_mg(biomass_g: f64, n_to_c_ratio: f64) -> f64 {
    organic_nitrogen_mg(
        biomass_g.max(0.0) * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        n_to_c_ratio,
    )
}

pub fn live_biomass_carbon_mg(biomass_g: f64, n_to_c_ratio: f64) -> f64 {
    organic_carbon_mg(
        biomass_g.max(0.0) * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        n_to_c_ratio,
    )
}

pub fn live_biomass_detrital_mass_g(biomass_g: f64, n_to_c_ratio: f64) -> f64 {
    if biomass_g <= f64::EPSILON {
        return 0.0;
    }

    (live_biomass_nitrogen_mg(biomass_g, n_to_c_ratio)
        + live_biomass_carbon_mg(biomass_g, n_to_c_ratio))
        / 1000.0
}

/// Bodies of cherry shrimp by stage, without what they have in store.
pub fn shrimp_biomass_g(adults_count: u32, sub_adult_count: u32, juveniles_count: u32) -> f64 {
    (f64::from(adults_count) * MATURE_SHRIMP_BIOMASS_G)
        + (f64::from(sub_adult_count) * SUB_ADULT_SHRIMP_BIOMASS_G)
        + (f64::from(juveniles_count) * JUVENILE_SHRIMP_BIOMASS_G)
}

pub fn shrimp_body_nitrogen_mg(biomass_g: f64, body_nitrogen_mg_per_g_wet_mass: f64) -> f64 {
    biomass_g.max(0.0)
        * sanitize_body_composition_mg_per_g(
            body_nitrogen_mg_per_g_wet_mass,
            SHRIMP_N_MG_PER_G_WET_MASS,
        )
}

pub fn shrimp_body_carbon_mg(biomass_g: f64, body_carbon_mg_per_g_wet_mass: f64) -> f64 {
    biomass_g.max(0.0)
        * sanitize_body_composition_mg_per_g(
            body_carbon_mg_per_g_wet_mass,
            SHRIMP_C_MG_PER_G_WET_MASS,
        )
}

pub fn shrimp_body_detrital_mass_g(
    biomass_g: f64,
    body_nitrogen_mg_per_g_wet_mass: f64,
    body_carbon_mg_per_g_wet_mass: f64,
) -> f64 {
    if biomass_g <= f64::EPSILON {
        return 0.0;
    }

    (shrimp_body_nitrogen_mg(biomass_g, body_nitrogen_mg_per_g_wet_mass)
        + shrimp_body_carbon_mg(biomass_g, body_carbon_mg_per_g_wet_mass))
        / 1000.0
}

pub fn shrimp_nitrogen_mg(
    adults_count: u32,
    sub_adult_count: u32,
    juveniles_count: u32,
    body_nitrogen_mg_per_g_wet_mass: f64,
) -> f64 {
    shrimp_body_nitrogen_mg(
        shrimp_biomass_g(adults_count, sub_adult_count, juveniles_count),
        body_nitrogen_mg_per_g_wet_mass,
    )
}

pub fn shrimp_carbon_mg(
    adults_count: u32,
    sub_adult_count: u32,
    juveniles_count: u32,
    body_carbon_mg_per_g_wet_mass: f64,
) -> f64 {
    shrimp_body_carbon_mg(
        shrimp_biomass_g(adults_count, sub_adult_count, juveniles_count),
        body_carbon_mg_per_g_wet_mass,
    )
}

pub fn detritus_nitrogen_mg(mass_g: f64, n_to_c_ratio: f64) -> f64 {
    organic_nitrogen_mg(mass_g, n_to_c_ratio)
}

pub fn detritus_carbon_mg(mass_g: f64, n_to_c_ratio: f64) -> f64 {
    organic_carbon_mg(mass_g, n_to_c_ratio)
}

fn organic_nitrogen_mg(mass_g: f64, n_to_c_ratio: f64) -> f64 {
    let ratio = sanitize_n_to_c_ratio(n_to_c_ratio);
    let grams = mass_g.max(0.0);
    let numerator = grams * 1000.0 * ratio;
    if numerator.is_infinite() {
        // Form the bounded nitrogen fraction before scaling the mass.
        grams * (1000.0 * (ratio / (1.0 + ratio)))
    } else {
        numerator / (1.0 + ratio)
    }
}

fn organic_carbon_mg(mass_g: f64, n_to_c_ratio: f64) -> f64 {
    let ratio = sanitize_n_to_c_ratio(n_to_c_ratio);
    let grams = mass_g.max(0.0);
    let milligrams = grams * 1000.0;
    if milligrams.is_infinite() {
        grams * (1000.0 / (1.0 + ratio))
    } else {
        milligrams / (1.0 + ratio)
    }
}

fn carbon_from_nitrogen_mg(nitrogen_mg: f64, n_to_c_ratio: f64) -> f64 {
    nitrogen_mg.max(0.0) / sanitize_n_to_c_ratio(n_to_c_ratio)
}

fn sanitize_n_to_c_ratio(n_to_c_ratio: f64) -> f64 {
    if n_to_c_ratio.is_finite() && n_to_c_ratio > f64::EPSILON {
        n_to_c_ratio
    } else {
        DEFAULT_N_TO_C_RATIO
    }
}

fn sanitize_body_composition_mg_per_g(value: f64, fallback: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

fn gross_element_budget<const N: usize>(
    before: &[BudgetComponent; N],
    after: &[BudgetComponent; N],
) -> ElementBudget {
    let mut in_mg = 0.0;
    let mut out_mg = 0.0;

    for (before_component, after_component) in before.iter().zip(after.iter()) {
        debug_assert_eq!(before_component.label, after_component.label);
        let delta_mg = after_component.amount_mg - before_component.amount_mg;
        if delta_mg >= 0.0 {
            in_mg += delta_mg;
        } else {
            out_mg += -delta_mg;
        }
    }

    ElementBudget { in_mg, out_mg }
}

// Keep the absolute guard for ordinary tanks. At large inventories, allow
// for rounding when comparing sums of up to 27 pools with summed transfers.
impl BudgetTotals {
    pub(crate) fn tolerances(self, after: Self) -> Self {
        let tolerance = |before: f64, after: f64| {
            1e-6_f64.max(before.abs().max(after.abs()) * (16.0 * f64::EPSILON))
        };
        Self {
            nitrogen_mg: tolerance(self.nitrogen_mg, after.nitrogen_mg),
            carbon_mg: tolerance(self.carbon_mg, after.carbon_mg),
            phosphorus_mg: tolerance(self.phosphorus_mg, after.phosphorus_mg),
            oxygen_mg: tolerance(self.oxygen_mg, after.oxygen_mg),
        }
    }
}

fn delta_net_matches_totals(delta: BudgetDelta, before: BudgetTotals, after: BudgetTotals) -> bool {
    let tolerance = before.tolerances(after);
    (delta.nitrogen.net_mg() - (after.nitrogen_mg - before.nitrogen_mg)).abs()
        <= tolerance.nitrogen_mg
        && (delta.carbon.net_mg() - (after.carbon_mg - before.carbon_mg)).abs()
            <= tolerance.carbon_mg
        && (delta.phosphorus.net_mg() - (after.phosphorus_mg - before.phosphorus_mg)).abs()
            <= tolerance.phosphorus_mg
        && (delta.oxygen.net_mg() - (after.oxygen_mg - before.oxygen_mg)).abs()
            <= tolerance.oxygen_mg
}

#[cfg(test)]
mod tests {
    use super::{
        delta_net_matches_totals, BudgetDelta, BudgetMetric, BudgetMetricUnit, BudgetTotals,
    };

    #[test]
    fn tolerance_scales_only_with_the_corresponding_inventory() {
        // A large inventory may relax only its own element's tolerance.
        let before = BudgetTotals {
            nitrogen_mg: 1e15,
            phosphorus_mg: 1e7,
            ..BudgetTotals::default()
        };
        assert!(delta_net_matches_totals(
            BudgetDelta::default(),
            before,
            BudgetTotals {
                nitrogen_mg: 1e15 + 0.25,
                ..before
            }
        ));
        assert_eq!(before.tolerances(before).phosphorus_mg, 1e-6);
    }

    #[test]
    fn missing_phosphate_transfer_is_inconsistent() {
        let before = BudgetTotals::default();
        let after = BudgetTotals {
            phosphorus_mg: 0.5,
            ..before
        };
        assert!(!delta_net_matches_totals(
            BudgetDelta::default(),
            before,
            after
        ));
        assert!(delta_net_matches_totals(
            BudgetDelta::between(before, after),
            before,
            after
        ));
    }

    #[test]
    fn legacy_budget_metrics_infer_units_from_labels() {
        let metric: BudgetMetric =
            serde_json::from_str(r#"{"label":"water.alkalinity_meq.delta","value":-0.25}"#)
                .expect("legacy budget metric should deserialize");

        assert_eq!(metric.unit, BudgetMetricUnit::MilliEquivalents);
    }

    #[test]
    fn explicit_budget_metric_units_roundtrip() {
        let metric = BudgetMetric {
            label: "nitrogen_cycle.tan_oxidized_mg".to_owned(),
            value: 1.25,
            unit: BudgetMetricUnit::Milligrams,
        };

        let json = serde_json::to_string(&metric).expect("serialize metric");
        let parsed: BudgetMetric = serde_json::from_str(&json).expect("deserialize metric");

        assert_eq!(parsed, metric);
    }
}
