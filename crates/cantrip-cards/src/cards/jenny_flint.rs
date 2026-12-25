use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets, training, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Madame Vastra",
            "Partner with Madame Vastra"
        ),
        training::TRIGGER,
        triggered(
            triggers::YOU_SACRIFICE_A_CLUE_OR_FOOD,
            effects::plus_one_counter_on_target,
            "Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::JENNY_FLINT
};
