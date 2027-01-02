//! How young shrimp eat, keep and grow: appetites by body mass, broods with their ages and stores, and
//! what the colony makes of a meal.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use super::biology::{
    carriers_among, AnimalState, ShrimpRuntimeParams, StageCohort, METABOLIC_MASS_EXPONENT,
};
use super::{OrganicMass, ADULT_SHRIMP_BIOMASS_G};

/// Carbon that an adult Neocaridina assimilates a day at full appetite, in mg: half of 0.0055 g of
/// algae. The appetite of every size and stage is stated in the food of an adult.
const ADULT_ASSIMILATED_MG_C: f64 = 0.6015625;
/// The share of it that a grown shrimp keeps.
const ADULT_KEPT: f64 = 0.2;
/// Body that growth makes of the food it takes beside upkeep. The rest is breathed out in building it.
///
/// Wieser (1994), doi:10.1111/j.1469-185X.1994.tb01484.x: a partial efficiency of 0.75 in animals as a
/// whole.
const GROWTH_EFFICIENCY: f64 = 0.75;
/// Share of what a grown shrimp of its size eats that only keeps it at its weight. Growth and eggs come
/// from what it finds beyond.
///
/// A choice, range 0.2 to 0.5. With it a hatchling without food lasts ten days on average. Half of the
/// young *Neocaridina davidi* were past saving after 16 days without food from hatching, and after 9 from
/// their third stage on (Pantaleão et al. 2015, J. Crustacean Biology 35, 676).
const WEIGHT_KEEPING: f64 = 0.3;
/// The ground that an animal searches in a day grows with the mass raised to 0.85 on a surface and to 1.06 in the open
/// (Pawar, Dell and Savage 2012, doi:10.1038/nature11131). Crumbs, film and algae lie on surfaces.
const SEARCH_POWER: f64 = 0.85;
/// Share of its body that a shrimp can burn before it dies of hunger. A choice, range 0.4 to 0.6.
const BODY_TO_BURN: f64 = 0.5;
/// Body of 5 mm, where a grown cherry shrimp has 24 mm and 120 mg. Smaller ones are lost in a crowd of grown shrimp, of
/// whatever species. A choice.
const LOST_IN_A_CROWD_BELOW_G: f64 =
    ADULT_SHRIMP_BIOMASS_G * (5.0 * 5.0 * 5.0) / (24.0 * 24.0 * 24.0);
/// Share of the adults that are females.
pub(crate) const FEMALES: f64 = 0.5;
/// Days of a stage that feed no growth. Its first meal comes a day after it begins, and what is eaten on
/// the last day is digested on the next.
const DAYS_WITHOUT_GROWTH: f64 = 2.0;

/// The chance to die falls with the mass raised to this.
///
/// It is 0.29 for fish in lakes, rivers and the sea, about what the metabolic rate of a gram gives, and some 0.43 in
/// ponds, cages and tanks (Lorenzen 1996, doi:10.1006/jfbi.1996.0192). The figure of tanks is taken for shrimp in one,
/// range 0.29 to 0.43. With it two of three hatchlings of a cherry shrimp that never lack food grow up.
///
/// It is a line through species of all sizes, here through the grown cherry shrimp, and nothing else is known of
/// hatchlings. How long the grown ones of a species live is known from keepers, and that is its base chance. So a hatchling
/// dies as its mass says and a full-grown shrimp as its profile says. Between them the chance follows a straight line in
/// the logarithms of mass and chance, which for a cherry shrimp is the line through all species.
const DEATH_POWER: f64 = 0.43;
/// The least factor of mortality that counts as any.
const LEAST_MORTALITY: f64 = 1e-9;
/// Days since it matured at which age has doubled the chance of a shrimp to die. From there on it rises with their cube.
///
/// Half are dead some 11 months after hatching, nine of ten after 16 and all but one of a hundred after 20. *Neocaridina
/// davidi* lived 10 to 15 months in a Japanese river (Mitsugi and Suzuki 2018, doi:10.18353/crustacea.47.0_9), and
/// keepers give one to two years.
const OLD_DAYS: f64 = 230.0;
/// Days since they matured that bought shrimp have behind them: they are five months old and full grown. A choice.
const BOUGHT_DAYS: f64 = 90.0;

/// Shells have fallen apart within 31 nights, and each stage has one entry for a night.
pub(crate) const MOST_NIGHTS_OF_SHELLS: usize = 32;

/// The most days that a brood may have behind it, unless its stage takes longer.
pub(crate) const MAX_STAGE_DAYS: f64 = 3660.0;

/// Standard deviation of the time between two molts, as a share of it. A brood that hatched on one night sheds
/// together at first and is spread over the whole interval after four molts.
///
/// *Crangon crangon* of 21 to 30 mm shed every 10.5 ± 1.4 days and those of 51 to 70 mm every 32 ± 4.8 (Saathoff,
/// dissertation, Hamburg, read in an excerpt), 13 to 15%. *Palaemon argentinus* had 4.8 ± 1.0 days, 21%.
const MOLT_SPREAD: f64 = 0.15;
/// Molts behind a brood that is spread over the whole interval. Only the part beyond whole ones tells from then on, so
/// the count goes back by one at five.
pub(crate) const MANY_MOLTS: f64 = 4.0;
/// Molts of a brood of whom some are at each day between two of them.
const SPREAD_MOLTS: f64 = MANY_MOLTS + 0.5;

/// Share of its body that a shrimp sheds with its shell, as the body that its store can build. What the store holds
/// beyond that of an element goes along in the same share. The minerals of the shell are not modeled.
///
/// A choice, range 0.01 to 0.08. *Euphausia superba* sheds 2.6 to 4.4% of its dry mass at a molt, with 1.1 to 1.8% of its N
/// and 1.4 to 2.3% of its C. *Metapenaeus dobsoni* sheds 7.9% of its dry mass with a tenth of the N per gram of its body, and
/// *Crangon crangon* up to 17%, of which much is lime. All read in excerpts.
const SHELL_SHARE: f64 = 0.03;
/// Days after which half of a shell that nobody ate has fallen apart. A choice, range 4 to 14: shells of midge larvae were
/// gone within a day to a week, and those of a mantis shrimp lost most of their protein and chitin in the second week
/// (both read in excerpts).
const SHELL_HALF_DAYS: f64 = 7.0;
/// What is left of a shell when it breaks into crumbs.
const LAST_OF_SHELL: f64 = 0.05;

/// Empty shells in the tank that shrimp of one stage shed on one night.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Shells {
    pub count: u32,
    /// Midnights since that one.
    pub days: u32,
    /// Mean mass of the shrimp that shed them, in g.
    pub body_g: f64,
    /// What all of them held when they were shed.
    pub shed: OrganicMass,
    /// The share of it that is left.
    pub left: f64,
}

impl Shells {
    pub fn matter(&self) -> OrganicMass {
        self.shed.scale(self.left)
    }

    /// Take `share` of what is left.
    pub(crate) fn take(&mut self, share: f64) -> OrganicMass {
        let taken = self.shed.scale(self.left * share);
        self.left *= 1.0 - share;
        taken
    }

