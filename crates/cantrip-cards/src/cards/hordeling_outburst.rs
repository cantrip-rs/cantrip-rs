use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_goblins::<3>),
    ..oracle::HORDELING_OUTBURST
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
