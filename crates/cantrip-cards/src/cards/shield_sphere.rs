use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_BLOCKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BLOCKS,
        effects::counters_on_self::<{ CounterKind::Plus0Minus1 as usize }, 1>,
        "Whenever this creature blocks, put a -0/-1 counter on it.",
    )],
    ..oracle::SHIELD_SPHERE
};
