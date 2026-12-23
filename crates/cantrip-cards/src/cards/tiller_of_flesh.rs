use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_A_PERMANENT,
        tokens::incubate_n::<2>,
        "Whenever you cast a spell that targets one or more permanents, incubate 2.",
    )],
    ..oracle::TILLER_OF_FLESH
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
