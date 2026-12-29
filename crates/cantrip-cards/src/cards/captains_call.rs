use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 1/1 white Soldier creature tokens." (CR 111.2, 701.7a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_soldiers::<3>),
    ..oracle::CAPTAINS_CALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
