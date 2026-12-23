use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{1}{R}{R}")), "Evoke {1}{R}{R}")],
    abilities: &[
        evoke::sacrifice_trigger("When Spitebellows enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_LEAVES, effects::damage_first_target::<6>, "When this creature leaves the battlefield, it deals 6 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SPITEBELLOWS
};
