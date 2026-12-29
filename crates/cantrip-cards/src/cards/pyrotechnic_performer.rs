use cantrip_api::*;
use cantrip_mechanics::{disguise, effects, triggers};
use cantrip_oracle as oracle;

/// Disguise {R} (CR 702.168). "That creature deals damage equal to its power to each opponent" (CR 120.3): the creature turned up is the
/// source, at the power it has as the ability resolves (as it last had it if it has left, CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::this_or_another_creature_you_control_turned_face_up),
        effects::subject_deals_damage_equal_to_its_power_to_each_opponent,
        "Whenever this creature or another creature you control is turned face up, that creature deals damage equal to its power to each opponent.",
    )],
    ways: &[disguise::way(Cost::mana(mana("{R}")), "Disguise {R}")],
    ..oracle::PYROTECHNIC_PERFORMER
};
