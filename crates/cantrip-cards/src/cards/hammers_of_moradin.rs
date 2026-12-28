use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            triggers::THIS_ATTACKS,
            effects::tap_targets,
            "Whenever this creature attacks, for each opponent, tap up to one target creature that player controls.",
        )
        .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to tap")]),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::HAMMERS_OF_MORADIN
};
