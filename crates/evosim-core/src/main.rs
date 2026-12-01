use evosim_core::{
    configuration::EnvironmentConfiguration,
    environment::{
        BoundaryCondition, NeighborhoodTopology, Patch, PatchCoordinate, World, WorldGeometry,
    },
    identity::{
        CatalogVersionId, ConfigurationId, ConfigurationVersionId, ModelVersionId, PatchId, RunId,
        SchemaVersion, WorldId,
    },
    quantity::LengthMetre,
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
    )?;
    let world = World::new(
        WorldId::new("world:local")?,
        geometry,
        NeighborhoodTopology::EightDirectional,
        BoundaryCondition::Closed,
        vec![patch],
    )?;
    let environment = EnvironmentConfiguration::new(
        ConfigurationId::new("environment:local")?,
        ConfigurationVersionId::new("environment:local:v1")?,
        ModelVersionId::new("model:v1")?,
        CatalogVersionId::new("catalog:v1")?,
        SchemaVersion::new(1),
        (),
        world,
    )?;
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
