use tank_core::*;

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
fn tissue_carbon_preserves_projection_bits() {
    for i in 1..1000 {
        let g = f64::from(i) / 997.0;
        assert_eq!(plant_carbon_mg(g).to_bits(), ((g * 28.0) / 0.16).to_bits());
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
    assert_eq!(mass.p_mg, 0.0);
}

#[test]
fn w0_legacy_save_migrates() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(1415));
    state.process_params.feed_n_to_c_ratio = 0.37;
    state.detritus.dissolved_feed_residue_g_total = 0.678;
    let actions = vec![PlayerAction::Feed { grams: 0.2 }];
    let mut json = serde_json::to_value(SaveFile::new(state, actions.clone())).unwrap();
    json["schema_version"] = 14.into();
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
    assert_eq!(save.schema_version, 15);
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
    state.detritus.particulate_organics = OrganicMass::from_nc(20.0, 480.0);
    state.detritus.fine_detritus = OrganicMass::from_nc(120.0, 80.0);
    state.microfauna.reserve = OrganicMass::from_nc(1.0, 3.0);
    state.animal.adult.count = 10;
    state.animal.adult.reserve = OrganicMass::from_nc(14.0, 6.0);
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
