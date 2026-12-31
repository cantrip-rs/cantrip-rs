use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Morgue Burst deals damage to any target equal to the power of
/// the card returned this way." (CR 608.2b, 208.1): `return_first_target_to_hand_then_its_power_damages_second_target`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD, targets::ANY], effects::return_first_target_to_hand_then_its_power_damages_second_target),
    ..oracle::MORGUE_BURST
};
