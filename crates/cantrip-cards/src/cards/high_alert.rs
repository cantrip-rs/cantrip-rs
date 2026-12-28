use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Each creature you control assigns combat damage equal to its toughness rather than its power" (CR 510.1a) and "Creatures
/// you control can attack as though they didn't have defender" (CR 702.3b, 609.4): rules, so no power changes (the ruling).
pub static CARD: CardDef = CardDef {
    damage_by_toughness: &[statics::creature_you_control],
    attacks_despite_defender: &[statics::creature_you_control_attacks_despite_defender],
    abilities: &[ability(cost("{2}{W}{U}"), effects::untap_targets, "{2}{W}{U}: Untap target creature.").targets(&[targets::CREATURE])],
    ..oracle::HIGH_ALERT
};
