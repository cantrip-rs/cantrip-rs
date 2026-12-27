use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::incubate_n::<4>,
        "When this enchantment enters, incubate 4.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Phyrexian) }>,
        statics::have_vigilance,
        "Phyrexians you control have vigilance.",
    )],
    ..oracle::PHYREXIAN_AWAKENING
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
