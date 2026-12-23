use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::this_gets_and_gains_trample::<3, 0>,
        "Whenever this creature becomes blocked, it gets +3/+0 and gains trample until end of turn.",
    )],
    ..oracle::DWARVEN_BERSERKER
};
