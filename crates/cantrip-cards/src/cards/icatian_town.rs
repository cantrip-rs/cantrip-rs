use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_white_citizens::<4>),
    ..oracle::ICATIAN_TOWN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN_1_1_WHITE];
