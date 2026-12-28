use cantrip_api::*;
use cantrip_mechanics::{effects, targets, undaunted::undaunted};
use cantrip_oracle as oracle;

/// "Undaunted" (CR 702.125a). "Destroy two target creatures." (CR 115.1, 601.2c, 608.2b): two different creatures, and the one
/// still legal is destroyed if the other isn't (the ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::destroy_each_target),
    own_cost_changes: &[undaunted],
    ..oracle::CURTAINS_CALL
};
