use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::untap_targets, "+2: Untap up to one target artifact or creature.")
            .targets(&[targets::ARTIFACT_OR_CREATURE.optional()]),
        ability(loyalty(-3), effects::gain_life_then_draw::<2, 2>, "\u{2212}3: You gain 2 life and draw two cards."),
        ability(loyalty(-9), effects::take_an_extra_turn, "\u{2212}9: Take an extra turn after this one."),
    ],
    ..oracle::TEFERI_TIMEBENDER
};
