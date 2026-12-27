use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS, typecycling};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_two_food_tokens, "When this creature enters, create two Food tokens. (They're artifacts with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        typecycling::basic_landcycling(mana("{1}{G}"), "Basic landcycling {1}{G}"),
    ],
    ..oracle::ORCHARD_STRIDER
};
