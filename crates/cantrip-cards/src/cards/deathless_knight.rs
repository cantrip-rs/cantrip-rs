use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When you gain life for the first time each turn, return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN,
            effects::return_this_to_hand,
            "When you gain life for the first time each turn, return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::DEATHLESS_KNIGHT
};