    /// Let a day pass. Return what falls off as crumbs.
    fn fall_apart(&mut self) -> OrganicMass {
        self.days = self.days.saturating_add(1);
        let share = 1.0 - 0.5_f64.powf(SHELL_HALF_DAYS.recip());
        let whole = self.left * (1.0 - share) >= LAST_OF_SHELL;
        self.take(if whole { share } else { 1.0 })
    }
}

/// Shrimp of a stage that came to it on one day.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct AgeGroup {
    pub count: u32,
    /// Days of their stage that they have behind them. For the young, a day out of the best temperature counts for less.
    pub days: f64,
    /// Body toward the next stage that each of them has in store, in g. It is their part of the reserve.
    pub stored_g: f64,
    /// Molts that they have behind them, in the mean: the whole ones and the part of the way to the next. Those that
    /// have shed four times or more hold from 4 to 5.
    pub molts: f64,
}

impl AgeGroup {
    /// Pass `share` of the way from one molt to the next, and return how many shed their shell on it.
    fn molt(&mut self, share: f64) -> u32 {
        let before = self.shed();
        self.molts += share.min(1.0);
        let shed = (self.shed() - before).clamp(0.0, f64::from(self.count));
        if self.molts >= MANY_MOLTS + 1.0 {
            self.molts -= 1.0;
        }
        shed as u32
    }

    /// Whole molts that all of them together have behind them. They stand in an even row around the mean, which
    /// the days between molts, a little more for one and less for another, draw out as by a random walk.
    fn shed(&self) -> f64 {
        let count = f64::from(self.count);
        // The row is no longer than one molt, so only this number of them can be the next for some.
        let next = (self.molts + 0.5).floor();
        if next < 1.0 {
            return 0.0;
        }
        let row = (12.0 * self.molts).sqrt() * MOLT_SPREAD;
        let short = ((next - self.molts) / row.min(1.0) + 0.5) * count - 0.5;
        count * next - short.ceil().clamp(0.0, count)
    }
}

/// Shrimp of a brood that shed their shell on one night.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Molting {
    pub count: u32,
    /// The days between their molts, as a share of those that the profile gives their stage.
    pub interval: f64,
    /// Under 5 mm.
    pub hatchlings: bool,
}

/// Shares of its full appetite that the colony ate in the last days.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Fed {
    /// Of food that was given.
    pub given: f64,
    /// Of film and crumbs, in the worth of given food.
    pub found: f64,
    /// What a gram of film and crumbs was worth in those days, as a part of what a gram of given food is.
    pub worth: f64,
    /// The most that a grown one can eat in a day, in the food of its day.
    pub most: f64,
}

impl Default for Fed {
    fn default() -> Self {
        Self {
            given: 0.0,
            found: 1.0,
            worth: 1.0,
            most: 0.0,
        }
    }
}

/// What the colony makes of its meals until the next midnight, by stage: adult, sub-adult and juvenile.
/// Amounts are in the food of an adult of the species. It follows from the rest of the state, so files do
/// not hold it and no two states differ by it.
#[derive(Debug, Clone, Default)]
pub struct Diet {
    counts: [u32; 3],
    /// Full appetite of each stage.
    appetite: [f64; 3],
    /// What each stage gets of it.
    eaten: [f64; 3],
    /// The part of it that is upkeep.
    upkeep: f64,
    /// What each stage keeps of its food.
    kept: [f64; 3],
    eaters: Vec<Eaters>,
    fed: Fed,
    juvenile_pace: f64,
}

/// The dead by what took them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Toll {
    /// Chance, age, or a crowd around a hatchling: what good water and enough food do not prevent.
    pub usual: u32,
    pub hunger: u32,
    /// Bad water, a failed molt or a wasted body.
    pub harm: u32,
}

impl Toll {
    pub fn all(self) -> u32 {
        self.usual + self.avoidable()
    }

    pub fn avoidable(self) -> u32 {
        self.hunger + self.harm
    }
}

impl std::iter::Sum for Toll {
    fn sum<I: Iterator<Item = Self>>(tolls: I) -> Self {
        tolls.fold(Self::default(), |sum, toll| Self {
            usual: sum.usual + toll.usual,
            hunger: sum.hunger + toll.hunger,
            harm: sum.harm + toll.harm,
        })
    }
}

/// How the number of shrimp changed in some hours without a keeper. Larvae that need salt water are not in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Turnover {
    pub hatched: u32,
    /// The dead of 5 mm and more.
    pub dead: Toll,
    /// The dead below that.
    pub dead_hatchlings: Toll,
}

/// What adds to the daily chance to die.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Frailty {
    /// The small die more often, and the smallest are lost in a crowd.
    pub small: f64,
    /// The part of the body that it can burn that goes for upkeep that the food does not cover.
    pub hungry: f64,
    /// What the age of an adult adds.
    pub old: f64,
    /// What a failed molt adds.
    pub injured: f64,
    /// Under 5 mm.
    pub hatchling: bool,
    /// How many of the brood may die of it.
    pub heads: u32,
}

/// Some shrimp of one size, and what each of them eats a day.
#[derive(Debug, Clone, Copy)]
struct Eaters {
    stage: usize,
    count: f64,
    mass_g: f64,
    full: Appetite,
    /// The ground that it searches, as the mass raised to `SEARCH_POWER`.
    search: f64,
    eaten: f64,
}

impl Eaters {
    /// The most that it can eat in a day. It goes with the metabolic rate, and is never less than its appetite.
    fn ceiling(&self, most: f64) -> f64 {
        (most * self.full.upkeep).max(self.full.total())
    }
}

impl PartialEq for Diet {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Diet {
    /// Mean of what `of_one` says of a shrimp by its mass, weighted by what each wants to eat.
    pub(crate) fn mean(&self, of_one: impl Fn(f64) -> f64) -> f64 {
        let weighted = |one: &Eaters| one.count * one.full.total() * of_one(one.mass_g);
        self.eaters.iter().map(weighted).sum::<f64>() / self.full().max(f64::MIN_POSITIVE)
    }

    /// What they want of crumbs, in the worth of given food as `given_and_grazed`, which they had before. A gram of them is worth
    /// `worth`, and nobody eats more than its ceiling. `unit_g` is the food of a day of a grown one.
    pub(crate) fn wanted(
        &self,
        given_and_grazed: [f64; 2],
        unit_g: f64,
        worth: f64,
        most: f64,
    ) -> f64 {
        let [mut given, grazed] = given_and_grazed.map(|food_g| food_g / unit_g);
        let mut order: Vec<&Eaters> = self.eaters.iter().collect();
        order.sort_by(|a, b| b.mass_g.total_cmp(&a.mass_g));
        // What each still wants after the food given, of which the large take first, and what then fits into it.
        let rooms: Vec<[f64; 3]> = (order.into_iter())
            .map(|one| {
                let ate = one.full.total().min(given / one.count.max(1.0));
                given = (given - ate * one.count).max(0.0);
                let left = one.full.total() - ate;
                [one.count, left, one.ceiling(most) - ate]
            })
            .collect();
        let all: f64 = rooms.iter().map(|[count, left, _]| count * left).sum();
        let part = (grazed / all.max(f64::MIN_POSITIVE)).min(1.0);
        let wants = |[count, left, room]: [f64; 3]| {
            count * (left * (1.0 - part)).min(worth * (room - left * part).max(0.0))
        };
        unit_g * rooms.into_iter().map(wants).sum::<f64>()
    }

