use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{B}"),
            "Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        // "When this creature enters, target creature you control gains indestructible until end of turn." The target is chosen as
        // the trigger goes on the stack (CR 603.3d); one gone by resolution gives nothing (CR 608.2b).
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gains_indestructible,
            "When this creature enters, target creature you control gains indestructible until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::AZRA_SMOKESHAPER
};
