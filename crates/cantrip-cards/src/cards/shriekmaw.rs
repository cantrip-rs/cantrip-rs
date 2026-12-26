use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonartifact, nonblack creature.")
            .targets(&[targets::NONARTIFACT_NONBLACK_CREATURE]),
        evoke::sacrifice_trigger("When Shriekmaw enters, if its evoke cost was paid, its controller sacrifices it."),
    ],
    ways: &[evoke::way(Cost::mana(mana("{1}{B}")), "Evoke {1}{B}")],
    ..oracle::SHRIEKMAW
};
