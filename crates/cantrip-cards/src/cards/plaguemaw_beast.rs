use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice a creature: Proliferate." (CR 602.2b, 701.34a): the creature is a cost, sacrificed before the proliferate, so it is
/// not a candidate; the Beast itself may be the creature sacrificed, and choosing none is legal.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::creature)),
        effects::proliferate,
        "{T}, Sacrifice a creature: Proliferate.",
    )],
    ..oracle::PLAGUEMAW_BEAST
};
