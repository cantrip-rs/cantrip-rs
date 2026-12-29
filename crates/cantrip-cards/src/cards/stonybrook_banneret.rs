use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

/// "Merfolk spells and Wizard spells you cast cost {1} less to cast" (CR 601.2f): {1} for a spell that is both (ruling 2008-04-01).
/// Islandwalk is the core's keyword.
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_subtype_spells_you_cast::<1, { lands::sub(Subtype::Merfolk) }, { lands::sub(Subtype::Wizard) }>],
    ..oracle::STONYBROOK_BANNERET
};
