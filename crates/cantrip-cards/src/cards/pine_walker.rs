use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {4}{G} (CR 702.37). "Whenever this creature or another creature you control is turned face up, untap that creature."
/// Another permanent turned face up that is no creature then untaps nothing (CR 708.8, the 2014-09-20 ruling); this one untaps whatever
/// it is (CR 700.7).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{G}")), "Morph {4}{G}")],
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::this_or_another_creature_you_control_turned_face_up),
        effects::untap_the_subject,
        "Whenever this creature or another creature you control is turned face up, untap that creature.",
    )],
    ..oracle::PINE_WALKER
};
