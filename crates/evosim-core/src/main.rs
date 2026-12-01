use evosim_core::{identity::RunId, SimulationConfig, SimulationState};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let run_id = RunId::new("local-run")?;
    let mut simulation = SimulationState::initialize(SimulationConfig::new(1, run_id));
    simulation.step()?;
    println!(
        "EvoSim2.0 engine {} | run={} | seed={} | tick={}",
        simulation.engine_version, simulation.run_id, simulation.seed, simulation.tick
    );
    Ok(())
}
