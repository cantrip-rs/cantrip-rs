use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on target creature. That creature gains flying
    // until end of turn." (CR 603.6a, 122.1, 611.2a): the counter and the flying go to the same target, which is still a creature.
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Flying]).0 }>,
        "Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on target creature. That creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::EUTROPIA_THE_TWICE_FAVORED
};
