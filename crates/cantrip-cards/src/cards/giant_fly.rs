use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_ANOTHER_PERMANENT,
        effects::this_gets::<1, 0>,
        "Whenever you sacrifice another permanent, this creature gets +1/+0 until end of turn.",
    )],
    ..oracle::GIANT_FLY
};
