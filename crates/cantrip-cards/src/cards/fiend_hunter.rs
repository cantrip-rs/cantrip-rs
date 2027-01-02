use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may exile another target creature" is for good, linked with this creature (CR 607.2a), and not "until" it leaves (CR 610.3): if
    // this creature left before the ability resolved, the creature is still exiled and nothing returns it (the ruling).
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::may_exile_first_target_with_this, "When this creature enters, you may exile another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::FIEND_HUNTER
};
