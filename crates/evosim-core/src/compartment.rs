//! Architecture-neutral organism compartment topology.
//!
//! A compartment is an explicitly identified internal region. Nested regions
//! are separated by an explicitly referenced structure; this permits a simple
//! prokaryotic cytosol now and nested organelle-like compartments later without
//! making either architecture a kernel invariant. This module records topology
//! only: it does not create material inventories, transport permissions, or
//! energetic effects.

use std::collections::HashSet;

use crate::{identity::{CompartmentId, StructureId}, organism::OrganismStructureContents};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompartmentState {
    id: CompartmentId,
    label: String,
    parent: Option<CompartmentId>,
    boundary_structure: Option<StructureId>,
}

impl CompartmentState {
    pub fn new(
        id: CompartmentId,
        label: impl Into<String>,
        parent: Option<CompartmentId>,
        boundary_structure: Option<StructureId>,
    ) -> Result<Self, CompartmentTopologyError> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(CompartmentTopologyError::EmptyLabel);
        }
        if parent.is_some() && boundary_structure.is_none() {
            return Err(CompartmentTopologyError::NestedCompartmentMissingBoundary);
        }
        Ok(Self { id, label, parent, boundary_structure })
    }

    pub fn id(&self) -> &CompartmentId { &self.id }
    pub fn label(&self) -> &str { &self.label }
    pub fn parent(&self) -> Option<&CompartmentId> { self.parent.as_ref() }
    pub fn boundary_structure(&self) -> Option<&StructureId> { self.boundary_structure.as_ref() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompartmentTopologyError {
    EmptyPresentTopology,
    EmptyLabel,
    DuplicateCompartmentId,
    NestedCompartmentMissingBoundary,
    ParentNotFound,
    SelfParent,
    ParentCycle,
    BoundaryStructureNotFound,
    StructureStateUnresolved,
}

impl std::fmt::Display for CompartmentTopologyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentTopology => f.write_str("a present compartment topology must contain at least one compartment"),
            Self::EmptyLabel => f.write_str("compartment label must not be blank"),
            Self::DuplicateCompartmentId => f.write_str("compartment topology contains a duplicate compartment ID"),
            Self::NestedCompartmentMissingBoundary => f.write_str("a nested compartment requires an explicit boundary structure"),
            Self::ParentNotFound => f.write_str("compartment parent is absent from the same topology"),
            Self::SelfParent => f.write_str("a compartment cannot be its own parent"),
            Self::ParentCycle => f.write_str("compartment parent relationships must be acyclic"),
            Self::BoundaryStructureNotFound => f.write_str("compartment boundary does not resolve to an organism structure"),
            Self::StructureStateUnresolved => f.write_str("compartment boundaries cannot be validated while organism structures are unresolved"),
        }
    }
}

impl std::error::Error for CompartmentTopologyError {}

/// Explicit topology for one organism. Parent-child relationships form a forest
/// so the model does not impose a single universal internal root or organelle set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompartmentTopology {
    compartments: Vec<CompartmentState>,
}

impl CompartmentTopology {
    pub fn new(
        compartments: Vec<CompartmentState>,
        structures: &OrganismStructureContents,
    ) -> Result<Self, CompartmentTopologyError> {
        if compartments.is_empty() {
            return Err(CompartmentTopologyError::EmptyPresentTopology);
        }
        let structure_ids: HashSet<StructureId> = match structures {
            OrganismStructureContents::Present(items) => items.iter().map(|item| item.id().clone()).collect(),
            OrganismStructureContents::Unresolved => return Err(CompartmentTopologyError::StructureStateUnresolved),
        };
        let mut ids = HashSet::new();
        for compartment in &compartments {
            if !ids.insert(compartment.id().clone()) {
                return Err(CompartmentTopologyError::DuplicateCompartmentId);
            }
            if let Some(parent) = compartment.parent() {
                if parent == compartment.id() {
                    return Err(CompartmentTopologyError::SelfParent);
                }
                if !compartments.iter().any(|candidate| candidate.id() == parent) {
                    return Err(CompartmentTopologyError::ParentNotFound);
                }
            }
            if let Some(boundary) = compartment.boundary_structure() {
                if !structure_ids.contains(boundary) {
                    return Err(CompartmentTopologyError::BoundaryStructureNotFound);
                }
            }
        }
        for start in &compartments {
            let mut visited = HashSet::new();
            let mut cursor = Some(start.id());
            while let Some(current) = cursor {
                if !visited.insert(current.clone()) {
                    return Err(CompartmentTopologyError::ParentCycle);
                }
                cursor = compartments.iter().find(|candidate| candidate.id() == current)
                    .and_then(CompartmentState::parent);
            }
        }
        Ok(Self { compartments })
    }

