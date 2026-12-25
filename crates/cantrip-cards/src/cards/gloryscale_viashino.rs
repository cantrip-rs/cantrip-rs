use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::MULTICOLORED_SPELL_YOU_CAST,
        effects::this_gets::<3, 3>,
        "Whenever you cast a multicolored spell, this creature gets +3/+3 until end of turn.",
    )],
    ..oracle::GLORYSCALE_VIASHINO
};
