use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    abilities: &[triggered(THIS_ENTERS, effects::plus_one_counters_on_target::<1>, "When this creature enters, if it was kicked, put a +1/+1 counter on target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .condition(kicker::was_kicked)],
    ..oracle::JUNIPER_ORDER_ROOTWEAVER
};
