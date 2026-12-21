use tank_core::*;

#[test]
fn organic_mass_projection_avoids_intermediate_overflow() {
    let high_nitrogen = OrganicMass::from_grams(0.25, f64::MAX);
    assert_eq!(high_nitrogen.n_mg, 250.0);
    assert_eq!(high_nitrogen.c_mg, 250.0 / f64::MAX);

    let near_milligram_limit = OrganicMass::from_grams(f64::MAX / 750.0, 1.0);
    assert!(near_milligram_limit.is_finite());
    assert_eq!(near_milligram_limit.n_mg, near_milligram_limit.c_mg);
    assert!(near_milligram_limit.c_mg > f64::MAX / 2.0);
    let at_limit = OrganicMass::from_grams(1.967_632_753_184_862_3e305, 0.094_532_050_563_547_48);
    assert!(at_limit.is_finite());
    let nitrogen_at_limit =
        OrganicMass::from_grams(2.191_433_073_629_917_6e305, 4.565_686_530_274_421);
    assert_eq!(nitrogen_at_limit.n_mg, f64::MAX);
    assert!(!OrganicMass::from_grams(f64::INFINITY, 1.0).is_finite());
}

#[test]
fn organic_mass_split_conserves() {
    let pool = OrganicMass {
        n_mg: 23.0,
        c_mg: 811.0,
        p_mg: 7.0,
    };
    assert_eq!(pool.dry_mass_g(), 0.834);
    for fraction in [0.0, 0.125, 0.5, 1.0] {
        let (kept, removed) = pool.split(fraction);
        assert_eq!(kept + removed, pool);
        assert_eq!(pool - removed, kept);
        assert_eq!(removed.p_mg, 7.0 * fraction);
        assert!(kept.is_finite() && !kept.has_negative());
    }
    assert!((OrganicMass::default() - pool).has_negative());
    assert!(!OrganicMass {
        p_mg: f64::NAN,
        ..pool
    }
    .is_finite());
}

#[test]
fn plant_dry_mass_has_macrophyte_cn_and_algae_preserves_projection_bits() {
    let plant = OrganicMass::plant(1.0);
    let molar_cn = (plant.c_mg / 12.011) / (plant.n_mg / 14.007);
    assert!((15.0..=30.0).contains(&molar_cn));
    close(molar_cn, 18.0);
    close(plant.n_mg, 28.0);
    close(plant.p_mg, 4.0);
    assert!(plant.n_mg + plant.c_mg + plant.p_mg < 1000.0);
    for i in 1..1000 {
        let g = f64::from(i) / 997.0;
        assert_eq!(algae_carbon_mg(g).to_bits(), ((g * 35.0) / 0.16).to_bits());
    }
    let meta = composition_param_meta();
    for name in [
        "plant_n_to_c_ratio",
        "algae_n_to_c_ratio",
        "microbe_n_to_c_ratio",
    ] {
        assert!(meta[name].source.is_some() && meta[name].confidence.is_some());
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= (expected.abs() * 1e-9).max(1e-12),
        "expected {expected}, got {actual}"
    );
}

fn check_mass(mass: OrganicMass, n: f64, c: f64) {
    close(mass.n_mg, n);
    close(mass.c_mg, c);
}

