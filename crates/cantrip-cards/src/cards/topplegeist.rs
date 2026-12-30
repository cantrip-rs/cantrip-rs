use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{EACH_OPPONENTS_UPKEEP, THIS_ENTERS}, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, tap target creature an opponent controls" (CR 701.26a, 608.2b): nothing is tapped if the target
        // is no longer legal as the ability resolves.
        triggered(
            THIS_ENTERS,
            effects::tap_targets,
            "When this creature enters, tap target creature an opponent controls.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        // "... tap target creature that player controls." The target is a creature the upkeep's subject (that opponent) controls.
        triggered(
            EACH_OPPONENTS_UPKEEP,
            effects::tap_targets,
            "Delirium \u{2014} At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, tap target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)])
        .condition(you_have_delirium),
    ],
    ..oracle::TOPPLEGEIST
};
