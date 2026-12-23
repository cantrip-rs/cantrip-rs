use cantrip_api::*;
use cantrip_mechanics::history::you_gained_life_this_turn;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, if you gained life this turn, return up to one target creature card from your graveyard to your hand.")
            .condition(you_gained_life_this_turn)
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()]),
    ],
    ..oracle::COURIER_BAT
};
