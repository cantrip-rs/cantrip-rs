use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        tokens::create_an_elemental_sized_by_creatures_you_control,
        "Whenever this creature enters or attacks, create a green and white Elemental creature token with \"This token's power and toughness are each equal to the number of creatures you control.\"",
    )],
    ..oracle::VERNAL_SOVEREIGN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_SIZED_BY_CREATURES_YOU_CONTROL];
