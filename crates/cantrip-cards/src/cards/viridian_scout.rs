use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with flying" (CR 115.1, 702.9): a creature on the battlefield that has flying.
fn creature_with_flying(q: &dyn Query, _asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::has_flying_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}").and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{2}{G}, Sacrifice this creature: It deals 2 damage to target creature with flying.")
        .targets(&[target(creature_with_flying)])],
    ..oracle::VIRIDIAN_SCOUT
};
