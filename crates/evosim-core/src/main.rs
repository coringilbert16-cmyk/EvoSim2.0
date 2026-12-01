use evosim_core::{
    configuration::{
        ConfigurationParameter, EnvironmentConfiguration, EnvironmentConfigurationMetadata,
        ParameterProvenance, ParameterStatus,
    },
    environment::{
        BoundaryCondition, EnvironmentalConditions, NeighborhoodTopology, Patch,\n            PatchCoordinate, World, WorldGeometry,
    },
    identity::{
        CatalogVersionId, ConfigurationId, ConfigurationVersionId, ModelVersionId, ParameterId,
        PatchId, ProfileId, RunId, SchemaVersion, WorldId,
    },
    quantity::{LengthMetre, PhValue, PressurePascal, TemperatureKelvin},
    SimulationConfig, SimulationState,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let geometry = WorldGeometry::new(
        1,
        1,
        LengthMetre::new(0.5e-6)?,
        LengthMetre::new(0.5e-6)?,
        LengthMetre::new(5.0e-6)?,
    )?;
    let patch = Patch::new(
        PatchId::new("patch-0-0")?,
        PatchCoordinate::new(0, 0),
        Vec::new(),
        EnvironmentalConditions::new(
            TemperatureKelvin::new(293.15)?,
            PhValue::new(7.2)?,
            Some(PressurePascal::new(101_325.0)?),
        ),
    )?;
    let world = World::new(
        WorldId::new("world:local")?,
        geometry,
        NeighborhoodTopology::EightDirectional,
        BoundaryCondition::Closed,
        vec![patch],
    )?;
    let profile_id = ProfileId::new("profile:local")?;
    let parameters = vec![ConfigurationParameter::new(
        ParameterId::new("parameter:foundation-profile-marker")?,
        ParameterStatus::Approved,
        Some(()),
        ParameterProvenance::new(
            "1",
            "local executable example",
            "explicit marker profile; not a scientific environmental default",
            profile_id.clone(),
        )?,
        true,
    )?];
    let metadata = EnvironmentConfigurationMetadata::new(
        ConfigurationId::new("environment:local")?,
        ConfigurationVersionId::new("environment:local:v1")?,
        ModelVersionId::new("model:v1")?,
        CatalogVersionId::new("catalog:v1")?,
        SchemaVersion::new(1),
        profile_id,
    )?;
    let environment = EnvironmentConfiguration::new(metadata, parameters, world);
    let config = SimulationConfig::new(RunId::new("local-run")?, 1, &environment)?;
    let mut simulation = SimulationState::initialize(config);
    simulation.step()?;
    println!(
        "EvoSim2.0 engine {} | run={} | seed={} | tick={} | patches={}",
        simulation.engine_version(),
        simulation.run_configuration().run_id(),
        simulation.run_configuration().seed(),
        simulation.tick(),
        simulation.world().patches().len()
    );
    Ok(())
}
