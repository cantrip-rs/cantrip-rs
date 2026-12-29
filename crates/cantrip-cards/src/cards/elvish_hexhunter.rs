use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{G/W}, {T}, Sacrifice this creature: Destroy target enchantment." (CR 602.2, 701.8, 701.21)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G/W}").and(TAP).and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{G/W}, {T}, Sacrifice this creature: Destroy target enchantment.",
    )
    .targets(&[targets::ENCHANTMENT])],
    ..oracle::ELVISH_HEXHUNTER
};
