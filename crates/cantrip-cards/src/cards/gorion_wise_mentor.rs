use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        triggered(
        triggers::ADVENTURE_SPELL_YOU_CAST,
        copy::may_copy_the_cast_spell,
        "Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy.",
    ),
    ],
    ..oracle::GORION_WISE_MENTOR
};
