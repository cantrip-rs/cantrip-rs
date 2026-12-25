use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, destroy target artifact or enchantment" (CR 701.8, 603.10a): either player's artifacts and
/// enchantments are candidates, chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::destroy_first_target,
        "When this creature dies, destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::RELIQUARY_MONK
};
