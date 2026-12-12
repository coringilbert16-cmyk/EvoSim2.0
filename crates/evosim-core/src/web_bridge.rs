//! Minimal C-ABI bridge for the browser's WebAssembly host.
//!
//! The bridge owns a real Rust SimulationState and exports only its existing
//! renderer projection. It deliberately initializes the finite M1 environment
//! without manufacturing a founder or biological process execution.

use std::cell::RefCell;

use crate::{
    configuration::ConfigurationParameter,
    environment::WorldOrigin,
    identity::{
        CatalogVersionId, ConfigurationId, ConfigurationVersionId, MaterialDefinitionId,
        ModelVersionId, ProfileId, RunId, WorldId,
    },
    material::MaterialCatalog,
    m1_catalog::build_m1_reference_material_catalog,
    m1_configuration::build_m1_reference_environment_configuration,
    renderer_projection::project_snapshot,
    SimulationConfig, SimulationState,
};

type BrowserSimulation = SimulationState<Vec<ConfigurationParameter<()>>>;

thread_local! {
    static SIMULATION: RefCell<Option<BrowserSimulation>> = const { RefCell::new(None) };
    static PROJECTION_JSON: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LAST_ERROR: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_error(message: impl Into<String>) {
    LAST_ERROR.with(|error| *error.borrow_mut() = message.into().into_bytes());
}

fn refresh_projection() -> Result<(), String> {
    let json = SIMULATION.with(|simulation| {
        let simulation = simulation.borrow();
        let state = simulation.as_ref().ok_or_else(|| "simulation is not initialized".to_owned())?;
        project_snapshot(&state.snapshot()).to_json().map_err(|error| error.to_string())
    })?;
    PROJECTION_JSON.with(|output| *output.borrow_mut() = json.into_bytes());
    Ok(())
}

fn initialize_reference_environment() -> Result<BrowserSimulation, String> {
    let catalog_version = CatalogVersionId::new("catalog:m1-reference:browser-v1")
        .map_err(|error| error.to_string())?;
    let material_catalog: MaterialCatalog = build_m1_reference_material_catalog(catalog_version)
        .map_err(|error| error.to_string())?;
    let environment = build_m1_reference_environment_configuration(
        WorldId::new("world:m1-reference:browser").map_err(|error| error.to_string())?,
        WorldOrigin::new(0.0, 0.0).map_err(|error| error.to_string())?,
        ConfigurationId::new("environment:m1-reference:browser").map_err(|error| error.to_string())?,
        ConfigurationVersionId::new("environment:m1-reference:browser:v1")
            .map_err(|error| error.to_string())?,
        ModelVersionId::new("model:m1-reference:browser:v1").map_err(|error| error.to_string())?,
        ProfileId::new("profile:m1-reference").map_err(|error| error.to_string())?,
        MaterialDefinitionId::new("material:chebi-29991-l-aspartate")
            .map_err(|error| error.to_string())?,
        1,
        MaterialDefinitionId::new("material:glucose")
            .map_err(|error| error.to_string())?,
        1,
        &material_catalog,
    ).map_err(|error| error.to_string())?;
    let config = SimulationConfig::new(
        RunId::new("run:m1-reference:browser").map_err(|error| error.to_string())?,
        1,
        &environment,
    ).map_err(|error| error.to_string())?
        .with_material_catalog(material_catalog)
        .map_err(|error| error.to_string())?;
    Ok(SimulationState::initialize(config))
}

/// Initialize the real finite M1 reference environment. Returns 0 on success.
#[no_mangle]
pub extern "C" fn evosim_initialize() -> i32 {
    match initialize_reference_environment() {
        Ok(state) => {
            SIMULATION.with(|simulation| *simulation.borrow_mut() = Some(state));
            match refresh_projection() {
                Ok(()) => {
                    set_error("");
                    0
                }
                Err(error) => {
                    set_error(error);
                    1
                }
            }
        }
        Err(error) => {
            set_error(error);
            1
        }
    }
}

/// Advance the authoritative Rust simulation clock by one tick. Returns 0 on success.
#[no_mangle]
pub extern "C" fn evosim_step() -> i32 {
    let result = SIMULATION.with(|simulation| {
        let mut simulation = simulation.borrow_mut();
        let state = simulation.as_mut().ok_or_else(|| "simulation is not initialized".to_owned())?;
        state.step().map_err(|error| error.to_string())
    });
    match result.and_then(|()| refresh_projection()) {
        Ok(()) => {
            set_error("");
            0
        }
        Err(error) => {
            set_error(error);
            1
        }
    }
}

/// Pointer to UTF-8 projection JSON; copy it before calling another bridge function.
#[no_mangle]
pub extern "C" fn evosim_projection_ptr() -> usize {
    PROJECTION_JSON.with(|output| output.borrow().as_ptr() as usize)
}

#[no_mangle]
pub extern "C" fn evosim_projection_len() -> usize {
    PROJECTION_JSON.with(|output| output.borrow().len())
}

/// Pointer to the last UTF-8 error; copy it before calling another bridge function.
#[no_mangle]
pub extern "C" fn evosim_error_ptr() -> usize {
    LAST_ERROR.with(|error| error.borrow().as_ptr() as usize)
}

#[no_mangle]
pub extern "C" fn evosim_error_len() -> usize {
    LAST_ERROR.with(|error| error.borrow().len())
}
