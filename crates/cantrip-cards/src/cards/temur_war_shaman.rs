use cantrip_api::*;
use cantrip_mechanics::{fight, manifest, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, manifest::controller_manifests, "When this creature enters, manifest the top card of your library."),
        triggered(
            when_asked(EventMask::TURNED_FACE_UP, triggers::creature_you_control_turned_face_up),
            fight::may_have_that_creature_fight_first_target,
            "Whenever a permanent you control is turned face up, if it's a creature, you may have it fight target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ..oracle::TEMUR_WAR_SHAMAN
};
