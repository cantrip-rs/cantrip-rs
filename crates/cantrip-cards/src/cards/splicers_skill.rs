use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_phyrexian_golems::<1>),
    splice: Some(Splice::onto_instant_or_sorcery(cost("{3}{W}"))),
    ..oracle::SPLICERS_SKILL
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
