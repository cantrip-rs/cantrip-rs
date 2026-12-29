use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{G}, {T}, Sacrifice a creature: Destroy target enchantment." (CR 602.2, 701.8, 701.21a): the mana, the tap and the sacrifice of
/// any creature, this one included, are paid as the ability is activated (CR 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP).and(sacrifice(1, targets::filters::creature)),
        effects::destroy_first_target,
        "{G}, {T}, Sacrifice a creature: Destroy target enchantment.",
    )
    .targets(&[targets::ENCHANTMENT])],
    ..oracle::QUAGMIRE_DRUID
};
