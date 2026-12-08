//! Profile-scoped Glm precursor reaction definitions.
//! Structural pathway definitions only; kinetics, acquisition, enzyme activation,
//! Mg2+ occupancy and transaction execution remain explicit open gates.
use crate::{
 identity::{MaterialDefinitionId,ProfileId,TransformationDefinitionId},
 organism::MaterialDefinitionReference,
 profile::{ProfileCatalogError,ProfileDefinition,TransformationDependency,TransformationRequirement},
 quantity::MaterialQuantityBasis,
 transformation::{TransformationAccountingLocation,TransformationAccountingRule,TransformationAtpSpecification,TransformationDefinition,TransformationFunctionalCategory,TransformationInputDisposition,TransformationInputPort,TransformationKineticSpecification,TransformationOutputKind,TransformationOutputPort},
};
const CYTOSOL:TransformationAccountingLocation=TransformationAccountingLocation::OrganismCytosolicSolutes;
fn mat(id:&str)->MaterialDefinitionReference{MaterialDefinitionReference::new(MaterialDefinitionId::new(id).expect("static ID"),1).expect("static material ref")}
fn input(id:&str,m:&str)->TransformationInputPort{TransformationInputPort::new(id,CYTOSOL,mat(m),MaterialQuantityBasis::AmountOfSubstance,true,TransformationInputDisposition::Consumed).expect("static input")}
fn output(id:&str,m:&str,k:TransformationOutputKind)->TransformationOutputPort{TransformationOutputPort::new(id,CYTOSOL,mat(m),MaterialQuantityBasis::AmountOfSubstance,true,k).expect("static output")}
fn def(p:&ProfileId,id:&str,purpose:&str,ins:Vec<TransformationInputPort>,outs:Vec<TransformationOutputPort>)->TransformationDefinition{
 TransformationDefinition::new(TransformationDefinitionId::new(id).expect("static transformation ID"),1,p.clone(),TransformationFunctionalCategory::Synthesis,purpose,ins,outs,Vec::new(),TransformationKineticSpecification::EvidenceBoundExtent,TransformationAccountingRule::ConstituentBalancedConversion,TransformationAtpSpecification::Neutral).expect("static Glm definition")
}
/// Four net reactions using the exact ChEBI/Rhea ionic participants in the PG identity register.
pub fn glm_udp_glcnac_transformations(p:&ProfileId)->Vec<TransformationDefinition>{
 let f6p="material:chebi-61527-d-fructose-6-phosphate"; let gln="material:chebi-58359-l-glutamine";
 let g6p="material:chebi-58725-d-glucosamine-6-phosphate"; let glu="material:chebi-29985-l-glutamate";
 let g1p="material:chebi-58516-alpha-d-glucosamine-1-phosphate"; let ac="material:chebi-57288-acetyl-coa";
 let nag1p="material:chebi-57776-n-acetyl-alpha-d-glucosamine-1-phosphate"; let coa="material:chebi-57287-coa";
 let h="material:chebi-15378-proton"; let utp="material:chebi-46398-utp";
 let udp="material:chebi-57705-udp-n-acetyl-alpha-d-glucosamine"; let pp="material:chebi-33019-diphosphate";
 vec![
 def(p,"mvs.pg.glms_udp_glcnac_precursor","GlmS: fructose-6-phosphate + glutamine -> glucosamine-6-phosphate + glutamate (Rhea 13238).",vec![input("fructose-6-phosphate",f6p),input("glutamine",gln)],vec![output("glucosamine-6-phosphate",g6p,TransformationOutputKind::Intermediate),output("glutamate",glu,TransformationOutputKind::Coproduct)]),
 def(p,"mvs.pg.glmm_glucosamine_phosphate_mutase","GlmM net pathway direction: glucosamine-6-phosphate -> alpha-D-glucosamine-1-phosphate (reverse of Rhea 23424).",vec![input("glucosamine-6-phosphate",g6p)],vec![output("glucosamine-1-phosphate",g1p,TransformationOutputKind::Intermediate)]),
 def(p,"mvs.pg.glmu_acetyltransferase","GlmU acetyltransferase: glucosamine-1-phosphate + acetyl-CoA -> N-acetyl-glucosamine-1-phosphate + CoA + H+ (Rhea 13725).",vec![input("glucosamine-1-phosphate",g1p),input("acetyl-coa",ac)],vec![output("n-acetyl-glucosamine-1-phosphate",nag1p,TransformationOutputKind::Intermediate),output("coa",coa,TransformationOutputKind::Coproduct),output("proton",h,TransformationOutputKind::Coproduct)]),
 def(p,"mvs.pg.glmu_uridyltransferase","GlmU uridyltransferase: N-acetyl-glucosamine-1-phosphate + UTP + H+ -> UDP-GlcNAc + diphosphate (Rhea 13509).",vec![input("n-acetyl-glucosamine-1-phosphate",nag1p),input("utp",utp),input("proton",h)],vec![output("udp-glcnac",udp,TransformationOutputKind::Product),output("diphosphate",pp,TransformationOutputKind::Coproduct)])
 ]
}
/// Add exact required definitions and all three intermediate handoffs to a profile version.
pub fn with_glm_udp_glcnac_pathway(profile:ProfileDefinition)->Result<ProfileDefinition,ProfileCatalogError>{
 let p=profile.id().clone(); let ds=glm_udp_glcnac_transformations(&p);
 let req=ds.iter().map(|d|TransformationRequirement::new(d.id().clone(),d.version()).expect("v1")).collect();
 let dep=|a:usize,o:&str,b:usize,i:&str|TransformationDependency::new(ds[a].id().clone(),ds[a].version(),o,ds[b].id().clone(),ds[b].version(),i).expect("static dependency");
 let deps=vec![dep(0,"glucosamine-6-phosphate",1,"glucosamine-6-phosphate"),dep(1,"glucosamine-1-phosphate",2,"glucosamine-1-phosphate"),dep(2,"n-acetyl-glucosamine-1-phosphate",3,"n-acetyl-glucosamine-1-phosphate")];
 profile.with_transformations(ds)?.with_required_transformations(req)?.with_required_transformation_dependencies(deps)
}
#[cfg(test)] mod tests{
 use super::*; use crate::{identity::CatalogVersionId,profile::ProfileCatalog};
 #[test] fn glm_definitions_include_every_reactant_and_coproduct(){let p=ProfileId::new("profile:glm-test").unwrap();let ds=glm_udp_glcnac_transformations(&p);assert_eq!(ds.len(),4);assert_eq!(ds.iter().map(|d|d.inputs().len()).sum::<usize>(),8);assert_eq!(ds.iter().map(|d|d.outputs().len()).sum::<usize>(),8);assert!(ds.iter().all(|d|d.accounting()==TransformationAccountingRule::ConstituentBalancedConversion&&d.atp()==TransformationAtpSpecification::Neutral));}
 #[test] fn profile_pins_all_four_steps_and_three_handoffs(){let p=ProfileId::new("profile:glm-test").unwrap();let p=with_glm_udp_glcnac_pathway(ProfileDefinition::new(p,1,Vec::new()).unwrap()).unwrap();assert_eq!(p.required_transformations().len(),4);assert_eq!(p.required_transformation_dependencies().len(),3);let c=ProfileCatalog::new(CatalogVersionId::new("catalog:glm-test").unwrap(),vec![p]).unwrap();assert_eq!(c.profiles()[0].transformations().len(),4);}
}