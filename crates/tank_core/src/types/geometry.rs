use serde::{Deserialize, Serialize};

use super::actions::MAX_FILTER_FLOW_LPH;

const DEFAULT_LID_EXCHANGE_FACTOR: f64 = 0.25;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TankGeometry {
    pub length_cm: f64,
    pub width_cm: f64,
    pub height_cm: f64,
    pub fill_height_cm: f64,
    pub glass_thickness_mm: f64,
    pub open_top: bool,
    pub lid_exchange_factor: f64,
    /// Configurable hardscape surface area (rocks, driftwood) in cm².
    pub hardscape_area_cm2: f64,
}

impl TankGeometry {
    /// Gross filled-prism volume before substrate displacement.
    pub fn gross_water_volume_l(&self) -> f64 {
        self.length_cm * self.width_cm * self.fill_height_cm / 1000.0
    }

    /// Outflow of a filter that moves so many tank volumes an hour, as far as one filter goes.
    pub fn filter_flow_lph(&self, turnovers_per_hour: f64) -> f64 {
        (turnovers_per_hour * self.gross_water_volume_l()).min(MAX_FILTER_FLOW_LPH)
    }

    /// Returns the liters displaced by substrate, assuming 100% of the
    /// substrate column excludes water. This intentionally ignores real-world
    /// pore volume until substrate porosity is modeled explicitly.
    pub fn substrate_displacement_l(&self, substrate_depth_cm: f64) -> f64 {
        if !substrate_depth_cm.is_finite() {
            return 0.0;
        }

        let capped_depth_cm = substrate_depth_cm.clamp(0.0, self.fill_height_cm.max(0.0));
        self.footprint_area_cm2() * capped_depth_cm / 1000.0
    }

    /// Net water volume after subtracting substrate displacement under the
    /// current 100%-displacement / 0%-porosity assumption.
    pub fn water_volume_l_with_substrate_depth(&self, substrate_depth_cm: f64) -> f64 {
        (self.gross_water_volume_l() - self.substrate_displacement_l(substrate_depth_cm)).max(0.0)
    }

    pub fn surface_area_cm2(&self) -> f64 {
        self.length_cm * self.width_cm
    }

    pub fn footprint_area_cm2(&self) -> f64 {
        self.length_cm * self.width_cm
    }

    pub fn footprint_area_m2(&self) -> f64 {
        (self.footprint_area_cm2() / 10_000.0).max(0.0)
    }

    pub fn wall_area_cm2(&self) -> f64 {
        2.0 * self.fill_height_cm * (self.length_cm + self.width_cm)
    }

    pub fn mean_depth_cm(&self) -> f64 {
        self.fill_height_cm
    }

    /// Surface area divided by gross filled-prism volume before substrate
    /// displacement.
    pub fn surface_area_to_gross_volume_ratio(&self) -> f64 {
        let volume_l = self.gross_water_volume_l();
        if volume_l <= f64::EPSILON {
            0.0
        } else {
            self.surface_area_cm2() / volume_l
        }
    }

    /// Wall area divided by gross filled-prism volume before substrate
    /// displacement.
    pub fn wall_area_to_gross_volume_ratio(&self) -> f64 {
        let volume_l = self.gross_water_volume_l();
        if volume_l <= f64::EPSILON {
            0.0
        } else {
            self.wall_area_cm2() / volume_l
        }
    }

    pub fn top_exchange_factor(&self) -> f64 {
        if self.open_top {
            1.0
        } else {
            self.lid_exchange_factor.clamp(0.0, 1.0)
        }
    }
}

impl Default for TankGeometry {
    fn default() -> Self {
        Self {
            length_cm: 40.0,
            width_cm: 25.0,
            height_cm: 25.0,
            fill_height_cm: 22.0,
            glass_thickness_mm: 5.0,
            open_top: true,
            lid_exchange_factor: DEFAULT_LID_EXCHANGE_FACTOR,
            hardscape_area_cm2: 0.0,
        }
    }
}
