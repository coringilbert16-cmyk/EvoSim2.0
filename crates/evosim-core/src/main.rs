use evosim_core::{SimulationConfig, SimulationState};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut simulation = SimulationState::initialize(SimulationConfig::new(1, "local-run"));
    simulation.step()?;
    println!(
        "EvoSim2.0 engine {} | run={} | seed={} | tick={}",
        simulation.engine_version, simulation.run_id, simulation.seed, simulation.tick
    );
    Ok(())
}
