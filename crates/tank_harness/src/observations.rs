//! Import measured aquarium time series, preserving censored and missing readings.

use serde::Deserialize;
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum Variable {
    Tan,
    Nitrite,
    Nitrate,
    #[serde(rename = "do")]
    Oxygen,
    Temperature,
    Ph,
    Phosphate,
    Kh,
    Gh,
    Population,
}

#[derive(Clone, Copy, Debug, Deserialize)]
enum Unit {
    #[serde(rename = "mg N/L")]
    MgNitrogen,
    #[serde(rename = "ug N/L")]
    UgNitrogen,
    #[serde(rename = "mg/L")]
    MgOxygen,
    #[serde(rename = "deg C")]
    Celsius,
    #[serde(rename = "pH")]
    Ph,
    #[serde(rename = "mg P/L")]
    MgPhosphorus,
    #[serde(rename = "dKH")]
    DegreesKh,
    #[serde(rename = "dGH")]
    DegreesGh,
    #[serde(rename = "count")]
    Count,
}

impl Unit {
    fn matches(self, variable: Variable) -> bool {
        use Variable::*;
        matches!(
            (self, variable),
            (Self::MgNitrogen | Self::UgNitrogen, Tan | Nitrite | Nitrate)
                | (Self::MgOxygen, Oxygen)
                | (Self::Celsius, Temperature)
                | (Self::Ph, Ph)
                | (Self::MgPhosphorus, Phosphate)
                | (Self::DegreesKh, Kh)
                | (Self::DegreesGh, Gh)
                | (Self::Count, Population)
        )
    }

