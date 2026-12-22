use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. The Ring tempts you." (CR 400.3, 701.54): the card returns to
/// your hand, then the Ring tempts you. An illegal target means the spell does not resolve and the Ring does not tempt you (CR 608.2b).
fn return_creature_card_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_creature_card_then_the_ring_tempts_you),
    ..oracle::SAMS_DESPERATE_RESCUE
};
