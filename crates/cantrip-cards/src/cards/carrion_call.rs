use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_phyrexian_insects::<2>),
    ..oracle::CARRION_CALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_INSECT];
