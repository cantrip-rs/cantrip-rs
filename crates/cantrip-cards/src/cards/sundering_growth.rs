use cantrip_api::*;
use cantrip_mechanics::{effects, populate, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment, then populate" (CR 701.36a): the populate is one instruction after the destroy, on
/// the same resolution; a spell whose target is gone by then does nothing at all (CR 608.2b).
fn destroy_it_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_it_then_populate),
    ..oracle::SUNDERING_GROWTH
};
