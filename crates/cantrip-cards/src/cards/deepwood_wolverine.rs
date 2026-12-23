use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::pump_self::<2, 0>,
        "Whenever this creature becomes blocked, it gets +2/+0 until end of turn.",
    )],
    ..oracle::DEEPWOOD_WOLVERINE
};
