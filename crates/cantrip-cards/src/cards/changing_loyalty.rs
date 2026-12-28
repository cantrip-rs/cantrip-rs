use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return it to the battlefield under your control." (CR 603.6c, 110.2a, 400.7e): the card the creature
/// became, whoever owns it. Replicate (CR 702.56a) copies the Aura spell, and a copy of a permanent spell becomes a token as it
/// resolves (CR 707.10f, 608.3f), attached to its own target.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    kicker: multikicker(mana("{2}")),
    abilities: &[
        replicate::trigger(
            "Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies. Copies become tokens.)",
        ),
        triggered(
            triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
            effects::return_the_subject_under_your_control,
            "When enchanted creature dies, return it to the battlefield under your control.",
        ),
    ],
    ..oracle::CHANGING_LOYALTY
};
