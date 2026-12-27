use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_colorless_spirit),
    splice: Some(Splice::onto_arcane(cost("{W}"))),
    ..oracle::SPIRITUAL_VISIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
