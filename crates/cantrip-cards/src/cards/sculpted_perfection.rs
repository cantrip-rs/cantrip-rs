use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::incubate_n::<2>,
        "When this enchantment enters, incubate 2.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Phyrexian) }>,
        statics::plus_pt::<1, 1>,
        "Phyrexians you control get +1/+1.",
    )],
    ..oracle::SCULPTED_PERFECTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
