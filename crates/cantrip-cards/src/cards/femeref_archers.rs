use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target attacking creature with flying" (CR 115.1, 508.1a, 702.9): an attacking creature that has flying.
fn attacking_creature_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::has_flying_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<4>, "{T}: This creature deals 4 damage to target attacking creature with flying.")
        .targets(&[target(attacking_creature_with_flying)])],
    ..oracle::FEMEREF_ARCHERS
};
