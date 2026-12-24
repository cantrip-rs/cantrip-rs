use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_human_soldiers::<1>, "When this creature enters, create a 1/1 white Human Soldier creature token."),
    ],
    ..oracle::PROTECTOR_OF_GONDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
