use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::discard_then_draw(g, item, 1), "When this creature enters, discard a card, then draw a card."),
        triggered(cantrip_mechanics::triggers::THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN, effects::untap_targets_and_add_a_combat_phase, "Delirium \u{2014} Whenever this creature attacks for the first time each turn, if there are four or more card types among cards in your graveyard, untap target creature. After this phase, there is an additional combat phase.")
            .targets(&[targets::CREATURE])
            .condition(you_have_delirium),
    ],
    ..oracle::FEAR_OF_MISSING_OUT
};