    /// Full appetite of the colony.
    pub(crate) fn full(&self) -> f64 {
        self.appetite.iter().sum()
    }

    /// Shares of the full appetite that are upkeep and that the colony keeps.
    pub(crate) fn shares(&self) -> [f64; 2] {
        [self.upkeep, self.kept.iter().sum()].map(|part| part / self.full())
    }
}

/// What a shrimp eats a day when there is enough.
#[derive(Debug, Clone, Copy)]
struct Appetite {
    /// What a grown shrimp of the same size eats.
    upkeep: f64,
    /// What a growing one eats beside it, to build its body.
    growth: f64,
    /// What it keeps when full, as food: for its growth, its eggs and its next shells. It breathes the rest out, so that a grown one
    /// stores no more than that.
    need: f64,
    /// Its mass raised to `GROWTH_POWER`: grams for each unit of metabolic rate.
    size: f64,
    /// Days between its molts at the best temperature.
    molt_days: f64,
}

impl Appetite {
    fn total(self) -> f64 {
        self.upkeep + self.growth
    }

    /// What is kept of the food `eaten` if upkeep keeps `share` of its own.
    fn kept(self, share: f64, eaten: f64) -> f64 {
        (self.upkeep * share + self.growth * GROWTH_EFFICIENCY).min(self.need) * self.plenty(eaten)
    }

    /// How far the food `eaten` reaches from what keeps the weight, 0, to the fill, 1.
    fn plenty(self, eaten: f64) -> f64 {
        let first = self.upkeep * WEIGHT_KEEPING;
        ((eaten - first) / (self.total() - first)).clamp(0.0, 1.0)
    }
}

/// A stage: the masses it leads from and to, and how it grows at full appetite.
///
/// All stages follow one curve. Food goes in by the metabolic rate and upkeep grows with the body, so what is left for
/// growth shrinks toward the full body (West, Brown and Enquist 2001, doi:10.1038/35098076). The mass raised
/// to `GROWTH_POWER` closes the same share of its way there every day.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Span {
    from_g: f64,
    to_g: f64,
    pub days: f64,
    /// Share of the way to the full body that is left after a day.
    left: f64,
    adult_g: f64,
    /// Eggs that a grown one lays a day, if every female carries one clutch after the other.
    eggs_g: f64,
    /// Daily food of an adult, as the body that holds its carbon.
    food_g: f64,
    /// Sizes, as masses raised to `GROWTH_POWER`, at which the days between molts are those of the profile for a
    /// juvenile, a sub-adult and an adult: when it leaves the stage. In between they go with the size.
    ///
    /// They lengthen about with the length of the body in *Crangon crangon* and other shrimp, and the size is nearly that.
    molts: [(f64, f64); 3],
}

const GROWTH_POWER: f64 = 1.0 - METABOLIC_MASS_EXPONENT;

impl Span {
    pub fn gained_g(&self) -> f64 {
        self.to_g - self.from_g
    }

    /// The appetite of one that has stored so much. It eats what builds the body of the profile in the days of
    /// the profile, and for a small one that is most of its food.
    fn appetite(&self, stored_g: f64) -> Appetite {
        let mass_g = self.from_g + stored_g;
        // What it has beyond the full body is store that eats nothing, and it lays from that first.
        let body_g = mass_g.min(self.adult_g);
        let size = body_g.powf(GROWTH_POWER);
        let full = self.adult_g.powf(GROWTH_POWER);
        let tomorrow_g = (full - (full - size) * self.left).powf(1.0 / GROWTH_POWER);
        let upkeep = (0.5 * (body_g + tomorrow_g) / self.adult_g).powf(METABOLIC_MASS_EXPONENT);
        let eggs_g = self.eggs_g * body_g / self.adult_g;
        let molt_days = self.molt_days(size);
        let shell_g = SHELL_SHARE * body_g / molt_days;
        let need = ((tomorrow_g - mass_g + eggs_g + shell_g) / self.food_g).max(0.0);
        Appetite {
            upkeep,
            growth: (need - upkeep * ADULT_KEPT).max(0.0) / GROWTH_EFFICIENCY,
            need,
            size,
            molt_days,
        }
    }

    fn molt_days(&self, size: f64) -> f64 {
        let [young, grown, full] = self.molts;
        let days = if size < young.0 {
            young.1 * size / young.0
        } else {
            let (from, to) = if size < grown.0 {
                (young, grown)
            } else {
                (grown, full)
            };
            let way = ((size - from.0) / (to.0 - from.0).max(f64::MIN_POSITIVE)).min(1.0);
            from.1 + (to.1 - from.1) * way
        };
        days.max(1.0)
    }
}

impl ShrimpRuntimeParams {
    /// How much faster eggs develop than at the first temperature of `egg_days_at_c`.
    ///
    /// The logarithm of the days goes straight from one temperature to the next. Below the first it goes on as far as
    /// cold slows laying, and beyond that and the last nothing more changes.
    pub(crate) fn egg_pace(&self, temp_c: f64) -> f64 {
        let coldest_c = self.optimal_temp_min_c - self.low_temp_repro_ramp_width_c;
        pace_at(self.egg_days_at_c, temp_c, coldest_c)
    }

    /// How much faster juveniles grow than at the first temperature of `juvenile_days_at_c`. Beyond the first and the
    /// last nothing more changes.
    pub(crate) fn juvenile_pace(&self, temp_c: f64) -> f64 {
        pace_at(self.juvenile_days_at_c, temp_c, f64::INFINITY)
    }

    /// From maturity to the full body, on the curve of the sub-adults.
    pub(crate) fn adult_span(&self) -> Span {
        let clutch_g = f64::from(self.base_clutch_size) * self.juvenile_mass_g;
        let days = self.base_spawn_rate.recip() + f64::from(self.egg_duration_days);
        Span {
            from_g: self.mature_mass_g,
            to_g: self.adult_mass_g,
            eggs_g: FEMALES * clutch_g / days,
            ..self.sub_adult_span()
        }
    }

    pub(crate) fn sub_adult_span(&self) -> Span {
        self.span(
            self.sub_adult_mass_g,
            self.mature_mass_g,
            self.subadult_to_adult_days,
        )
    }

    pub(crate) fn juvenile_span(&self) -> Span {
        self.juvenile_span_at(1.0)
    }

    /// The stage of juveniles that grow at `pace`.
    fn juvenile_span_at(&self, pace: f64) -> Span {
        self.span(
            self.juvenile_mass_g,
            self.sub_adult_mass_g,
            self.juvenile_to_subadult_days / pace,
        )
    }

