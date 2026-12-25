use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_gains_first_delayed_ability_until_end_of_turn),
    // The granted ability (the card's delayed ability 0).
    delayed: &[ability(TAP, effects::return_first_target_to_hand, "{T}: Return target nonland permanent to its owner's hand.")
        .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::BANISHING_KNACK
};
