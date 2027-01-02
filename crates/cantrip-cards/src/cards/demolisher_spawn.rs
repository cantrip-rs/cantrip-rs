use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, other attacking
        // creatures get +4/+4 until end of turn." (CR 611.2c): only the creatures attacking as it resolves, not this one.
        triggered(
            triggers::THIS_ATTACKS,
            effects::other_attacking_creatures_get_until_end_of_turn::<4, 4>,
            "Delirium \u{2014} Whenever this creature attacks, if there are four or more card types among cards in your graveyard, other attacking creatures get +4/+4 until end of turn.",
        )
        .condition(you_have_delirium),
    ],
    ..oracle::DEMOLISHER_SPAWN
};