    fn span(&self, from_g: f64, to_g: f64, days: f64) -> Span {
        let days = days.max(1.0);
        let way = |mass_g: f64| self.adult_mass_g.powf(GROWTH_POWER) - mass_g.powf(GROWTH_POWER);
        Span {
            from_g,
            to_g,
            days,
            left: (way(to_g) / way(from_g)).powf((days - DAYS_WITHOUT_GROWTH).max(1.0).recip()),
            adult_g: self.adult_mass_g,
            eggs_g: 0.0,
            food_g: self.adult_food_g(),
            molts: [
                (self.sub_adult_mass_g, self.juvenile_molt_interval_days),
                (self.mature_mass_g, self.sub_adult_molt_interval_days),
                (self.adult_mass_g, self.base_molt_interval_days),
            ]
            .map(|(mass_g, days)| (mass_g.powf(GROWTH_POWER), days)),
        }
    }

    /// Chance of a grown one to die, of that of a cherry shrimp. Where any die, enough do to draw a line through them.
    pub(crate) fn mortality_factor(&self) -> f64 {
        if self.base_mortality_factor > 0.0 {
            self.base_mortality_factor.max(LEAST_MORTALITY)
        } else {
            0.0
        }
    }

    /// The chance to die falls from a hatchling to a grown one of the species with the mass raised to this. Where a profile
    /// gives the grown a higher chance than the line has for a hatchling, all sizes share that chance.
    fn death_power(&self) -> f64 {
        let to_hatchling = |mass_g: f64| (mass_g / self.juvenile_mass_g).ln();
        // The mass at which the line of all species has the chance of a grown one of this. A file may say that none die.
        let factor = self.mortality_factor().max(LEAST_MORTALITY);
        let as_grown = to_hatchling(ADULT_SHRIMP_BIOMASS_G) - factor.ln() / DEATH_POWER;
        DEATH_POWER * as_grown / to_hatchling(self.adult_mass_g)
    }

    /// Daily food of an adult, as the body that holds its carbon.
    fn adult_food_g(&self) -> f64 {
        ADULT_ASSIMILATED_MG_C * self.metabolic_scale() / self.body_carbon_mg_per_g_wet_mass
    }
}

/// How much faster something goes on at `temp_c` than at the first temperature of `curve`, which gives its days at three.
fn pace_at(curve: Option<[[f64; 2]; 3]>, temp_c: f64, coldest_c: f64) -> f64 {
    let Some([first, middle, last]) = curve else {
        return 1.0;
    };
    let temp_c = temp_c.max(coldest_c.min(first[0])).min(last[0]);
    let [from, to] = if temp_c < middle[0] {
        [first, middle]
    } else {
        [middle, last]
    };
    let way = (temp_c - from[0]) / (to[0] - from[0]);
    first[1] / from[1] * (from[1] / to[1]).powf(way)
}

impl StageCohort {
    /// Hold the groups to the count of the stage, the oldest first, and give those in none a group of
    /// their own. Nobody knows when each of them shed last, so they stand anywhere between two molts.
    pub(crate) fn fit_ages(&mut self) {
        let (held, none_empty) = self.ages.iter().fold((0, true), |(held, all), group| {
            (held + u64::from(group.count), all & (group.count > 0))
        });
        if none_empty && held == u64::from(self.count) {
            return;
        }
        let mut left = self.count;
        for group in &mut self.ages {
            group.count = group.count.min(left);
            left -= group.count;
        }
        self.ages.retain(|group| group.count > 0);
        if left > 0 {
            self.ages.push(AgeGroup {
                count: left,
                molts: SPREAD_MOLTS,
                ..AgeGroup::default()
            });
        }
    }

    /// Give each group its part of what the stage has kept since the last time, by what it kept of its food.
    pub(crate) fn share_out(&mut self, reserve_g: f64, kept: &[f64]) {
        self.fit_ages();
        let held_g = self.stored_g();
        if let Some(new_g) = self.new_g(reserve_g) {
            let all: f64 = self
                .ages
                .iter()
                .zip(kept)
                .map(|(g, kept)| f64::from(g.count) * kept)
                .sum();
            if all > 0.0 {
                for (group, kept) in self.ages.iter_mut().zip(kept) {
                    group.stored_g += new_g * kept / all;
                }
                return;
            }
        } else if held_g > 0.0 && (reserve_g - held_g).abs() <= 1e-12 * reserve_g {
            return;
        }
        for group in &mut self.ages {
            group.stored_g = if held_g > 0.0 {
                group.stored_g / held_g * reserve_g
            } else {
                reserve_g / f64::from(self.count)
            };
        }
    }

    /// What the reserve holds beyond the stores, if that is more than rounding.
    fn new_g(&self, reserve_g: f64) -> Option<f64> {
        let new_g = reserve_g - self.stored_g();
        (new_g > 1e-12 * reserve_g).then_some(new_g)
    }

    fn stored_g(&self) -> f64 {
        stored_g(&self.ages)
    }

    /// Mass of the shrimp of the stage, who entered it with `from_g` and of whom none counts for more than `full_g`.
    pub(crate) fn bodies_g(&self, from_g: f64, full_g: f64, params: &ShrimpRuntimeParams) -> f64 {
        let (reserve_g, held_g) = (self.reserve.shrimp_body_g(params), self.stored_g());
        // What was kept or spent since the stores were last shared out is of all by their stores.
        let each_g = if held_g > 0.0 {
            0.0
        } else {
            reserve_g / f64::from(self.count.max(1))
        };
        // Divided first: a file may hold stores so small that the reserve is beyond number times theirs.
        let now_g = |group: &AgeGroup| {
            if held_g > 0.0 {
                group.stored_g / held_g * reserve_g
            } else {
                each_g
            }
        };
        let mut left = self.count;
        let mut bodies = |count: u32, stored_g: f64| {
            let count = count.min(left);
            left -= count;
            f64::from(count) * (from_g + stored_g).min(full_g)
        };
        let grouped: f64 = self
            .ages
            .iter()
            .map(|group| bodies(group.count, now_g(group)))
            .sum();
        grouped + bodies(u32::MAX, each_g)
    }

    /// Days of their stage that all of its shrimp together have behind them.
    pub(crate) fn days_lived(&self) -> f64 {
        let lived = |group: &AgeGroup| f64::from(group.count) * group.days;
        self.ages.iter().map(lived).sum()
    }

    /// Let everyone live `days` more, and count those that have the days and the body to grow up.
    pub(crate) fn age(&mut self, days: f64, span: Span) -> u32 {
        self.fit_ages();
        for group in &mut self.ages {
            group.days = (group.days + days).min(span.days);
        }
        self.ages
            .iter()
            .filter(|group| grown(group, span))
            .map(|group| group.count)
            .sum()
    }

