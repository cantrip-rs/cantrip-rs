use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{W}, {T}, Discard a card: Destroy target artifact or enchantment." (CR 701.8a, 602.2, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP).and(discard_cards(1)),
        effects::destroy_first_target,
        "{1}{W}, {T}, Discard a card: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::DEVOUT_WITNESS
};
