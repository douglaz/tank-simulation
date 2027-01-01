use crate::{OrganicMass, WaterState, MG_N_PER_MEQ_AMMONIA};

pub(crate) struct FoodPartition {
    pub assimilation: f64,
    pub respiration: f64,
    pub excretion: f64,
    pub growth: f64,
    pub o2_per_mg_c: f64,
    pub scarce: Option<Scarce>,
}

/// Where food is poorer in N or P than the body, an animal excretes less of it.
pub(crate) struct Scarce {
    /// A gram of the body that is built.
    pub body: OrganicMass,
    /// The most of the assimilated N and P that it can keep.
    pub kept: f64,
}

impl Scarce {
    /// What is kept with its N and P raised to what the body needs for the carbon kept, as far as the food goes.
    fn hold(&self, kept: OrganicMass, assimilated: OrganicMass) -> OrganicMass {
        let built = kept.c_mg / self.body.c_mg;
        OrganicMass {
            n_mg: kept
                .n_mg
                .max((built * self.body.n_mg).min(assimilated.n_mg * self.kept)),
            p_mg: kept
                .p_mg
                .max((built * self.body.p_mg).min(assimilated.p_mg * self.kept)),
            ..kept
        }
    }
}

pub(crate) struct FoodRouting {
    pub retained: OrganicMass,
    pub oxygen_demand_mg: f64,
    pub oxygen_consumed_mg: f64,
    pub oxygen_support: f64,
}

impl Default for FoodRouting {
    fn default() -> Self {
        Self {
            retained: OrganicMass::default(),
            oxygen_demand_mg: 0.0,
            oxygen_consumed_mg: 0.0,
            oxygen_support: 1.0,
        }
    }
}

/// Consumers graze at midnight and digest what they ate over the 24 hours that follow, an equal part in
/// each. That day and night count alike is a choice. What they cannot assimilate leaves at once, as feces.
pub(crate) fn swallow(
    fine_detritus: &mut OrganicMass,
    digesting: &mut OrganicMass,
    consumed: OrganicMass,
    assimilation: f64,
) {
    let assimilable = consumed.scale(assimilation);
    *fine_detritus += consumed.scale(1.0 - assimilation);
    *digesting += assimilable;
}

/// Share of the meal of the last midnight that this hour digests. It is gone by the next, so the clock says
/// how much of it is due and no saved tank can repeat or skip an hour.
pub(crate) fn hourly_share(hour_of_day: u8) -> f64 {
    1.0 / f64::from(24_u8.saturating_sub(hour_of_day).max(1))
}

/// Limit the assimilable ration by the oxygen needed to respire it. The
/// surplus returns to fine detritus as an intact share of the ingested N/C/P.
pub(crate) fn route_food(
    water: &mut WaterState,
    fine_detritus: &mut OrganicMass,
    consumed: OrganicMass,
    partition: FoodPartition,
) -> FoodRouting {
    let assimilable = consumed.scale(partition.assimilation);
    let oxygen_demand_mg = assimilable.c_mg * partition.respiration * partition.o2_per_mg_c;
    let oxygen_consumed_mg = water
        .dissolved_oxygen_mg_total
        .max(0.0)
        .min(oxygen_demand_mg);
    let oxygen_support = if oxygen_demand_mg > 0.0 {
        oxygen_consumed_mg / oxygen_demand_mg
    } else {
        1.0
    };
    let assimilated = assimilable.scale(oxygen_support);
    *fine_detritus +=
        consumed.scale(1.0 - partition.assimilation) + assimilable.scale(1.0 - oxygen_support);
    let retained = assimilated.scale(partition.growth);
    let retained = match &partition.scarce {
        Some(scarce) => scarce.hold(retained, assimilated),
        None => retained,
    };

    // N is excreted whether its carbon was breathed out or given off.
    let excreted_n_mg = assimilated.n_mg - retained.n_mg;
    water.ammonia_total_mg_n_total += excreted_n_mg;
    water.alkalinity_meq_total += excreted_n_mg / MG_N_PER_MEQ_AMMONIA;
    water.dissolved_organic_carbon_mg_c_total += assimilated.c_mg * partition.excretion;

    water.dissolved_inorganic_carbon_mg_c_total += assimilated.c_mg * partition.respiration;
    water.dissolved_oxygen_mg_total =
        (water.dissolved_oxygen_mg_total - oxygen_consumed_mg).max(0.0);

    // P is not oxidized for energy. Mineralize the assimilated share that
    // was not retained, including P in respired food.
    water.phosphate_mg_p_total += assimilated.p_mg - retained.p_mg;

    FoodRouting {
        retained,
        oxygen_demand_mg,
        oxygen_consumed_mg,
        oxygen_support,
    }
}
