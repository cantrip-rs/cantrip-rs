use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: Counter target spell." (CR 602.2, 701.21a): the creature is sacrificed as the cost is paid, so
/// it is already gone when the spell is countered; the spell is countered by the ability on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(SACRIFICE_THIS),
        effects::counter_first_target,
        "{T}, Sacrifice this creature: Counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::DARING_APPRENTICE
};
