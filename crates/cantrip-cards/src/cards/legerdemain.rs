use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

/// "Another target permanent that shares one of those types with it": artifact or creature, whichever of the two the first target is.
fn another_permanent_sharing_one_of_those_types(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && targets::shares_a_type_with_the_first_target(q, id, &[CardType::Artifact, CardType::Creature]))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE, target(another_permanent_sharing_one_of_those_types)], exchange::control_of_two_targets),
    ..oracle::LEGERDEMAIN
};
