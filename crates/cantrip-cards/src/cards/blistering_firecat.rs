use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of the end step, sacrifice this creature." (CR 513.1, 701.21a): each end step, its controller sacrifices it.
/// Only face up does it have this ability, so a face-down Firecat is not sacrificed. Morph {R}{R} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{R}{R}")), "Morph {R}{R}")],
    abilities: &[triggered(EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature.")],
    ..oracle::BLISTERING_FIRECAT
};
