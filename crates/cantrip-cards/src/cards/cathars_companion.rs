use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, this creature gains indestructible until end of turn." (CR 603.2, 611.2a, 702.12b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        effects::this_gains_indestructible,
        "Whenever you cast a noncreature spell, this creature gains indestructible until end of turn.",
    )],
    ..oracle::CATHARS_COMPANION
};
