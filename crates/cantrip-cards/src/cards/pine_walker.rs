use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {4}{G} (CR 702.37). "Whenever this creature or another creature you control is turned face up, untap that creature."
/// A land or artifact turned face up is no creature and untaps nothing (CR 708.8, the 2014-09-20 ruling).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{G}")), "Morph {4}{G}")],
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::creature_you_control_turned_face_up),
        effects::untap_the_subject,
        "Whenever this creature or another creature you control is turned face up, untap that creature.",
    )],
    ..oracle::PINE_WALKER
};
