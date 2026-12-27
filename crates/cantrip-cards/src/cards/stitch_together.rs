use cantrip_api::*;
use cantrip_mechanics::{effects, targets, threshold};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Threshold — Return that card from your graveyard to the battlefield
/// instead if there are seven or more cards in your graveyard" (CR 608.2c): threshold is read as the spell resolves, and the card
/// returns under the spell's controller's control (CR 110.2a). With no legal target the spell does nothing (CR 608.2b).
fn return_to_hand_or_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if threshold(g, item.controller) {
        effects::return_first_target_to_battlefield(g, item)
    } else {
        effects::return_first_target_to_hand(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_to_hand_or_battlefield),
    ..oracle::STITCH_TOGETHER
};