    /// Take `count` of the grown out, the oldest first, once the reserve has paid for their bodies. Return
    /// them as broods that begin the next stage with what each had beyond, and all of that.
    pub(crate) fn take_grown(&mut self, count: u32, span: Span) -> (Vec<AgeGroup>, OrganicMass) {
        let mut left = count;
        let mut broods = Vec::new();
        for group in &mut self.ages {
            if grown(group, span) {
                let taken = group.count.min(left);
                group.count -= taken;
                left -= taken;
                if taken > 0 {
                    broods.push(AgeGroup {
                        count: taken,
                        days: 0.0,
                        stored_g: (group.stored_g - span.gained_g()).max(0.0),
                        molts: group.molts,
                    });
                }
            }
        }
        self.count -= count;
        self.fit_ages();
        let beyond_g = stored_g(&broods);
        let all_g = self.stored_g() + beyond_g;
        let beyond = self
            .reserve
            .take_fraction(if all_g > 1e-9 * span.gained_g() {
                beyond_g / all_g
            } else {
                // What is left is of elements that the others lack.
                f64::from(count) / f64::from(self.count + count)
            });
        (broods, beyond)
    }

    /// Take `count` out, of each group its share. Return the share of the store that is theirs.
    pub(crate) fn take_out(&mut self, count: u32) -> f64 {
        let all = self.count;
        let (mut seen, mut gone) = (0, 0);
        self.leave(|_, group| {
            seen += group;
            let before = std::mem::replace(&mut gone, carriers_among(seen, count, all));
            gone - before
        })
        .1
    }

    /// Ask of each shrimp of a group whether it dies, and take those out of the stage. Return how many they were
    /// and the share of the store that is theirs.
    pub(crate) fn draw_deaths(
        &mut self,
        frailty: &[Frailty],
        mut dies: impl FnMut(Frailty) -> bool,
    ) -> (u32, f64) {
        self.leave(|i, count| {
            let Some(&frailty) = frailty.get(i) else {
                return 0;
            };
            let heads = 0..frailty.heads.min(count);
            heads.filter(|_| dies(frailty)).count() as u32
        })
    }

    fn leave(&mut self, mut leaving: impl FnMut(usize, u32) -> u32) -> (u32, f64) {
        self.fit_ages();
        let (held_g, all) = (self.stored_g(), self.count);
        let (mut gone, mut store_g) = (0, 0.0);
        for (i, group) in self.ages.iter_mut().enumerate() {
            let count = leaving(i, group.count);
            group.count -= count;
            gone += count;
            store_g += f64::from(count) * group.stored_g;
        }
        self.count -= gone;
        self.fit_ages();
        let share = if held_g > 0.0 {
            store_g / held_g
        } else {
            f64::from(gone) / f64::from(all.max(1))
        };
        (gone, share.min(1.0))
    }
}

fn stored_g(broods: &[AgeGroup]) -> f64 {
    let stored = |group: &AgeGroup| f64::from(group.count) * group.stored_g;
    broods.iter().map(stored).sum()
}

fn grown(group: &AgeGroup, span: Span) -> bool {
    // Fractions of a day add up to a little less than the whole.
    group.days >= span.days - 1e-9 && group.stored_g >= span.gained_g() * (1.0 - 1e-9)
}

impl AnimalState {
    /// Feeding demand in adult Neocaridina.
    pub fn feeding_units(&self, params: &ShrimpRuntimeParams) -> f64 {
        self.diet_now(params, 0.0).full() * params.metabolic_scale()
    }

    /// The share of its full appetite that each stage ate in the last days. Nobody goes hungry in an empty one.
    pub(crate) fn satiation(&self, params: &ShrimpRuntimeParams) -> [f64; 3] {
        let diet = self.diet_now(params, 0.0);
        std::array::from_fn(|i| {
            if diet.appetite[i] > 0.0 {
                diet.eaten[i] / diet.appetite[i]
            } else {
                1.0
            }
        })
    }

    /// How far the food of the adults reaches from what keeps their weight, 0, to their fill, 1.
    pub(crate) fn plenty(&self, params: &ShrimpRuntimeParams) -> f64 {
        let diet = self.diet_now(params, 0.0);
        let adults = diet.eaters.iter().filter(|one| one.stage == 0);
        let all: f64 = adults
            .map(|one| one.count * one.full.plenty(one.eaten))
            .sum();
        all / f64::from(self.adult.count.max(1))
    }

    /// Give the broods what their stages have kept since the last time.
    pub(crate) fn share_out(&mut self, params: &ShrimpRuntimeParams, share: f64) {
        let new = |stage: &StageCohort| stage.new_g(stage.reserve.shrimp_body_g(params)).is_some();
        let mut kept = [vec![], vec![], vec![]];
        for stage in self.stages_mut() {
            stage.fit_ages();
        }
        if [&self.adult, &self.sub_adult, &self.juvenile]
            .into_iter()
            .any(new)
        {
            for one in &self.diet_now(params, share).eaters {
                kept[one.stage].push(one.full.kept(share, one.eaten));
            }
        }
        for (kept, stage) in kept.iter().zip(self.stages_mut()) {
            let reserve_g = stage.reserve.shrimp_body_g(params);
            stage.share_out(reserve_g, kept);
        }
    }

    /// Chances of each brood, by stage, to die within a day beside those that every shrimp of its stage has.
    /// `base` is that of an adult at its best, and `crowd` that of a hatchling to be lost among the grown.
    pub(crate) fn frailty(
        &self,
        params: &ShrimpRuntimeParams,
        base: f64,
        crowd: f64,
    ) -> [Vec<Frailty>; 3] {
        let food_g = params.adult_food_g();
        let adult_size = params.adult_mass_g.powf(GROWTH_POWER);
        let power = params.death_power() / GROWTH_POWER;
        let mut frailty = [vec![], vec![], vec![]];
        let mut ages = self.adult.ages.iter();
        for one in &self.diet_now(params, 0.0).eaters {
            // Species that die less often at their best age later.
            let days = match one.stage {
                0 => ages.next().map_or(0.0, |group| group.days) * params.mortality_factor(),
                _ => 0.0,
            };
            let lacking = one.full.upkeep * WEIGHT_KEEPING - one.eaten;
            let hatchling = one.mass_g < LOST_IN_A_CROWD_BELOW_G;
            let crowd = if hatchling { crowd } else { 0.0 };
            frailty[one.stage].push(Frailty {
                small: base * ((adult_size / one.full.size).powf(power) - 1.0).max(0.0) + crowd,
                hungry: if lacking > 0.0 {
                    lacking * food_g / (one.mass_g * BODY_TO_BURN)
                } else {
                    0.0
                },
                old: base * (days / OLD_DAYS).powi(3),
                injured: 0.0,
                hatchling,
                heads: one.count as u32,
            });
        }
        frailty
    }

    /// How many are under 5 mm.
    pub fn hatchlings(&self, params: &ShrimpRuntimeParams) -> u32 {
        let small =
            |brood: &&AgeGroup| params.juvenile_mass_g + brood.stored_g < LOST_IN_A_CROWD_BELOW_G;
        let broods = self.juvenile.ages.iter().filter(small);
        broods.map(|brood| brood.count).sum()
    }

