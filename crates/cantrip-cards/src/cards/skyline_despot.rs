use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, tokens, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            YOUR_UPKEEP,
            tokens::create_a_dragon_5_5,
            "At the beginning of your upkeep, if you're the monarch, create a 5/5 red Dragon creature token with flying.",
        )
        .condition(monarch::you_are_the_monarch),
    ],
    ..oracle::SKYLINE_DESPOT
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
