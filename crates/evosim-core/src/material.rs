//! Versioned material definitions and identity-preserving inventory entries.
//!
//! This layer deliberately does not classify or prescribe the ten internal
//! resource types. A material definition identifies a modeled substance;
//! whether and how it is usable is specified by other approved contracts.

use crate::{identity::MaterialDefinitionId, quantity::MaterialQuantity};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialDefinitionError {
    EmptyDisplayName,
    ZeroVersion,
}

impl fmt::Display for MaterialDefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDisplayName => f.write_str("material display name must not be empty"),
            Self::ZeroVersion => {
                f.write_str("material definition version must be greater than zero")
            }
        }
    }
}

impl std::error::Error for MaterialDefinitionError {}

/// Immutable catalog definition. A changed definition receives a new version;
/// historical runs retain their original ID/version reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialDefinition {
    id: MaterialDefinitionId,
    version: u32,
    display_name: String,
}

impl MaterialDefinition {
    pub fn new(
        id: MaterialDefinitionId,
        version: u32,
        display_name: impl Into<String>,
    ) -> Result<Self, MaterialDefinitionError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyDisplayName);
        }
        if version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        Ok(Self {
            id,
            version,
            display_name,
        })
    }

    pub fn id(&self) -> &MaterialDefinitionId {
        &self.id
    }

    pub const fn version(&self) -> u32 {
        self.version
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }
}

/// Quantity of one specific material definition at a particular owner/location.
/// This record does not itself mutate an inventory or transfer matter. Its
/// material ID/version pair is a catalog reference; resolving that reference
/// requires the catalog owner and is deliberately not guessed here.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialInventoryEntry {
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
}

impl MaterialInventoryEntry {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
    ) -> Result<Self, MaterialDefinitionError> {
        if material_version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        Ok(Self {
            material_id,
            material_version,
            quantity,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }

    pub const fn quantity(&self) -> MaterialQuantity {
        self.quantity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};

    #[test]
    fn material_definition_requires_identity_version_and_name() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "Glucose").unwrap();
        assert_eq!(definition.id(), &id);
        assert_eq!(definition.version(), 1);
        assert_eq!(definition.display_name(), "Glucose");
    }

    #[test]
    fn definition_rejects_missing_name_or_zero_version() {
        let id = MaterialDefinitionId::new("material:x").unwrap();
        assert_eq!(
            MaterialDefinition::new(id.clone(), 1, "  ").unwrap_err(),
            MaterialDefinitionError::EmptyDisplayName
        );
        assert_eq!(
            MaterialDefinition::new(id, 0, "X").unwrap_err(),
            MaterialDefinitionError::ZeroVersion
        );
    }

    #[test]
    fn inventory_entry_retains_material_version_and_quantity_basis() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let entry = MaterialInventoryEntry::new(id.clone(), 3, quantity).unwrap();
        assert_eq!(entry.material_id(), &id);
        assert_eq!(entry.material_version(), 3);
        assert_eq!(entry.quantity(), quantity);
    }

    #[test]
    fn inventory_entries_preserve_material_definition_versions_independently() {
        let id = MaterialDefinitionId::new("material:water").unwrap();
        let older = MaterialInventoryEntry::new(
            id.clone(),
            1,
            MaterialQuantity::Count(4),
        )
        .unwrap();
        let newer = MaterialInventoryEntry::new(
            id,
            2,
            MaterialQuantity::Count(7),
        )
        .unwrap();

        assert_eq!(older.material_id(), newer.material_id());
        assert_eq!(older.material_version(), 1);
        assert_eq!(newer.material_version(), 2);
        assert_eq!(older.quantity(), MaterialQuantity::Count(4));
        assert_eq!(newer.quantity(), MaterialQuantity::Count(7));
    }

    #[test]
    fn inventory_entry_rejects_zero_definition_version() {
        let id = MaterialDefinitionId::new("material:x").unwrap();
        let quantity = MaterialQuantity::Count(0);
        assert_eq!(
            MaterialInventoryEntry::new(id, 0, quantity).unwrap_err(),
            MaterialDefinitionError::ZeroVersion
        );
    }
}