    /// The shells in the tank, by the stage that shed them.
    pub fn shells(&self) -> [&[Shells]; 3] {
        [&self.adult, &self.sub_adult, &self.juvenile].map(|stage| stage.shells.as_slice())
    }

    /// What the shells in the tank hold.
    pub fn shell_matter(&self) -> OrganicMass {
        let mut all = OrganicMass::default();
        for shells in self.shells().into_iter().flatten() {
            all += shells.matter();
        }
        all
    }

    /// Take `share` of what is left of every shell.
    pub(crate) fn take_shells(&mut self, share: f64) -> OrganicMass {
        self.each_shell(|shells| shells.take(share))
    }

    /// Let a day pass over the shells. Return the crumbs.
    pub(crate) fn shells_fall_apart(&mut self) -> OrganicMass {
        let mut crumbs = self.each_shell(Shells::fall_apart);
        // Only a file can bring so many that the next night finds no room.
        for stage in self.stages_mut() {
            while stage.shells.len() >= MOST_NIGHTS_OF_SHELLS {
                crumbs += stage.shells.remove(0).matter();
            }
        }
        crumbs
    }

    fn each_shell(&mut self, mut take: impl FnMut(&mut Shells) -> OrganicMass) -> OrganicMass {
        let mut taken = OrganicMass::default();
        for stage in self.stages_mut() {
            for shells in &mut stage.shells {
                taken += take(shells);
            }
            stage.shells.retain(|shells| shells.left > 0.0);
        }
        taken
    }

    /// Bring every brood a day nearer to its next molts, at `pace` of the best temperature. Return who shed their
    /// shells, for each brood of the adults, the sub-adults and the juveniles, and the shells.
    ///
    /// The store pays for them. Whoever has less in store than a shell takes makes a thinner one of that. What the
    /// adults hold for the eggs that they carry stays.
    pub(crate) fn molt(
        &mut self,
        params: &ShrimpRuntimeParams,
        pace: f64,
    ) -> [(Vec<Molting>, Shells); 3] {
        for stage in self.stages_mut() {
            stage.fit_ages();
        }
        let intervals = [
            params.base_molt_interval_days,
            params.sub_adult_molt_interval_days,
            params.juvenile_molt_interval_days,
        ];
        let eggs_g = f64::from(self.eggs_carried()) * params.juvenile_mass_g;
        let days: Vec<_> = (self.diet_now(params, 0.0).eaters.iter())
            .map(|one| (one.mass_g.min(params.adult_mass_g), one.full.molt_days))
            .collect();
        let mut days = days.into_iter();
        let mut stages = self
            .stages_mut()
            .into_iter()
            .zip(intervals)
            .zip([eggs_g, 0.0, 0.0]);
        std::array::from_fn(|_| {
            let ((stage, interval), kept_g) = stages.next().expect("there are three stages");
            let mut molting = Vec::with_capacity(stage.ages.len());
            let (mut count, mut bodies_g, mut shells_g) = (0, 0.0, 0.0);
            for (group, (body_g, days)) in stage.ages.iter_mut().zip(&mut days) {
                let shed = group.molt(pace / days);
                let heads = f64::from(shed);
                let shell_g = (SHELL_SHARE * body_g).min(group.stored_g);
                group.stored_g -= shell_g * heads / f64::from(group.count);
                count += shed;
                bodies_g += body_g * heads;
                shells_g += shell_g * heads;
                molting.push(Molting {
                    count: shed,
                    // Nobody sheds more than once a day.
                    interval: days / interval.max(1.0),
                    hatchlings: body_g < LOST_IN_A_CROWD_BELOW_G,
                });
            }
            let reserve_g = stage.reserve.shrimp_body_g(params);
            let paid_g = shells_g.min(reserve_g - kept_g).max(0.0);
            let shells = Shells {
                count,
                days: 0,
                body_g: bodies_g / f64::from(count.max(1)),
                shed: if paid_g > 0.0 {
                    stage.reserve.take_fraction(paid_g / reserve_g)
                } else {
                    OrganicMass::default()
                },
                left: 1.0,
            };
            (molting, shells)
        })
    }

    /// Work out who eats and keeps what until the next midnight, unless the plan is still for the shrimp that there are.
    /// Upkeep keeps `share` of its food.
    pub(crate) fn plan_diet(&mut self, params: &ShrimpRuntimeParams, share: f64) {
        if !self.diet_holds(params) {
            self.diet = self.diet_at(params, share);
        }
    }

    pub(crate) fn stages_mut(&mut self) -> [&mut StageCohort; 3] {
        [&mut self.adult, &mut self.sub_adult, &mut self.juvenile]
    }

    /// Add grown shrimp to the adults. Return a reserve that an empty stage still held.
    #[must_use]
    pub(crate) fn stock(&mut self, count: u32, params: &ShrimpRuntimeParams) -> OrganicMass {
        let stored_g = params.adult_mass_g - params.mature_mass_g;
        let count = count.min(u32::MAX - self.adult.count);
        if self.adult.count == 0 {
            // They are no readier to lay for those that lived here.
            self.spawn_progress_accum = 0.0;
        }
        let displaced = self.adult.receive_entrants(
            count,
            OrganicMass::shrimp(f64::from(count) * stored_g, params),
            super::biology::DEFAULT_STAGE_CONDITION_INDEX,
        );
        let bought = AgeGroup {
            count,
            days: BOUGHT_DAYS,
            stored_g,
            molts: SPREAD_MOLTS,
        };
        // Those that came on the same day are one brood, or each lot of them would shed on the same nights.
        let alike = |group: &&mut AgeGroup| AgeGroup { count, ..**group } == bought;
        if let Some(group) = self.adult.ages.iter_mut().find(alike) {
            group.count += count;
        } else if count > 0 {
            self.adult.ages.push(bought);
        }
        displaced
    }

    fn counts(&self) -> [u32; 3] {
        [self.adult.count, self.sub_adult.count, self.juvenile.count]
    }

