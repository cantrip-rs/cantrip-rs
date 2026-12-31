use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. ~ deals damage equal to that card's power to target
/// creature." (CR 608.2b, 208.1): `return_first_target_to_hand_then_its_power_damages_second_target`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD, targets::CREATURE], effects::return_first_target_to_hand_then_its_power_damages_second_target),
    ..oracle::LIE_IN_WAIT
};
