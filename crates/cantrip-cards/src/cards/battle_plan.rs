use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, typecycling};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn" (CR 603.2, 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::target_creature_gets::<2, 0>,
            "At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        typecycling::basic_landcycling(mana("{1}{R}"), "Basic landcycling {1}{R}"),
    ],
    ..oracle::BATTLE_PLAN
};
