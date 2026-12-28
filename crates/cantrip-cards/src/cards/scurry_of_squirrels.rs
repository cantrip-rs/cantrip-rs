use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Myriad, myriad" (CR 702.116b): two instances, each of which triggers on its own.
    abilities: &[
        myriad::TRIGGER,
        myriad::TRIGGER,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::plus_one_counter_on_target,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::SCURRY_OF_SQUIRRELS
};
