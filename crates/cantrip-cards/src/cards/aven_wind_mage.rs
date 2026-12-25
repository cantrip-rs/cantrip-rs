use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::this_gets::<1, 1>,
        "Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.",
    )],
    ..oracle::AVEN_WIND_MAGE
};
