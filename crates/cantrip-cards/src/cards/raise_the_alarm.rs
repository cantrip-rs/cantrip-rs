use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 white Soldier creature tokens." (CR 111.2, 701.7a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_soldiers::<2>),
    ..oracle::RAISE_THE_ALARM
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
