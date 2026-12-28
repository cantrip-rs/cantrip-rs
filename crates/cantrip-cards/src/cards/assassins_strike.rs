use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Its controller discards a card" (CR 701.9a, 608.2c): the creature's controller as it was when the spell
/// resolved chooses and discards a card.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_then_its_controller_discards_a_card),
    ..oracle::ASSASSINS_STRIKE
};
