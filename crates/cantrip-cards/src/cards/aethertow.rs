use cantrip_api::*;
use cantrip_mechanics::{conspire, effects, targets};
use cantrip_oracle as oracle;

/// "Put target attacking or blocking creature on top of its owner's library." (CR 508.1k, 509.1g): the creature must still be
/// attacking or blocking as the spell resolves (CR 608.2b), and goes to its owner's library, whoever controls it (CR 400.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::put_first_target_on_top_of_library),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::AETHERTOW
};
