use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{W}, {T}, Sacrifice this creature: Destroy target artifact or enchantment." (CR 701.8a, 602.2): the cost includes tapping
/// and sacrificing this creature; the target is chosen when the ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP).and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{1}{W}, {T}, Sacrifice this creature: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::CAPASHEN_UNICORN
};
