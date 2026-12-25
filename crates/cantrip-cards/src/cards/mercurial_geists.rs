use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::this_gets::<3, 0>,
        "Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.",
    )],
    ..oracle::MERCURIAL_GEISTS
};
