use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::plus_one_counter_on_target,
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            cost("{2}{G}").and(DISCARD_THIS),
            effects::plus_one_counter_on_each_target,
            "Channel — {2}{G}, Discard this card: Put a +1/+1 counter on each of up to two target creatures you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, 2)])
        .from(ZoneKind::Hand),
    ],
    ..oracle::JUKAI_PRESERVER
};
