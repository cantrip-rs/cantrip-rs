use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a land: Destroy target enchantment." (CR 602.2, 701.8): the only cost is sacrificing a land, so the
/// ability cannot be activated without a land, and the target must be an enchantment (not an artifact or a creature).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::land),
        effects::destroy_first_target,
        "Sacrifice a land: Destroy target enchantment.",
    )
    .targets(&[targets::ENCHANTMENT])],
    ..oracle::AURA_FRACTURE
};
