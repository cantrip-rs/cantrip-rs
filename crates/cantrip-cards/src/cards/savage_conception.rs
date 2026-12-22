use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], tokens::create_a_3_3_beast),
    ..oracle::SAVAGE_CONCEPTION
};
