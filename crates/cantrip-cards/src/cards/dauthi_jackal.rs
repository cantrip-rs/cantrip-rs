use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}{B}, Sacrifice this creature: Destroy target blocking creature." The sacrifice is a cost (CR 601.2h), so the creature
/// is gone before this resolves; the target is any creature that is blocking (CR 115.1, 509.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}").and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{B}{B}, Sacrifice this creature: Destroy target blocking creature.",
    )
    .targets(&[targets::BLOCKING_CREATURE])],
    ..oracle::DAUTHI_JACKAL
};
