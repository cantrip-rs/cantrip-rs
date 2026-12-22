use cantrip_api::*;
use cantrip_mechanics::{effects, prowl, targets, triggers};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec =
    targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to return to its owner's hand");

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{3}{U}"), "Prowl {3}{U}")],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_each_target_to_hand,
            "When this creature enters, for each opponent, return up to one target nonland permanent that player controls to its owner's hand.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
    ],
    ..oracle::ENIGMA_THIEF
};
