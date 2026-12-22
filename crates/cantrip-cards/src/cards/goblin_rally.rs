use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_goblins::<4>),
    ..oracle::GOBLIN_RALLY
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
