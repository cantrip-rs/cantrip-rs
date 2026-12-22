use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_soldier, "When this creature enters, create a 1/1 white Soldier creature token."),
    ],
    ..oracle::WAKANDAN_SHIELD_GUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
