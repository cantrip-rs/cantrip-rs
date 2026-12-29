use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +2/+0 and gains 'When this creature dies, return it to the battlefield tapped under its
/// owner's control.'" (CR 611.2a, 613.1f, 603.10a): the granted ability is the creature's, so its controller is the creature's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_dies_trigger::<2, 0, 0>),
    delayed: &[triggered(
        THIS_DIES,
        effects::return_it_tapped,
        "When this creature dies, return it to the battlefield tapped under its owner's control.",
    )],
    ..oracle::SUPERNATURAL_STAMINA
};
