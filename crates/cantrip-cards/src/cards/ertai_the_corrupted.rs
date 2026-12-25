use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}, {T}, Sacrifice a creature or enchantment: Counter target spell." (CR 602.2, 701.21a, 701.6a): one permanent that is either,
/// Ertai included, sacrificed as the ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP).and(sacrifice(1, targets::filters::creature_or_enchantment)),
        effects::counter_first_target,
        "{U}, {T}, Sacrifice a creature or enchantment: Counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::ERTAI_THE_CORRUPTED
};
