use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::target_creature_gets::<1, 1>,
            "Whenever this creature attacks, another target creature you control gets +1/+1 until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        unearth::ability(mana("{W}"), "Unearth {W}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::YOTIAN_FRONTLINER
};
