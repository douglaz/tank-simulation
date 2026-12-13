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
