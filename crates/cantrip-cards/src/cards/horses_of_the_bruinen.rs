use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Return up to two target creatures to their owners' hands. Scry 1. The Ring tempts you." (CR 608.2b-c, 701.22, 701.54a): the
/// targets still legal return together, then the scry, then the Ring tempts its controller. If every chosen target is gone the
/// spell does not resolve, so the Ring does not tempt (701.54 ruling on targeted Ring effects).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    effects::scry(g, item, 1)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effect),
    ..oracle::HORSES_OF_THE_BRUINEN
};
