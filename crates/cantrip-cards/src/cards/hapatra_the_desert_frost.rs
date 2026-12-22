use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec =
    targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to tap and put a stun counter on");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::tap_and_stun_each_target,
            "When Hapatra enters, for each opponent, tap up to one target creature that player controls. Put a stun counter on each of those creatures.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        ability(cost("{2}{U}"), effects::untap_targets, "{2}{U}: Untap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::HAPATRA_THE_DESERT_FROST
};
