use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_and_keep_tapped,
        "Confounding Clouds \u{2014} When this creature enters, for each opponent, tap up to one target creature that player controls. Each of those creatures doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to tap")])],
    ..oracle::JUVENILE_MIST_DRAGON
};