    pub fn compartments(&self) -> &[CompartmentState] { &self.compartments }
    pub fn get(&self, id: &CompartmentId) -> Option<&CompartmentState> {
        self.compartments.iter().find(|compartment| compartment.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::{OrganismStructureContents, StructureComposition, StructureKind, StructureState, StructuralFunction, StructuralIntegrity};

    fn structures() -> OrganismStructureContents {
        OrganismStructureContents::Present(vec![
            StructureState::new(StructureId::new("structure:plasma").unwrap(), StructureKind::CytoplasmicMembrane, 1, StructureComposition::Unresolved, StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
            StructureState::new(StructureId::new("structure:organelle").unwrap(), StructureKind::Accessory, 1, StructureComposition::Unresolved, StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ])
    }

    #[test]
    fn root_compartment_can_be_bounded_by_the_cell_membrane() {
        let cytosol = CompartmentState::new(
            CompartmentId::new("compartment:cytosol").unwrap(),
            "cytosol",
            None,
            Some(StructureId::new("structure:plasma").unwrap()),
        ).unwrap();
        let topology = CompartmentTopology::new(vec![cytosol], &structures()).unwrap();
        assert_eq!(topology.compartments()[0].boundary_structure().unwrap().as_str(), "structure:plasma");
    }

    #[test]
    fn nested_compartments_resolve_explicit_boundaries_without_fixing_an_organelle_set() {
        let cytosol = CompartmentState::new(CompartmentId::new("compartment:cytosol").unwrap(), "cytosol", None, None).unwrap();
        let organelle = CompartmentState::new(CompartmentId::new("compartment:organelle").unwrap(), "organelle lumen", Some(cytosol.id().clone()), Some(StructureId::new("structure:organelle").unwrap())).unwrap();
        let topology = CompartmentTopology::new(vec![cytosol, organelle], &structures()).unwrap();
        assert_eq!(topology.compartments().len(), 2);
        assert_eq!(topology.get(&CompartmentId::new("compartment:organelle").unwrap()).unwrap().parent().unwrap().as_str(), "compartment:cytosol");
    }

    #[test]
    fn nested_compartment_requires_an_explicit_boundary() {
        assert_eq!(CompartmentState::new(CompartmentId::new("compartment:nested").unwrap(), "nested", Some(CompartmentId::new("compartment:root").unwrap()), None), Err(CompartmentTopologyError::NestedCompartmentMissingBoundary));
    }

    #[test]
    fn topology_rejects_unknown_boundary_and_parent_cycles() {
        let root = CompartmentState::new(CompartmentId::new("compartment:a").unwrap(), "a", Some(CompartmentId::new("compartment:b").unwrap()), Some(StructureId::new("structure:plasma").unwrap())).unwrap();
        let child = CompartmentState::new(CompartmentId::new("compartment:b").unwrap(), "b", Some(CompartmentId::new("compartment:a").unwrap()), Some(StructureId::new("structure:organelle").unwrap())).unwrap();
        assert_eq!(CompartmentTopology::new(vec![root, child], &structures()), Err(CompartmentTopologyError::ParentCycle));
    }

    #[test]
    fn topology_rejects_missing_boundary_structure() {
        let root = CompartmentState::new(CompartmentId::new("compartment:root").unwrap(), "root", None, None).unwrap();
        let child = CompartmentState::new(CompartmentId::new("compartment:child").unwrap(), "child", Some(root.id().clone()), Some(StructureId::new("structure:missing").unwrap())).unwrap();
        assert_eq!(CompartmentTopology::new(vec![root, child], &structures()), Err(CompartmentTopologyError::BoundaryStructureNotFound));
    }
}