    fn diet_now(&self, params: &ShrimpRuntimeParams, share: f64) -> Cow<'_, Diet> {
        if self.diet_holds(params) {
            Cow::Borrowed(&self.diet)
        } else {
            Cow::Owned(self.diet_at(params, share))
        }
    }

    /// Whether the plan is for the shrimp that there are, with their stores and the food of these days.
    fn diet_holds(&self, params: &ShrimpRuntimeParams) -> bool {
        let mut known = self.diet.eaters.iter();
        let mut is_next = |count: u32, mass_g: f64| {
            known
                .next()
                .is_some_and(|one| (one.count, one.mass_g) == (f64::from(count), mass_g))
        };
        self.diet.counts == self.counts()
            && self.diet.fed == self.fed
            && self.diet.juvenile_pace == self.juvenile_pace
            && [
                (&self.adult, params.mature_mass_g),
                (&self.sub_adult, params.sub_adult_mass_g),
                (&self.juvenile, params.juvenile_mass_g),
            ]
            .into_iter()
            .all(|(stage, from_g)| {
                let mut groups = stage.ages.iter();
                groups.all(|group| is_next(group.count, from_g + group.stored_g))
            })
            && known.next().is_none()
    }

    fn diet_at(&self, params: &ShrimpRuntimeParams, share: f64) -> Diet {
        let mut diet = Diet {
            counts: self.counts(),
            ..Diet::default()
        };
        diet.eaters = self.eaters(params);
        diet.fed = self.fed;
        diet.juvenile_pace = self.juvenile_pace;
        for one in &diet.eaters {
            diet.appetite[one.stage] += one.count * one.full.total();
            diet.eaten[one.stage] += one.count * one.eaten;
            diet.upkeep += one.count * one.full.upkeep;
            diet.kept[one.stage] += one.count * one.full.kept(share, one.eaten);
        }
        diet
    }

    /// All shrimp by stage and brood, with what they get of the food of these days.
    fn eaters(&self, params: &ShrimpRuntimeParams) -> Vec<Eaters> {
        let eaters = |stage, count, mass_g: f64, full, search| Eaters {
            stage,
            count: f64::from(count),
            mass_g,
            full,
            search,
            eaten: 0.0,
        };
        let search = |mass_g: f64| mass_g.min(params.adult_mass_g).powf(SEARCH_POWER);
        let broods = self.adult.ages.len() + self.sub_adult.ages.len() + self.juvenile.ages.len();
        let mut all = Vec::with_capacity(3 + broods);
        for (i, stage, span) in [
            (0, &self.adult, params.adult_span()),
            (1, &self.sub_adult, params.sub_adult_span()),
            (
                2,
                &self.juvenile,
                params.juvenile_span_at(self.juvenile_pace),
            ),
        ] {
            let mut left = stage.count;
            // Broods whose stores are as they were want what they wanted. They keep their order, and new
            // ones come last.
            let same_pace = self.diet.juvenile_pace == self.juvenile_pace;
            let known = self.diet.eaters.iter();
            let mut known = known.filter(|one| one.stage == i && same_pace);
            for group in &stage.ages {
                let count = group.count.min(left);
                left -= count;
                let mass_g = span.from_g + group.stored_g;
                let (full, search) = known.find(|one| one.mass_g == mass_g).map_or_else(
                    || (span.appetite(group.stored_g), search(mass_g)),
                    |one| (one.full, one.search),
                );
                all.push(eaters(i, count, mass_g, full, search));
            }
            if left > 0 {
                let full = span.appetite(0.0);
                all.push(eaters(i, left, span.from_g, full, search(span.from_g)));
            }
        }
        let mut order: Vec<&mut Eaters> = all.iter_mut().collect();
        let full: f64 = order.iter().map(|one| one.count * one.full.total()).sum();
        // The large sit on food that was given until they have enough.
        let mut given = self.fed.given * full;
        order.sort_by(|a, b| b.mass_g.total_cmp(&a.mass_g));
        for one in &mut order {
            one.eaten = one.full.total().min(given / one.count.max(1.0));
            given = (given - one.eaten * one.count).max(0.0);
        }
        // Film and crumbs lie everywhere. All search as much as their body lets them, and those that have enough
        // leave the rest to the others. Appetite rises more slowly than the ground that they search, so when food is
        // short the small go hungry first. Where the food is poor, some are full before they have had their need.
        let mut found = self.fed.found * full;
        let mut searched: f64 = order.iter().map(|one| one.count * one.search).sum();
        let Fed { worth, most, .. } = self.fed;
        let room = |one: &Eaters| {
            let mut left = one.full.total() - one.eaten;
            if worth < 1.0 {
                left = left.min(worth * (one.ceiling(most) - one.eaten));
            }
            left / one.search
        };
        order.sort_by(|a, b| room(a).total_cmp(&room(b)));
        for one in order {
            let part = found / searched.max(f64::MIN_POSITIVE);
            let more = (part.min(room(one)) * one.search).max(0.0);
            one.eaten += more;
            found = (found - one.count * more).max(0.0);
            searched -= one.count * one.search;
        }
        // The means of several days may hold more than all ceilings together. It goes by what each still wants.
        let left = |one: &Eaters| one.full.total() - one.eaten;
        let wanted: f64 = all.iter().map(|one| one.count * left(one)).sum();
        if found > 0.0 && wanted > 0.0 {
            let part = (found / wanted).min(1.0);
            for one in &mut all {
                one.eaten += part * left(one);
            }
        }
        all
    }

    /// Add what the colony has kept to the stages, by what each keeps.
    pub(crate) fn keep(&mut self, kept: OrganicMass) {
        let all: f64 = self.diet.kept.iter().sum();
        if all > 0.0 {
            let [adult, sub_adult, juvenile] = self.diet.kept.map(|part| kept.scale(part / all));
            self.adult.reserve += adult;
            self.sub_adult.reserve += sub_adult;
            self.juvenile.reserve += juvenile;
        }
    }

    /// Given food that the colony ate in the last 24 hours, in g.
    pub fn given_last_day_g(&self) -> f64 {
        self.given_by_hour.iter().sum()
    }

    /// Take the part that `leaving` of the planned eaters have in what the colony is digesting. What they ate of the
    /// last day's food no longer counts for those that stay.
    pub(crate) fn take_meal(&mut self, leaving: [u32; 3]) -> OrganicMass {
        let stages = self.diet.appetite.iter().zip(self.diet.counts).zip(leaving);
        let theirs: f64 = stages
            .map(|((appetite, count), leaving)| {
                appetite * f64::from(leaving) / f64::from(count.max(1))
            })
            .sum();
        let share = (theirs / self.diet.full().max(f64::MIN_POSITIVE)).min(1.0);
        for eaten_g in &mut self.given_by_hour {
            *eaten_g *= 1.0 - share;
        }
        self.digesting.take_fraction(share) + self.digesting_given.take_fraction(share)
    }

    /// All that the colony is digesting.
    pub fn meal(&self) -> OrganicMass {
        self.digesting + self.digesting_given
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ProcessParams;

    #[test]
    fn the_adult_eats_and_keeps_as_the_defaults_say() {
        let params = ProcessParams::default();
        let food = OrganicMass::algae(params.shrimp_periphyton_grazing_g_per_shrimp_per_day);
        let assimilated = food.c_mg * params.shrimp_assimilation_efficiency;
        assert!((assimilated - ADULT_ASSIMILATED_MG_C).abs() < 1e-9);
        assert_eq!(ADULT_KEPT, params.shrimp_growth_fraction_of_assimilated);
        // What a grown one has beyond its body eats nothing.
        let span = ShrimpRuntimeParams::default().adult_span();
        assert_eq!(span.appetite(0.2).upkeep, span.appetite(0.07).upkeep);
    }

    #[test]
    fn a_brood_sheds_once_in_an_interval_and_soon_on_all_days_alike() {
        let nights = |count, molts, days| -> Vec<u32> {
            let mut brood = AgeGroup {
                count,
                molts,
                ..AgeGroup::default()
            };
            (0..days).map(|_| brood.molt(1.0 / 28.0)).collect()
        };
        let bought = nights(100, MANY_MOLTS + 0.5, 280);
        assert_eq!(bought.iter().sum::<u32>(), 1000);
        assert!(bought.iter().all(|&shed| shed <= 4), "{bought:?}");
        assert_eq!(nights(1, MANY_MOLTS + 0.5, 280).iter().sum::<u32>(), 10);
        // Those that hatched together shed within two weeks at first, and later as the others do.
        let hatched = nights(100, 0.0, 280);
        assert_eq!(hatched[..20].iter().sum::<u32>(), 0);
        assert!(hatched[20..36].iter().sum::<u32>() > 95);
        assert!(hatched[112..].iter().all(|&shed| shed <= 4), "{hatched:?}");
        let sum = hatched.iter().sum::<u32>();
        assert!((950..=1000).contains(&sum), "{sum}");
    }

    #[test]
    fn the_small_shed_more_often() {
        let params = ShrimpRuntimeParams::default();
        let days = |span: Span, stored_g| span.appetite(stored_g).molt_days;
        let hatched = days(params.juvenile_span(), 0.0);
        assert!((3.0..4.5).contains(&hatched), "{hatched}");
        for (span, stored_g, of_profile) in [
            (
                params.sub_adult_span(),
                0.0,
                params.juvenile_molt_interval_days,
            ),
            (
                params.adult_span(),
                0.0,
                params.sub_adult_molt_interval_days,
            ),
            (params.adult_span(), 1.0, params.base_molt_interval_days),
        ] {
            assert!((days(span, stored_g) - of_profile).abs() < 1e-9);
        }
    }

    #[test]
    fn newcomers_do_not_inherit_the_hunger_of_as_many_before_them() {
        let params = ShrimpRuntimeParams::default();
        let mut animal = AnimalState::default();
        animal.adult.count = 10;
        animal.fed.found = 0.1;
        animal.plan_diet(&params, ADULT_KEPT);
        assert!(animal.diet.eaten[0] < 0.2 * animal.diet.appetite[0]);
        animal.fed = Fed::default();
        animal.plan_diet(&params, ADULT_KEPT);
        assert_eq!(animal.diet.eaten, animal.diet.appetite);
    }

    #[test]
    fn the_small_go_hungry_first_where_film_is_short() {
        let params = ShrimpRuntimeParams::default();
        let mut animal = AnimalState::with_adults(10, &params);
        animal.juvenile.count = 400;
        animal.juvenile.ages = [0.01, 0.0]
            .map(|stored_g| AgeGroup {
                count: 200,
                days: 1.0,
                stored_g,
                ..AgeGroup::default()
            })
            .into();
        let mut sated = |found| {
            animal.fed.found = found;
            let diet = animal.diet_at(&params, ADULT_KEPT);
            [0, 1, 2].map(|i| {
                let one = &diet.eaters[i];
                (one.eaten / one.full.total(), one.eaten / one.search)
            })
        };
        let [adults, larger, hatchlings] = sated(0.5);
        assert!(adults.0 > 1.4 * larger.0 && larger.0 > 1.4 * hatchlings.0);
        assert!((larger.1 / hatchlings.1 - 1.0).abs() < 1e-9);
        assert!(sated(1.0).iter().all(|one| (one.0 - 1.0).abs() < 1e-9));
    }

    #[test]
    fn fed_hatchlings_die_as_often_as_small_fish_in_tanks() {
        let params = ShrimpRuntimeParams::default();
        let mut animal = AnimalState::with_adults(1, &params);
        animal.juvenile.count = 1;
        let [adult, _, hatchling] = animal.frailty(&params, 0.002, 0.0);
        // Of 100 hatchlings 97 see the next day.
        assert!((0.028..0.031).contains(&hatchling[0].small));
        assert_eq!([adult[0].small, hatchling[0].hungry], [0.0; 2]);

        // A hatchling of a small species dies as its mass says, and a grown one as its profile says.
        let small = ShrimpRuntimeParams {
            adult_mass_g: params.adult_mass_g / 9.0,
            mature_mass_g: params.mature_mass_g / 9.0,
            sub_adult_mass_g: params.sub_adult_mass_g / 9.0,
            ..params
        };
        let mut animal = AnimalState::with_adults(1, &small);
        animal.juvenile.count = 1;
        let [adult, _, of_small] = animal.frailty(&small, 0.002, 0.0);
        assert_eq!(adult[0].small, 0.0);
        assert!((of_small[0].small - hatchling[0].small).abs() < 1e-9);
        // That holds for one whose grown ones die less often too.
        let steady = ShrimpRuntimeParams {
            base_mortality_factor: 0.4,
            ..small.clone()
        };
        let [adult, _, young] = animal.frailty(&steady, 0.4 * 0.002, 0.0);
        assert_eq!(adult[0].small, 0.0);
        assert!((0.4 * 0.002 + young[0].small - 0.002 - of_small[0].small).abs() < 1e-9);
        // Also where next to none die.
        let hardly = ShrimpRuntimeParams {
            base_mortality_factor: 1e-300,
            ..small.clone()
        };
        let base = hardly.mortality_factor() * 0.002;
        let young = animal.frailty(&hardly, base, 0.0)[2][0].small;
        assert!((base + young - 0.002 - of_small[0].small).abs() < 1e-9);
        let deathless = ShrimpRuntimeParams {
            base_mortality_factor: 0.0,
            ..small
        };
        assert_eq!(animal.frailty(&deathless, 0.0, 0.0)[2][0].small, 0.0);
    }

    #[test]
    fn a_colony_weighs_and_crowds_by_what_its_young_have_grown() {
        let params = ShrimpRuntimeParams::default();
        let mut animal = AnimalState::default();
        animal.juvenile.count = 100;
        let hatched_g = 100.0 * params.juvenile_mass_g;
        assert!((animal.wet_biomass_g(&params) - hatched_g).abs() < 1e-12);
        animal.juvenile.reserve = OrganicMass::shrimp(100.0 * 0.04, &params);
        assert!((animal.wet_biomass_g(&params) - hatched_g - 4.0).abs() < 1e-9);
        let adults = (hatched_g + 4.0) / params.adult_mass_g;
        assert!((animal.crowding_units(&params) - adults).abs() < 1e-9);
        // What one adult has to spare is not the body of another: 170 mg here, not 200.
        let mut adults = AnimalState::with_adults(2, &params);
        adults.adult.ages = [0.1, 0.0]
            .map(|stored_g| AgeGroup {
                count: 1,
                days: 1.0,
                stored_g,
                ..AgeGroup::default()
            })
            .into();
        adults.adult.reserve = OrganicMass::shrimp(0.1, &params);
        assert!((adults.wet_biomass_g(&params) - 0.17).abs() < 1e-9);
        // What both have kept since is of both.
        adults.adult.ages[0].stored_g = 0.0;
        assert!((adults.wet_biomass_g(&params) - 0.2).abs() < 1e-9);
        // Stores of a file as small as a number can be hold all of a reserve too.
        adults.adult.ages[0].stored_g = 1e-320;
        assert!((adults.wet_biomass_g(&params) - 0.17).abs() < 1e-9);
    }
}