    fn contains(self, value: f64) -> bool {
        value.is_finite()
            && match self {
                Self::Ph => (0.0..=14.0).contains(&value),
                Self::Celsius => (0.0..=50.0).contains(&value),
                Self::Count => (0.0..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0,
                _ => value >= 0.0,
            }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observations {
    version: u32,
    units: BTreeMap<Variable, Unit>,
    samples: Vec<Sample>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    minute: u32,
    values: BTreeMap<Variable, Reading>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "toml::Value")]
pub enum Reading {
    Measured(f64),
    Nondetect { nondetect: Nondetect },
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Nondetect {
    pub limit: Option<f64>,
}

impl TryFrom<toml::Value> for Reading {
    type Error = String;

    fn try_from(value: toml::Value) -> Result<Self, Self::Error> {
        use toml::Value;
        match value {
            Value::Integer(value) => Ok(Self::Measured(value as f64)),
            Value::Float(value) => Ok(Self::Measured(value)),
            Value::Table(mut fields) if fields.len() == 1 => {
                let Some(marker @ Value::Table(_)) = fields.remove("nondetect") else {
                    return Err("expected a nondetect table with an optional numeric limit".into());
                };
                let nondetect = marker
                    .try_into()
                    .map_err(|err| format!("invalid nondetect table: {err}"))?;
                Ok(Self::Nondetect { nondetect })
            }
            _ => Err("expected a number or a nondetect table".into()),
        }
    }
}

impl Reading {
    pub fn measured(self) -> Option<f64> {
        match self {
            Self::Measured(value) => Some(value),
            Self::Nondetect { .. } => None,
        }
    }
}

impl Sample {
    pub fn minute(&self) -> u32 {
        self.minute
    }
}

impl Observations {
    pub fn load(path: &Path) -> io::Result<Self> {
        let invalid = |reason: &dyn std::fmt::Display| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {reason}", path.display()),
            )
        };
        let source = fs::read_to_string(path)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))?;
        let series: Self = toml::from_str(&source).map_err(|err| invalid(&err))?;
        series.validate().map_err(|err| invalid(&err))?;
        Ok(series)
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("unsupported observation version {}", self.version));
        }
        if self.samples.is_empty() || self.units.is_empty() {
            return Err("at least one sample and one unit are required".into());
        }
        for (&variable, &unit) in &self.units {
            if !unit.matches(variable) {
                return Err(format!("incompatible unit {unit:?} for {variable:?}"));
            }
        }
        let mut previous = None;
        for (index, sample) in self.samples.iter().enumerate() {
            let row = index + 1;
            if previous.map_or(sample.minute != 0, |minute| sample.minute <= minute) {
                return Err(format!(
                    "sample {row}: minutes must start at zero and strictly increase"
                ));
            }
            previous = Some(sample.minute);
            if sample.values.is_empty() {
                return Err(format!(
                    "sample {row}: at least one measurement is required"
                ));
            }
            for (&variable, &reading) in &sample.values {
                let unit = self.units.get(&variable).ok_or_else(|| {
                    format!("sample {row}: missing unit declaration for {variable:?}")
                })?;
                let (field, value) = match reading {
                    Reading::Measured(value) => ("value", Some(value)),
                    Reading::Nondetect { nondetect } => ("detection limit", nondetect.limit),
                };
                if let Some(value) = value.filter(|&value| !unit.contains(value)) {
                    return Err(format!(
                        "sample {row}: {variable:?} {field} {value} is outside the supported range"
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// Return the numeric measurement in the engine basis, if available.
    pub fn value(&self, index: usize, variable: Variable) -> Option<f64> {
        self.reading(index, variable)?.measured()
    }

    /// Return the reading in the engine basis, including any detection limit.
    /// Nitrogen species use mg N/L. Other variables retain their declared units.
    pub fn reading(&self, index: usize, variable: Variable) -> Option<Reading> {
        let reading = *self.samples.get(index)?.values.get(&variable)?;
        let unit = self.units.get(&variable)?;
        let convert = |value| match unit {
            Unit::UgNitrogen => value / 1000.0,
            _ => value,
        };
        Some(match reading {
            Reading::Measured(value) => Reading::Measured(convert(value)),
            Reading::Nondetect { nondetect } => Reading::Nondetect {
                nondetect: Nondetect {
                    limit: nondetect.limit.map(convert),
                },
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
        version = 1
        [units]
        nitrate = "ug N/L"
        ph = "pH"
        [[samples]]
        minute = 0
        values = { nitrate = 1500 }
        [[samples]]
        minute = 30
        values = { ph = 7.0 }
        [[samples]]
        minute = 60
        values = { nitrate = { nondetect = { limit = 10 } } }
    "#;

    #[test]
    fn converts_nitrogen_basis_and_preserves_censoring() {
        let data: Observations = toml::from_str(VALID).unwrap();
        data.validate().unwrap();
        assert_eq!(data.value(0, Variable::Nitrate), Some(1.5));
        assert_eq!(data.reading(1, Variable::Nitrate), None);
        assert_eq!(data.value(2, Variable::Nitrate), None);
        assert_eq!(
            data.reading(2, Variable::Nitrate),
            Some(Reading::Nondetect {
                nondetect: Nondetect { limit: Some(0.01) },
            })
        );
    }

    #[test]
    fn rejects_bad_measurements_and_time_order() {
        let builder = tempfile::Builder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::PermissionsExt;
            let mut builder = builder;
            builder.permissions(fs::Permissions::from_mode(0o700));
            builder
        };
        let dir = builder.tempdir().unwrap();
        let path = dir.path().join("observations.toml");
        for (old, new, error) in [
            ("ug N/L", "mg/L", "incompatible unit"),
            ("minute = 0", "minute = 1", "sample 1"),
            ("minute = 30", "minute = 0", "sample 2"),
            ("ph = 7.0", "do = 8", "missing unit declaration"),
            ("ph = 7.0", "ph = 15.0", "outside the supported range"),
            ("ph = 7.0", "ph = nan", "outside the supported range"),
            ("limit = 10", "limit = -1", "detection limit"),
            ("limit = 10", "limit = inf", "detection limit"),
            ("limit = 10", "unknown = 10", "unknown field"),
            (
                "{ nondetect = { limit = 10 } }",
                "{ nondetect = [10] }",
                "expected a nondetect table",
            ),
            (
                "{ nondetect = { limit = 10 } }",
                "[{ nondetect = { limit = 10 } }]",
                "expected a number or a nondetect table",
            ),
            (
                "nitrate = 1500",
                "nitrate = -1",
                "outside the supported range",
            ),
            ("nitrate = 1500", "", "measurement is required"),
            (
                "version = 1",
                "version = 2",
                "unsupported observation version",
            ),
            ("ug N/L", "ppm", "unknown variant"),
            ("minute = 30", "minute = -1", "u32"),
            ("minute = 30", "hour = 1", "unknown field"),
        ] {
            fs::write(&path, VALID.replace(old, new)).unwrap();
            let err = Observations::load(&path).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert!(
                err.to_string().contains(error),
                "{new}: expected {error}, got {err}"
            );
        }
    }
}
