use evosim_core::{
    configuration::{
        ConfigurationError, MaterialQuantityParameterRange, ParameterEvidence,
        ParameterProvenance, RunParameterSet,
    },
    identity::{ParameterId, ProfileId},
    quantity::{
        AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval, MassKg,
    },
};

fn range(id: &str, profile: &str) -> MaterialQuantityParameterRange {
    let profile = ProfileId::new(profile).unwrap();
    let interval = MaterialQuantityInterval::new(
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
    )
    .unwrap();
    MaterialQuantityParameterRange::new(
        ParameterId::new(id).unwrap(),
        interval,
        ParameterProvenance::new(
            "mol",
            "integration-test fixture",
            "exercise the material parameter-range contract",
            profile,
        )
        .unwrap(),
        ParameterEvidence::ModelDerived {
            derivation: "synthetic test fixture".into(),
            assumptions: "no biological parameter is inferred".into(),
        },
        true,
    )
    .unwrap()
}

#[test]
fn material_range_set_rejects_duplicate_parameter_ids() {
    let first = range("parameter:duplicate", "profile:test");
    let second = range("parameter:duplicate", "profile:test");

    assert_eq!(
        vec![first, second].profile_id(),
        Err(ConfigurationError::DuplicateParameterId(
            ParameterId::new("parameter:duplicate").unwrap()
        ))
    );
}

#[test]
fn material_range_set_rejects_mixed_profile_scopes() {
    let first = range("parameter:first", "profile:first");
    let second = range("parameter:second", "profile:second");

    assert_eq!(
        vec![first, second].profile_id(),
        Err(ConfigurationError::ProfileScopeMismatch)
    );
}

#[test]
fn material_range_set_rejects_empty_sets() {
    let empty: Vec<MaterialQuantityParameterRange> = Vec::new();

    assert_eq!(
        empty.profile_id(),
        Err(ConfigurationError::EmptyParameterSet)
    );
    assert_eq!(
        empty.validate_for_run(),
        Err(ConfigurationError::EmptyParameterSet)
    );
}

#[test]
fn material_range_membership_rejects_a_different_quantity_basis() {
    let parameter = range("parameter:amount", "profile:test");

    assert!(matches!(
        parameter.contains(MaterialQuantity::Mass(MassKg::new(2.0).unwrap())),
        Err(ConfigurationError::UnitValueMismatch { .. })
    ));
}

#[test]
fn material_range_set_validates_each_member_evidence_record() {
    let valid = range("parameter:valid", "profile:test");
    assert!(vec![valid].validate_for_run().is_ok());
}
