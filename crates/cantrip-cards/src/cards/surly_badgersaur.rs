use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD_A_CREATURE_CARD,
            effects::plus_one_counter_on_this,
            "Whenever you discard a creature card, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::YOU_DISCARD_A_LAND_CARD,
            tokens::create_a_treasure,
            "Whenever you discard a land card, create a Treasure token.",
        ),
        triggered(
            triggers::YOU_DISCARD_A_NONCREATURE_NONLAND_CARD,
            fight::this_fights_first_target,
            "Whenever you discard a noncreature, nonland card, this creature fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
    ],
    ..oracle::SURLY_BADGERSAUR
};
