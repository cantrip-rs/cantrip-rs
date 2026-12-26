use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target creature on top of its owner's library. Scry 1." The put comes first, so when the creature was yours the scry
/// looks at it (CR 608.2c); with the target gone the spell does nothing and the scry does not happen (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_first_target_on_top_of_library(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ANCHOR_TO_THE_AETHER
};
