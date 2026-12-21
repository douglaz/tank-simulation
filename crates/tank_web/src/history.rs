use tank_core::TankSnapshot;

const MAX_POINTS: usize = 960;

#[derive(Clone, Copy)]
pub struct Reading {
    pub hour: u64,
    pub nitrogen: [f64; 3],
    pub ph: f64,
    pub temperature: f64,
    pub shrimp: f64,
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
            shrimp: f64::from(view.total_shrimp_count),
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
