use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever Erkenbrand or another Human you control enters, creatures you control get +1/+0 until end of turn." (CR 603.2, 611.2a):
/// the bonus is locked in on resolution, so a creature that enters later this turn does not get it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
        effects::creatures_you_control_get::<1, 0>,
        "Whenever Erkenbrand or another Human you control enters, creatures you control get +1/+0 until end of turn.",
    )],
    ..oracle::ERKENBRAND_LORD_OF_WESTFOLD
};
