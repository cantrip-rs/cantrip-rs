use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_YOU_CONTROL_ENTERS, effects::scry_one, "Whenever a creature you control enters, scry 1."),
        triggered(triggers::YOU_CAST_A_SPELL_THAT_TARGETS_A_CREATURE_YOU_CONTROL, effects::draw_a_card, "Whenever you cast a spell that targets a creature you control, draw a card."),
    ],
    ..oracle::SEASON_OF_GROWTH
};
