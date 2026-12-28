use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return that card to the battlefield under your control." (CR 603.6c, 110.2a, 400.7e): under the
/// ability's controller whoever owns it. A token has ceased to exist (the ruling, 2020-01-24).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        effects::return_the_subject_under_your_control,
        "When enchanted creature dies, return that card to the battlefield under your control.",
    )],
    ..oracle::MINIONS_RETURN
};