#[test]
fn w0_legacy_save_migrates() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(1415));
    state.process_params.feed_n_to_c_ratio = 0.37;
    state.detritus.dissolved_feed_residue_g_total = 0.678;
    let actions = vec![PlayerAction::Feed { grams: 0.2 }];
    let mut json = serde_json::to_value(SaveFile::new(state, actions.clone())).unwrap();
    json["schema_version"] = 14.into();
    for guild in [
        "ammonia_oxidizer_biomass_g",
        "nitrite_oxidizer_biomass_g",
        "comammox_biomass_g",
    ] {
        json["state"]["microbe"][guild] = 0.0.into();
    }
    for (path, pool, legacy, g) in [
        (
            "/state/detritus",
            "particulate_organics",
            "particulate_organics_g_total",
            1.7,
        ),
        (
            "/state/detritus",
            "fine_detritus",
            "fine_detritus_g_total",
            0.933,
        ),
        ("/state/microfauna", "reserve", "reserve_g", 0.17),
        ("/state/animal/adult", "reserve", "reserve_g", 0.035),
        ("/state/animal/sub_adult", "reserve", "reserve_g", 0.026),
        ("/state/animal/juvenile", "reserve", "reserve_g", 0.008),
    ] {
        let obj = json.pointer_mut(path).unwrap().as_object_mut().unwrap();
        assert!(obj.remove(pool).is_some());
        obj.insert(legacy.into(), g.into());
    }
    let save = SaveFile::from_json(&json.to_string())?;
    assert_eq!(save.schema_version, tank_core::SCHEMA_VERSION);
    assert_eq!(save.queued_actions, actions);
    let s = &save.state;
    assert_eq!(s.detritus.dissolved_feed_residue_g_total, 0.678);
    for (mass, grams) in [
        (s.detritus.particulate_organics, 1.7),
        (s.detritus.fine_detritus, 0.933),
        (s.microfauna.reserve, 0.17),
        (s.animal.adult.reserve, 0.035),
        (s.animal.sub_adult.reserve, 0.026),
        (s.animal.juvenile.reserve, 0.008),
    ] {
        check_mass(mass, grams * 1000.0 * 0.37 / 1.37, grams * 1000.0 / 1.37);
        close(mass.dry_mass_g(), grams);
    }
    let snapshot = save.into_engine()?.snapshot();
    close(snapshot.detritus_particulate_g_total, 1.7);
    close(snapshot.detritus_fine_g_total, 0.933);
    let mut minimal = json.clone();
    minimal["state"]["process_params"]
        .as_object_mut()
        .unwrap()
        .remove("feed_n_to_c_ratio");
    minimal["state"]["microfauna"]
        .as_object_mut()
        .unwrap()
        .remove("reserve_g");
    let old = SaveFile::from_value(minimal)?.state;
    check_mass(old.microfauna.reserve, 0.0, 0.0);
    check_mass(
        old.detritus.fine_detritus,
        933.0 * 0.16 / 1.16,
        933.0 / 1.16,
    );
    for ratio in [0.0, -1.0] {
        let mut invalid = json.clone();
        invalid["state"]["process_params"]["feed_n_to_c_ratio"] = ratio.into();
        assert!(matches!(
            SaveFile::from_value(invalid),
            Err(SimError::SchemaMigration {
                from: 14,
                to: 15,
                ..
            })
        ));
    }
    json["state"]["microfauna"]["reserve_g"] = (-0.1).into();
    assert!(matches!(
        SaveFile::from_value(json),
        Err(SimError::SchemaMigration {
            from: 14,
            to: 15,
            ..
        })
    ));
    Ok(())
}

fn mixed_state() -> TankState {
    let mut state = TankState::new(SimSeed(1500));
    state.process_params.feed_n_to_c_ratio = 0.25;
    state.shrimp_params.body_nitrogen_mg_per_g_wet_mass = 40.0;
    state.shrimp_params.body_carbon_mg_per_g_wet_mass = 190.0;
    state.detritus.particulate_organics = OrganicMass {
        n_mg: 20.0,
        c_mg: 480.0,
        p_mg: 8.0,
    };
    state.detritus.fine_detritus = OrganicMass {
        n_mg: 120.0,
        c_mg: 80.0,
        p_mg: 6.0,
    };
    state.microfauna.reserve = OrganicMass::from_nc(1.0, 3.0);
    state.animal.adult.count = 10;
    state.animal.adult.reserve = OrganicMass {
        n_mg: 14.0,
        c_mg: 6.0,
        p_mg: 0.5,
    };
    state.animal.juvenile.count = 3;
    state.animal.juvenile.reserve = OrganicMass::from_nc(2.0, 19.0);
    state.animal.sub_adult.count = 1;
    state.animal.sub_adult.reserve = OrganicMass::from_nc(0.34, 2.1);
    state
}

