use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_ALONE,
        effects::this_gets::<2, 0>,
        "Whenever this creature attacks alone, it gets +2/+0 until end of turn.",
    )],
    ..oracle::ROGUE_KAVU
};
