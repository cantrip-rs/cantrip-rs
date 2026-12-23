use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::COVETOUS_GEIST
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target creature you don't control that was dealt damage this turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ways: &[disturb::way(cost("{4}{B}"), "Disturb {4}{B}")],
    back: Some(&BACK),
    ..oracle::COVERT_CUTPURSE
};
