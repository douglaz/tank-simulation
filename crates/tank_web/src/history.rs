use tank_core::{TankSnapshot, TankState};

const MAX_POINTS: usize = 960;

#[derive(Clone, Copy, Default)]
pub struct Reading {
    pub hour: u64,
    /// TAN, nitrite and nitrate, mg N/L.
    pub nitrogen: [f64; 3],
    pub ph: f64,
    pub temperature: f64,
    pub do_mg_l: f64,
    pub shrimp: f64,
    /// Adults, sub-adults and juveniles.
    pub stages: [f64; 3],
    pub plants_g: f64,
    /// Suspended algae plus periphyton, g.
    pub algae_g: f64,
}

impl From<&TankSnapshot> for Reading {
    fn from(view: &TankSnapshot) -> Self {
        Self {
            hour: u64::from(view.day) * 24 + u64::from(view.hour),
            nitrogen: [
                view.tan_mg_n_per_l,
                view.nitrite_mg_n_per_l,
                view.nitrate_mg_n_per_l,
            ],
            ph: view.ph,
            temperature: view.water_temp_c,
            do_mg_l: view.do_mg_l,
            shrimp: f64::from(view.total_shrimp_count),
            stages: [
                view.adult_shrimp_count,
                view.sub_adult_count,
                view.juveniles_count,
            ]
            .map(f64::from),
            plants_g: view.total_plant_biomass_g,
            algae_g: view.suspended_algae_biomass_g + view.periphyton_biomass_g,
        }
    }
}

impl From<&TankState> for Reading {
    fn from(state: &TankState) -> Self {
        let water = state.concentrations();
        Self {
            hour: u64::from(state.environment.day) * 24 + u64::from(state.environment.hour_of_day),
            nitrogen: [
                water.tan_mg_n_per_l(),
                water.nitrite_mg_n_per_l(),
                water.nitrate_mg_n_per_l(),
            ],
            ph: state.water.ph,
            temperature: state.water.temperature_c,
            do_mg_l: water.do_mg_per_l(),
            shrimp: f64::from(state.animal.total_count()),
            stages: [
                state.animal.adult.count,
                state.animal.sub_adult.count,
                state.animal.juvenile.count,
            ]
            .map(f64::from),
            plants_g: state.plant_guilds.iter().map(|plant| plant.biomass_g).sum(),
            algae_g: state.algae.suspended_biomass_g + state.algae.periphyton_biomass_g,
        }
    }
}

pub struct History {
    origin: u64,
    interval: u64,
    points: Vec<Reading>,
    latest: Reading,
}

impl History {
    pub fn new(first: Reading) -> Self {
        Self {
            origin: first.hour,
            interval: 1,
            points: vec![first],
            latest: first,
        }
    }

    pub fn record(&mut self, reading: Reading) {
        self.latest = reading;
        if !(reading.hour - self.origin).is_multiple_of(self.interval) {
            return;
        }
        self.points.push(reading);
        if self.points.len() == MAX_POINTS {
            self.interval *= 2;
            let mut index = 0;
            self.points.retain(|_| {
                index += 1;
                index % 2 == 1
            });
        }
    }

    pub fn points(&self) -> impl Iterator<Item = &Reading> {
        self.points.iter().chain(
            (self.points.last().map(|p| p.hour) != Some(self.latest.hour)).then_some(&self.latest),
        )
    }
}