#[test]
fn seeded_replay_preserves_every_bit() -> Result<(), SimError> {
    let mut engine = Engine::from_parts(mixed_state(), vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(53)?;
    engine.apply_action(PlayerAction::Feed { grams: 0.364 })?;
    let json = SaveFile::from_engine(&engine).to_json_pretty()?;
    let mut loaded = SaveFile::from_json(&json)?.into_engine()?;
    loaded.enable_budget_tracking();
    for hours in [0, 1, 19, 27, 144] {
        engine.step_hours(hours)?;
        loaded.step_hours(hours)?;
        assert_eq!(engine.full_state(), loaded.full_state());
        assert_eq!(
            SaveFile::from_engine(&engine).to_json_pretty()?,
            SaveFile::from_engine(&loaded).to_json_pretty()?
        );
    }
    Ok(())
}

#[test]
fn invalid_element_cannot_hide_in_positive_total() {
    let mut state = mixed_state();
    state.microfauna.reserve.n_mg = -1.0;
    assert!(enforce_invariants(&mut state).is_err());
    state.microfauna.reserve.n_mg = 1.0;
    state.detritus.fine_detritus.p_mg = f64::NAN;
    assert!(enforce_invariants(&mut state).is_err());
}

fn closed(before: &TankState, after: &TankState) {
    close(after.total_nitrogen(), before.total_nitrogen());
    close(after.total_carbon(), before.total_carbon());
    close(total_phosphorus_mg(after), total_phosphorus_mg(before));
}

fn action(
    state: &TankState,
    action: PlayerAction,
    n: f64,
    c: f64,
    p: f64,
) -> (TankState, BudgetDelta) {
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    engine.enable_budget_tracking();
    engine.apply_action(action).unwrap();
    engine.step_hours(1).unwrap();
    let delta = engine.budget_ledger().unwrap().ticks[0]
        .entries
        .iter()
        .find(|entry| entry.label.starts_with("action:"))
        .unwrap()
        .delta;
    close(delta.nitrogen.net_mg(), n);
    close(delta.carbon.net_mg(), c);
    close(delta.phosphorus.net_mg(), p);
    (engine.full_state().clone(), delta)
}

#[test]
fn mixed_imports_trims_siphon_stocking_and_removal() {
    use PlayerAction::*;
    let mut s = mixed_state();
    s.process_params.feed_leach_rate_per_hour = 0.0;
    s.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    let (fed, _) = action(&s, Feed { grams: 0.25 }, 50.0, 200.0, 3.45);
    check_mass(fed.detritus.particulate_organics, 70.0, 680.0);
    let (siphoned, _) = action(
        &fed,
        SiphonDetritus { fraction: 0.25 },
        -47.5,
        -190.0,
        -(8.0 + 6.0 + 3.45) * 0.25,
    );
    check_mass(siphoned.detritus.fine_detritus, 90.0, 60.0);
    check_mass(siphoned.detritus.particulate_organics, 52.5, 510.0);

    let g = s.plant_guilds.iter().map(|p| p.biomass_g).sum::<f64>() * 0.25;
    let (trimmed, _) = action(
        &s,
        TrimPlantsAndRemove { fraction: 0.25 },
        -g * 28.0,
        -plant_carbon_mg(g),
        -g * 4.0,
    );
    assert_eq!(trimmed.detritus, s.detritus);
    let (left, _) = action(
        &s,
        TrimPlantsAndLeaveCuttings { fraction: 0.25 },
        0.0,
        0.0,
        0.0,
    );
    close(left.detritus.fine_detritus.p_mg, 6.0 + 4.0 * g);
    check_mass(
        left.detritus.fine_detritus,
        120.0 + g * 28.0,
        80.0 + plant_carbon_mg(g),
    );

    let (added, _) = action(
        &s,
        AddShrimp { count: 2 },
        0.24 * 40.0,
        0.24 * 190.0,
        0.24 * 2.0,
    );
    assert_eq!(added.animal.adult.reserve, s.animal.adult.reserve);
    let (removed, _) = action(
        &s,
        RemoveShrimp { count: 5 },
        -24.0 - 7.0,
        -114.0 - 3.0,
        -1.2 - 0.25,
    );
    check_mass(removed.animal.adult.reserve, 7.0, 3.0);
}

#[test]
fn water_change_exports_algae_and_dissolved_material_once() {
    let mut s = mixed_state();
    s.algae.suspended_biomass_g = 0.5;
    s.water.dissolved_organic_nitrogen_mg_n_total = 2.0;
    s.water.dissolved_organic_carbon_mg_c_total = 17.0;
    s.detritus.dissolved_feed_residue_g_total = 0.019;
    let before = s.clone();
    let source = SourceWaterProfile {
        don_mg_n_per_l: 0.4,
        doc_mg_c_per_l: 1.2,
        phosphate_mg_p_per_l: 0.35,
        ..SourceWaterProfile::zero()
    };
    let delta = systems::water_change::apply_water_change_with_budget(&mut s, 25.0, &source);
    let w = &before.water;
    let n = (2.0
        + w.ammonia_total_mg_n_total
        + w.nitrite_mg_n_total
        + w.nitrate_mg_n_total
        + 0.5 * 35.0)
        * 0.25;
    let c = (17.0 + w.dissolved_inorganic_carbon_mg_c_total + 0.5 * 35.0 / 0.16) * 0.25;
    let l = before.water_volume_l() * 0.25;
    close(delta.nitrogen.out_mg, n);
    close(delta.carbon.out_mg, c);
    close(delta.nitrogen.in_mg, l * 0.4);
    close(delta.carbon.in_mg, l * 1.2);
    let exported_p = 0.25 * (w.phosphate_mg_p_total + 0.5 * 5.0);
    close(delta.phosphorus.out_mg, exported_p);
    close(delta.phosphorus.in_mg, l * 0.35);
    close(
        total_phosphorus_mg(&s),
        total_phosphorus_mg(&before) + l * 0.35 - exported_p,
    );
    close(s.total_nitrogen(), before.total_nitrogen() + l * 0.4 - n);
    close(s.total_carbon(), before.total_carbon() + l * 1.2 - c);
    close(s.detritus.dissolved_feed_residue_g_total, 0.019 * 0.75);
}

#[test]
fn microbial_turnover_and_filter_cleaning_use_tissue_composition() {
    let mut s = mixed_state();
    s.process_params.feed_leach_rate_per_hour = 0.0;
    s.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    s.process_params.decomposer_vmax_per_hour = 0.0;
    s.process_params.denitrification_vmax_mg_n_per_l_per_hour = 0.0;
    s.water.ammonia_total_mg_n_total = 0.0;
    s.water.nitrite_mg_n_total = 0.0;
    let microbes = |m: &MicrobeState| {
        m.decomposer_biomass_g
            + m.ammonia_oxidizer_biomass_g
            + m.nitrite_oxidizer_biomass_g
            + m.comammox_biomass_g
    };
    let initial = microbes(&s.microbe);
    let mut decayed = s.clone();
    systems::nitrogen_cycle::step_nitrogen_cycle(&mut decayed);
    closed(&s, &decayed);
    let (cleaned, delta) = action(
        &s,
        PlayerAction::CleanFilter { intensity: 0.8 },
        0.0,
        0.0,
        0.0,
    );
    assert!(delta.nitrogen.in_mg > 0.0 && delta.carbon.in_mg > 0.0);
    assert!(microbes(&cleaned.microbe) < microbes(&decayed.microbe));
    for after in [decayed, cleaned] {
        let loss = initial - microbes(&after.microbe);
        assert!(loss > 0.0);
        close(
            after.water.phosphate_mg_p_total - s.water.phosphate_mg_p_total,
            7.4 * loss,
        );
        close(
            after.water.dissolved_organic_nitrogen_mg_n_total,
            loss * 200.0 * 0.16 / 1.16,
        );
        close(
            after.water.dissolved_organic_carbon_mg_c_total,
            loss * 200.0 / 1.16,
        );
    }
}

#[test]
fn leaching_dissolution_and_mineralization_preserve_mixed_elements() {
    let mut s = mixed_state();
    s.substrate_layers[0].detritus_trapping_index = 0.0;
    s.process_params.feed_leach_rate_per_hour = 0.5;
    s.process_params.fine_detritus_dissolution_rate_per_hour = 0.25;
    s.microbe.set_decomposer_total(0.0);
    s.microbe.ammonia_oxidizer_biomass_g = 0.0;
    s.microbe.nitrite_oxidizer_biomass_g = 0.0;
    s.microbe.comammox_biomass_g = 0.0;
    s.process_params.denitrification_vmax_mg_n_per_l_per_hour = 0.0;
    let before = s.clone();
    systems::nitrogen_cycle::step_nitrogen_cycle(&mut s);
    closed(&before, &s);
    check_mass(s.detritus.particulate_organics, 10.0, 240.0);
    check_mass(s.detritus.fine_detritus, 97.5, 240.0);
    close(s.water.dissolved_organic_nitrogen_mg_n_total, 32.5);
    close(s.water.dissolved_organic_carbon_mg_c_total, 80.0);
    close(
        s.water.phosphate_mg_p_total - before.water.phosphate_mg_p_total,
        2.5,
    );
    close(s.detritus.dissolved_feed_residue_g_total, 0.1125);

    s.process_params.feed_leach_rate_per_hour = 0.0;
    s.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    s.microbe.set_decomposer_total(0.1);
    let before = s.clone();
    systems::nitrogen_cycle::step_nitrogen_cycle(&mut s);
    closed(&before, &s);
    assert!(s.water.ammonia_total_mg_n_total > before.water.ammonia_total_mg_n_total);
    assert!(
        s.water.dissolved_inorganic_carbon_mg_c_total
            > before.water.dissolved_inorganic_carbon_mg_c_total
    );
}

#[test]
fn plant_and_algae_turnover_are_feed_independent() {
    let mut s = mixed_state();
    s.algae.suspended_biomass_g = 1.0;
    s.hardware.light.enabled = false;
    s.process_params.plant_max_growth_rate_fast_stem_per_day = 0.0;
    s.process_params.plant_max_growth_rate_root_rosette_per_day = 0.0;
    s.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    let mut other = s.clone();
    other.process_params.feed_n_to_c_ratio = 0.71;
    assert_eq!(
        BudgetTotals::from_state(&s),
        BudgetTotals::from_state(&other)
    );
    for step in [
        systems::plant_growth::step_daily_plants,
        systems::algae_growth::step_daily_algae,
    ] {
        let before = s.clone();
        step(&mut s);
        step(&mut other);
        closed(&before, &s);
        let loss = s.detritus.fine_detritus - before.detritus.fine_detritus;
        assert!(loss.n_mg > 0.0);
        let plant = before.plant_guilds != s.plant_guilds;
        let n_per_g = if plant { 28.0 } else { 35.0 };
        let p_per_g = if plant { 4.0 } else { 5.0 };
        close(
            loss.c_mg,
            if plant {
                plant_carbon_mg(loss.n_mg / n_per_g)
            } else {
                loss.n_mg / 0.16
            },
        );
        close(loss.p_mg, loss.n_mg / n_per_g * p_per_g);
        assert_eq!(s.detritus, other.detritus);
        assert_eq!(s.water, other.water);
    }
}

#[test]
fn mixed_grazing_feces_excretion_respiration_and_retention() {
    for shrimp in [true, false] {
        let mut s = mixed_state();
        s.process_params.shrimp_base_mortality_per_day = 0.0;
        s.process_params.shrimp_stress_mortality_scale = 0.0;
        s.process_params
            .shrimp_periphyton_grazing_g_per_shrimp_per_day = 1.0;
        s.process_params.microfauna_population_smoothing = 0.0;
        s.microfauna.population_index = 1.0;
        let before = s.clone();
        let (retained, fraction) = if shrimp {
            systems::shrimp::step_daily_shrimp(&mut s);
            (
                s.animal.total_reserve() - before.animal.total_reserve(),
                0.2,
            )
        } else {
            systems::microfauna::step_daily_microfauna(&mut s);
            (s.microfauna.reserve - before.microfauna.reserve, 0.01)
        };
        closed(&before, &s);
        let grazed = before.algae.periphyton_biomass_g - s.algae.periphyton_biomass_g;
        assert!(grazed > 0.0);
        let n = 35.0 * grazed + 120.0 * fraction;
        let c = 35.0 * grazed / 0.16 + 80.0 * fraction;
        // Default split is 50% feces, 5% excretion, 35% respiration, 10% retained.
        let feces = s.detritus.fine_detritus - before.detritus.fine_detritus.scale(1.0 - fraction);
        check_mass(feces, n * 0.5, c * 0.5);
        check_mass(retained, n * 0.1, c * 0.1);
        let p = 5.0 * grazed + 6.0 * fraction;
        close(feces.p_mg, p * 0.5);
        close(retained.p_mg, p * 0.1);
        close(
            s.water.phosphate_mg_p_total - before.water.phosphate_mg_p_total,
            p * 0.4,
        );
        close(
            s.water.ammonia_total_mg_n_total - before.water.ammonia_total_mg_n_total,
            n * 0.4,
        );
        close(
            s.water.dissolved_organic_carbon_mg_c_total
                - before.water.dissolved_organic_carbon_mg_c_total,
            c * 0.05,
        );
        close(
            s.water.dissolved_inorganic_carbon_mg_c_total
                - before.water.dissolved_inorganic_carbon_mg_c_total,
            c * 0.35,
        );
    }
}

fn breeder() -> TankState {
    let mut s = mixed_state();
    s.animal = AnimalState::default();
    s.animal.adult.count = 10;
    s.animal.set_population_condition_index(1.0);
    s.shrimp_params.base_spawn_rate = 0.0;
    s.shrimp_params.hatch_success_base = 1.0;
    s.shrimp_params.base_clutch_size = 20;
    s.process_params.shrimp_base_mortality_per_day = 0.0;
    s.process_params.shrimp_stress_mortality_scale = 0.0;
    s.process_params.shrimp_condition_smoothing = 0.0;
    s.process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    // Isolate the internal transfers from atmospheric CO2 exchange.
    s.process_params.reaeration_kla_base = 0.0;
    s.process_params.aeration_kla_boost = 0.0;
    s.hardware.filter.flow_lph = 0.0;
    s.hardware.aeration.enabled = false;
    s.process_params.respiration_dic_rate_mg_c_per_g_per_hour = 0.0;
    s.process_params.photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0;
    s.plant_guilds.clear();
    s.algae.set_periphyton_total(0.0);
    s.detritus = DetritusState::default();
    let volume = s.water_volume_l();
    s.water.temperature_c = 24.0;
    s.water.calcium_mg_total = 40.0 * volume;
    s.water.magnesium_mg_total = 10.0 * volume;
    s.water.dissolved_oxygen_mg_total = 8.0 * volume;
    systems::chemistry::resolve_carbonate_state(&mut s.water, volume);
    s.reseed_stability_tracker();
    s.environment.hour_of_day = 23;
    s
}

fn prepare_hatch(s: &mut TankState, count: u32) {
    let progress_days = f64::from(s.shrimp_params.egg_duration_days);
    s.animal.berried_females_count = count;
    s.animal.egg_progress_days = progress_days;
    s.animal.egg_cohorts = vec![EggCohort {
        count,
        progress_days,
    }];
}

#[test]
fn hatch_uses_tiny_body_composition() {
    let smallest = f64::from_bits(1);
    for (mg_per_g, available, funded_clutches) in [(1e-17, 4e-20, 4), (smallest, smallest, 5)] {
        let mut s = breeder();
        s.shrimp_params.base_clutch_size = 5;
        s.shrimp_params.body_nitrogen_mg_per_g_wet_mass = mg_per_g;
        s.shrimp_params.body_carbon_mg_per_g_wet_mass = mg_per_g;
        s.shrimp_params.body_phosphorus_mg_per_g_wet_mass = mg_per_g;
        s.animal.adult.reserve = OrganicMass {
            n_mg: available,
            c_mg: available,
            p_mg: available,
        };
        prepare_hatch(&mut s, 5);

        systems::shrimp::step_daily_shrimp(&mut s);

        let juveniles = funded_clutches * 5;
        let remaining =
            (available - f64::from(juveniles) * JUVENILE_SHRIMP_BIOMASS_G * mg_per_g).max(0.0);
        assert_eq!(s.animal.juvenile.count, juveniles);
        assert_eq!(
            s.animal.adult.reserve,
            OrganicMass {
                n_mg: remaining,
                c_mg: remaining,
                p_mg: remaining
            }
        );
    }
}

#[test]
fn w0_nondefault_shrimp_composition_conserves_n_and_c() -> Result<(), SimError> {
    let mut s = breeder();
    prepare_hatch(&mut s, 1);
    s.animal.adult.reserve = OrganicMass {
        n_mg: 60.0,
        c_mg: 193.0,
        p_mg: 3.0,
    };
    let mut engine = Engine::from_parts(s.clone(), vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(1)?;
    let born = engine.full_state();
    assert_eq!(born.animal.juvenile.count, 20);
    let recruit_mass = 20.0 * JUVENILE_SHRIMP_BIOMASS_G;
    let remaining = s.animal.adult.reserve - OrganicMass::shrimp(recruit_mass, &s.shrimp_params);
    check_mass(born.animal.adult.reserve, remaining.n_mg, remaining.c_mg);
    close(born.animal.adult.reserve.p_mg, remaining.p_mg);
    closed(&s, born);

    let mut next = born.clone();
    next.environment.hour_of_day = 23;
    next.process_params.shrimp_base_mortality_per_day = 1.0;
    let mut deaths = Engine::from_parts(next, vec![]);
    deaths.enable_budget_tracking();
    deaths.step_hours(1)?;
    let after = deaths.full_state();
    let adults = f64::from(10 - after.animal.adult.count);
    let juveniles = f64::from(20 - after.animal.juvenile.count);
    assert!(adults > 0.0 && juveniles > 0.0);
    let wet_g = adults * 0.12 + juveniles * JUVENILE_SHRIMP_BIOMASS_G;
    check_mass(
        after.detritus.fine_detritus,
        wet_g * 40.0 + adults * remaining.n_mg / 10.0,
        wet_g * 190.0 + adults * remaining.c_mg / 10.0,
    );
    closed(&s, after);
    Ok(())
}

#[test]
fn limiting_element_caps_whole_clutches_and_both_promotions() {
    for limited in ["N", "C", "P"] {
        // Enough total grams for several, enough of the limiting element for one.
        let reserve = |g: f64| OrganicMass {
            n_mg: g * if limited == "N" { 50.0 } else { 600.0 },
            c_mg: g * if limited == "C" { 200.0 } else { 800.0 },
            p_mg: g * if limited == "P" { 2.5 } else { 15.0 },
        };
        let mut s = breeder();
        prepare_hatch(&mut s, 3);
        let clutch_g = 20.0 * JUVENILE_SHRIMP_BIOMASS_G;
        s.animal.adult.reserve = reserve(clutch_g);
        let before = s.clone();
        systems::shrimp::step_daily_shrimp(&mut s);
        assert_eq!(s.animal.juvenile.count, 20);
        let excess = reserve(clutch_g) - OrganicMass::shrimp(clutch_g, &s.shrimp_params);
        check_mass(s.animal.adult.reserve, excess.n_mg, excess.c_mg);
        closed(&before, &s);

        for juvenile in [true, false] {
            let mut s = breeder();
            let (stage, growth) = if juvenile {
                (
                    &mut s.animal.juvenile,
                    tank_core::SUB_ADULT_SHRIMP_BIOMASS_G - JUVENILE_SHRIMP_BIOMASS_G,
                )
            } else {
                (&mut s.animal.sub_adult, 0.04)
            };
            stage.count = 3;
            stage.maturation_accum = 3.0;
            stage.reserve = reserve(growth);
            let before = s.clone();
            systems::shrimp::step_daily_shrimp(&mut s);
            let (source, target) = if juvenile {
                (&s.animal.juvenile, &s.animal.sub_adult)
            } else {
                (&s.animal.sub_adult, &s.animal.adult)
            };
            assert_eq!(source.count, 2);
            assert_eq!(target.count, if juvenile { 1 } else { 11 });
            let share =
                (reserve(growth) - OrganicMass::shrimp(growth, &s.shrimp_params)).scale(1.0 / 3.0);
            check_mass(target.reserve, share.n_mg, share.c_mg);
            check_mass(source.reserve, 2.0 * share.n_mg, 2.0 * share.c_mg);
            closed(&before, &s);
        }
    }
}

#[test]
fn replay_at_midnight_after_a_stage_empties() -> Result<(), SimError> {
    let mut s = mixed_state();
    s.substrate_layers[0].depth_cm = 8.0;
    s.microbe.set_decomposer_total(2.0);
    s.process_params.decomposer_vmax_per_hour = 0.0;
    s.environment.hour_of_day = 23;
    s.animal.sub_adult.molt_timer_days = 3.0;
    s.animal.sub_adult.maturation_accum = 1.0;
    s.animal.sub_adult.reserve = OrganicMass {
        n_mg: 3.0,
        c_mg: 11.0,
        p_mg: 1.0,
    };
    s.process_params.shrimp_base_mortality_per_day = 0.0;
    s.process_params.shrimp_stress_mortality_scale = 0.0;
    let mut engine = Engine::from_parts(s, vec![]);
    engine.step_hours(1)?;
    assert_eq!(engine.full_state().animal.sub_adult.count, 0);
    let save = SaveFile::from_engine(&engine).to_json_pretty()?;
    let mut loaded = SaveFile::from_json(&save)?.into_engine()?;
    assert_eq!(
        loaded.full_state().substrate_layers,
        engine.full_state().substrate_layers
    );
    assert_eq!(loaded.full_state().animal, engine.full_state().animal);
    engine.step_hours(48)?;
    loaded.step_hours(48)?;
    assert_eq!(
        SaveFile::from_engine(&engine).to_json_pretty()?,
        SaveFile::from_engine(&loaded).to_json_pretty()?
    );
    Ok(())
}

#[test]
fn reseeding_empty_stage_preserves_displaced_reserve() {
    let mut s = breeder();
    s.environment.hour_of_day = 0;
    s.animal.adult.count = 0;
    s.animal.adult.reserve = OrganicMass::from_nc(1.25, 4.5);
    s.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    let (stocked, _) = action(&s, PlayerAction::AddShrimp { count: 1 }, 4.8, 22.8, 0.24);
    check_mass(stocked.animal.adult.reserve, 0.0, 0.0);
    check_mass(stocked.detritus.fine_detritus, 1.25, 4.5);
}

#[test]
fn growing_tissue_draws_the_same_carbon_under_different_feeds() {
    let mut s = mixed_state();
    s.hardware.light.enabled = true;
    s.hardware.light.intensity_index = 1.0;
    s.hardware.light.photoperiod_hours = 12.0;
    s.algae.suspended_biomass_g = 1.0;
    s.water.nitrate_mg_n_total = 400.0;
    s.water.phosphate_mg_p_total = 80.0;
    s.refresh_habitat_registry();
    let mut other = s.clone();
    other.process_params.feed_n_to_c_ratio = 0.71;
    for (guild, step) in [
        (
            "plant",
            systems::plant_growth::step_daily_plants as fn(&mut TankState),
        ),
        ("algae", systems::algae_growth::step_daily_algae),
    ] {
        let before = s.clone();
        step(&mut s);
        step(&mut other);
        let dic_draw = before.water.dissolved_inorganic_carbon_mg_c_total
            - s.water.dissolved_inorganic_carbon_mg_c_total;
        assert!(dic_draw > 0.0);
        if guild == "plant" {
            let biomass =
                |tank: &TankState| tank.plant_guilds.iter().map(|p| p.biomass_g).sum::<f64>();
            let shed_g =
                (s.detritus.fine_detritus.n_mg - before.detritus.fine_detritus.n_mg) / 28.0;
            let growth_g = biomass(&s) - biomass(&before) + shed_g;
            close(dic_draw, growth_g * 28.0 * 18.0 * 12.011 / 14.007);
            assert!(dic_draw > growth_g * 175.0);
        }
        assert_eq!(s.water, other.water);
        assert_eq!(s.plant_guilds, other.plant_guilds);
        assert_eq!(s.algae, other.algae);
        closed(&before, &s);
    }
}

#[test]
fn migrated_colony_funds_hatch_and_promotion_under_the_guard() -> Result<(), SimError> {
    for schema in [14, 15] {
        let mut s = breeder();
        s.microbe.ammonia_oxidizer_biomass_g = 0.0;
        s.microbe.nitrite_oxidizer_biomass_g = 0.0;
        s.microbe.comammox_biomass_g = 0.0;
        s.animal.adult.reserve = OrganicMass::shrimp(1.2, &s.shrimp_params);
        s.animal.juvenile.count = 1;
        s.animal.juvenile.maturation_accum = 1.0;
        s.animal.juvenile.reserve = OrganicMass::shrimp(0.05, &s.shrimp_params);
        prepare_hatch(&mut s, 1);
        let mut json = serde_json::to_value(SaveFile::new(s, vec![])).unwrap();
        json["schema_version"] = schema.into();
        for (object_path, pool, old_pool) in [
            (
                "/state/detritus",
                "particulate_organics",
                "particulate_organics_g_total",
            ),
            ("/state/detritus", "fine_detritus", "fine_detritus_g_total"),
            ("/state/microfauna", "reserve", "reserve_g"),
            ("/state/animal/adult", "reserve", "reserve_g"),
            ("/state/animal/sub_adult", "reserve", "reserve_g"),
            ("/state/animal/juvenile", "reserve", "reserve_g"),
        ] {
            let object = json
                .pointer_mut(object_path)
                .unwrap()
                .as_object_mut()
                .unwrap();
            if schema == 14 {
                let mass: OrganicMass =
                    serde_json::from_value(object.remove(pool).unwrap()).unwrap();
                object.insert(old_pool.into(), mass.dry_mass_g().into());
            } else {
                object.get_mut(pool).unwrap()["p_mg"] = 0.0.into();
            }
        }
        let mut engine = SaveFile::from_value(json)?.into_engine()?;
        engine.enable_budget_tracking();
        let initial_p = total_phosphorus_mg(engine.full_state());
        engine.step_hours(1)?;
        let after = engine.full_state();
        assert_eq!(after.animal.juvenile.count, 20);
        assert_eq!(after.animal.sub_adult.count, 1);
        close(total_phosphorus_mg(after), initial_p);
    }
    Ok(())
}

#[test]
fn hypoxia_depresses_growth() {
    let mut initial = breeder();
    initial.animal.adult.count = 0;
    initial.animal.juvenile.count = 2;
    initial.animal.juvenile.maturation_accum = 1.0;
    initial.algae.set_periphyton_total(8.0);
    initial.detritus.fine_detritus = OrganicMass::feed(10.0, &initial.process_params);
    initial.microfauna.population_index = 0.01;
    initial.microfauna.reserve = OrganicMass::default();
    initial
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 3.0;

    let run = |step: fn(&mut TankState), oxygen_mg| {
        let mut state = initial.clone();
        state.water.dissolved_oxygen_mg_total = oxygen_mg;
        let before = state.clone();
        step(&mut state);
        closed(&before, &state);
        state
    };

    let normoxic = run(systems::shrimp::step_daily_shrimp, 200.0);
    let hypoxic = run(systems::shrimp::step_daily_shrimp, 0.01);
    assert_eq!(normoxic.animal.sub_adult.count, 1);
    assert_eq!(hypoxic.animal.sub_adult.count, 0);
    assert!(normoxic.animal.total_reserve_g() > hypoxic.animal.total_reserve_g());
    assert!(hypoxic.animal.total_reserve_g() > 0.0);
    assert!(hypoxic.detritus.fine_detritus.p_mg > normoxic.detritus.fine_detritus.p_mg);

    let normoxic = run(systems::microfauna::step_daily_microfauna, 200.0);
    let hypoxic = run(systems::microfauna::step_daily_microfauna, 0.01);
    let anoxic = run(systems::microfauna::step_daily_microfauna, 0.0);
    assert!(normoxic.microfauna.reserve_g() > hypoxic.microfauna.reserve_g());
    assert!(hypoxic.microfauna.reserve_g() > 0.0);
    assert!(normoxic.microfauna.population_index > hypoxic.microfauna.population_index);
    assert!(hypoxic.microfauna.population_index > initial.microfauna.population_index);
    assert_eq!(anoxic.microfauna.reserve, OrganicMass::default());
    assert_eq!(
        anoxic.microfauna.population_index,
        initial.microfauna.population_index
    );
    assert!(hypoxic.detritus.fine_detritus.p_mg > normoxic.detritus.fine_detritus.p_mg);
}
