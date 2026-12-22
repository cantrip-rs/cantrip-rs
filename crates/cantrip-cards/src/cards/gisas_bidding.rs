use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_zombies::<2>),
    madness: Some(mana("{2}{B}")),
    ..oracle::GISAS_BIDDING
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
