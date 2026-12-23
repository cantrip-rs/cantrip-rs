use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{1}{U}{U}")), "Evoke {1}{U}{U}")],
    abilities: &[
        evoke::sacrifice_trigger("When Aethersnipe enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target nonland permanent to its owner's hand.")
            .targets(&[targets::NONLAND_PERMANENT]),
    ],
    ..oracle::AETHERSNIPE
};
